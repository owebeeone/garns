//! Session capture for the conformance corpus (redesign plan §3.4, permitted edit 2).
//!
//! Active only when `GARNS_CAPTURE_DIR` is set, and writes only there. A test reads
//! its name with `test_name` on its own thread, then `install`s a recorder on the
//! thread that runs the session. `query` records each `resolve_scheduled` and
//! `apply_scheduled` call, and session-parameter changes before it as `SetParam`
//! steps. When the session drops, its steps are rendered (`render`) and written as one
//! `garns_cases` case file, through a temporary file and a rename. Rendering at drop
//! keeps every work counter the tests read unmoved while they run; the `Store`
//! counters are restored afterwards too. Selections can change during a session, so
//! each step renders `Session.selected` as it was when its query returned.
//! A session that ends by panic, or a step the replay could not locate from the
//! documents alone, makes the case incomplete.

mod render;
pub mod replay;

use super::resolve::Answer;
use super::{EnvironmentId, Session, Store, TermId};
use crate::cst::{after_token, children, descendant_tokens, position};
use crate::declarations::Core;
use crate::declarations::model::{Diagnostic, ScopeId, ScopeRole, SymbolId};
use crate::intern::{Map, map};
use garns_cases::{
    Case, CaseStatus, DiagnosticView, Observed, OrderClass, Provenance, QueryRef, Rendered, SessionParam,
    SessionParams, Step,
};
use garns_syntax::Value;
use std::cell::RefCell;
use std::collections::BTreeMap;
use std::sync::Mutex;

pub const CAPTURE_DIR: &str = "GARNS_CAPTURE_DIR";
const WORKER: &str = "garns-resolver";

/// The test binary and test name, read on the test thread; empty when capture is off.
pub struct TestName(Option<(String, String)>);

pub fn test_name() -> TestName {
    let thread = std::thread::current();
    let name = thread.name().filter(|name| *name != WORKER);
    let (Some(_), Some(name)) = (std::env::var_os(CAPTURE_DIR), name) else {
        return TestName(None);
    };
    let exe = std::env::current_exe().ok();
    let stem = exe.as_ref().and_then(|path| path.file_stem()).map_or_else(String::new, |s| s.to_string_lossy().into_owned());
    let binary = match stem.rsplit_once('-') {
        Some((base, hash)) if hash.len() == 16 && hash.bytes().all(|b| b.is_ascii_hexdigit()) => base.to_owned(),
        _ => stem,
    };
    TestName(Some((binary, name.to_owned())))
}

/// Starts recording the next session on this thread.
pub fn install(test: &TestName, documents: &[(&str, &str)], max_depth: usize) {
    let documents = documents.iter().map(|(path, text)| (path.to_string(), text.to_string())).collect();
    begin(test, documents, max_depth);
}

/// `install` for parsed documents. Their text is laid out from the tokens: each token
/// at its own line and column, comments and other gaps blank.
pub(crate) fn install_parsed(test: &TestName, documents: &[(String, Value)], max_depth: usize) {
    if test.0.is_some() {
        begin(test, documents.iter().map(|(path, root)| (path.clone(), layout(root))).collect(), max_depth);
    }
}

fn layout(root: &Value) -> String {
    let (mut text, mut line, mut column) = (String::new(), 1, 1);
    for token in descendant_tokens(root) {
        let start = token.span.start;
        while line < start.line {
            text.push('\n');
            (line, column) = (line + 1, 1);
        }
        while column < start.column {
            text.push(' ');
            column += 1;
        }
        text.push_str(&token.text);
        (line, column) = (token.span.end.line, token.span.end.column);
    }
    text
}

fn begin(test: &TestName, documents: Vec<(String, String)>, max_depth: usize) {
    let Some(test) = &test.0 else {
        return;
    };
    let params = SessionParams { max_depth: max_depth as u64, verify_deferred_composition: false };
    let recorder = Recorder {
        test: test.clone(),
        documents,
        params,
        current: params,
        session: None,
        entries: Vec::new(),
        selected: map(),
        log: Vec::new(),
        faults: Vec::new(),
    };
    ACTIVE.with_borrow_mut(|slot| *slot = Some(recorder));
}

thread_local! {
    static ACTIVE: RefCell<Option<Recorder>> = const { RefCell::new(None) };
}

static SEQUENCES: Mutex<BTreeMap<String, u32>> = Mutex::new(BTreeMap::new());

struct Recorder {
    test: (String, String),
    documents: Vec<(String, String)>,
    params: SessionParams,
    current: SessionParams,
    /// The recorded session, by address, bound at its first query.
    session: Option<usize>,
    entries: Vec<Entry>,
    /// `Session.selected` as of the last query, and its changes by entry index.
    selected: Map<TermId, SymbolId>,
    log: Vec<(usize, TermId, Option<SymbolId>)>,
    faults: Vec<String>,
}

enum Entry {
    Param(SessionParam),
    Query {
        receiver: Option<usize>,
        site: QueryRef,
        environment: EnvironmentId,
        /// Environments interned when the query returned.
        environments: u32,
        result: Result<TermId, DiagnosticView>,
    },
}

fn address(session: &Session<'_>) -> usize {
    std::ptr::from_ref(session).addr()
}

/// The hook at `resolve_scheduled` (`receiver` empty) and `apply_scheduled`.
pub(crate) fn query(
    session: &Session<'_>,
    receiver: Option<TermId>,
    at: &Value,
    scope: ScopeId,
    environment: EnvironmentId,
    result: &Answer<TermId>,
) {
    ACTIVE.with_borrow_mut(|slot| {
        if let Some(recorder) = slot {
            recorder.query(session, receiver, at, scope, environment, result);
        }
    });
}

impl Recorder {
    fn query(
        &mut self,
        session: &Session<'_>,
        receiver: Option<TermId>,
        at: &Value,
        scope: ScopeId,
        environment: EnvironmentId,
        result: &Answer<TermId>,
    ) {
        if *self.session.get_or_insert(address(session)) != address(session) {
            self.faults.push("a second session queried on the capturing thread".to_owned());
            return;
        }
        let store = &session.store;
        let now = SessionParams { max_depth: store.max_depth as u64, verify_deferred_composition: session.verify_deferred_composition };
        if now.max_depth != self.current.max_depth {
            self.entries.push(Entry::Param(SessionParam::MaxDepth(now.max_depth)));
        }
        if now.verify_deferred_composition != self.current.verify_deferred_composition {
            self.entries.push(Entry::Param(SessionParam::VerifyDeferredComposition(now.verify_deferred_composition)));
        }
        self.current = now;
        let receiver = receiver.and_then(|receiver| {
            let found = self.entries.iter().rposition(|entry| {
                matches!(entry, Entry::Query { result: Ok(term), .. } if store.unalias(*term) == receiver)
            });
            if found.is_none() {
                self.faults.push("an application receiver is no earlier query's result".to_owned());
            }
            found
        });
        let site = site(&session.core, at, scope);
        if locate(&session.core, &site).is_none_or(|(node, found)| !std::ptr::eq(node, at) || found != scope) {
            self.faults.push(format!("query site {}:{}:{} is not located from the documents", site.file, site.line, site.column));
        }
        let environments = u32::try_from(store.counters.environments + 1).unwrap_or(u32::MAX);
        let result = result.clone().map_err(|diagnostic| view(&diagnostic));
        self.entries.push(Entry::Query { receiver, site, environment, environments, result });
        let index = self.entries.len() - 1;
        for (&term, &(symbol, _)) in &session.selected {
            if self.selected.insert(term, symbol) != Some(symbol) {
                self.log.push((index, term, Some(symbol)));
            }
        }
        let log = &mut self.log;
        self.selected.retain(|term, _| {
            let kept = session.selected.contains_key(term);
            if !kept {
                log.push((index, *term, None));
            }
            kept
        });
    }

    fn finish(mut self, session: &mut Session<'_>) {
        let saved = session.store.counters.clone();
        let panicking = std::thread::panicking();
        let script = if panicking { Vec::new() } else { self.script(session) };
        session.store.counters = saved;
        let complete = !panicking && self.faults.is_empty();
        let (binary, name) = self.test.clone();
        for fault in &self.faults {
            eprintln!("garns capture: {binary} {name}: {fault}");
        }
        if complete && script.is_empty() {
            return;
        }
        let sequence = {
            let mut sequences = SEQUENCES.lock().unwrap_or_else(|poisoned| poisoned.into_inner());
            let next = sequences.entry(name.clone()).or_insert(0);
            *next += 1;
            *next - 1
        };
        let file = if binary == "garns_resolver" { "src/lib.rs".to_owned() } else { format!("tests/{binary}.rs") };
        let case = Case {
            documents: std::mem::take(&mut self.documents),
            session: self.params,
            script,
            order: OrderClass::Unclassified,
            provenance: Provenance::Test { file, name: name.clone(), session: sequence },
            rule: None,
            status: CaseStatus::Captured,
            complete,
        };
        if let Err(error) = write(&format!("{binary}__{}__{sequence}", name.replace("::", ".")), &case) {
            eprintln!("garns capture: {binary} {name}: {error}");
        }
    }

    fn script(&mut self, session: &Session<'_>) -> Vec<Step> {
        let mut history: Map<TermId, Vec<(usize, Option<SymbolId>)>> = map();
        for &(index, term, symbol) in &self.log {
            history.entry(term).or_default().push((index, symbol));
        }
        let store = &session.store;
        let mut classes = Vec::new();
        let mut script = Vec::new();
        for (index, entry) in self.entries.iter().enumerate() {
            let Entry::Query { receiver, site, environment, environments, result } = entry else {
                if let Entry::Param(param) = entry {
                    script.push(Step::SetParam(*param));
                }
                continue;
            };
            let selected = |term: TermId| {
                let changes = history.get(&term)?;
                changes[..changes.partition_point(|(at, _)| *at <= index)].last()?.1
            };
            let expected = observe(session, &selected, result, &mut classes);
            let rendered = (*environment != store.empty_environment()).then(|| {
                let rendering = render::context(session, &selected, *environment);
                if find_environment(session, &selected, &rendering, *environments) != Some(*environment) {
                    self.faults.push(format!("the environment of step {index} is not the first with its rendering"));
                }
                rendering
            });
            let query = site.clone();
            script.push(match receiver {
                Some(receiver) => Step::Apply { receiver: *receiver, query, environment: rendered, expected },
                None => Step::Query { query, environment: rendered, expected },
            });
        }
        for step in &mut script {
            if let Step::Query { expected, .. } | Step::Apply { expected, .. } = step {
                if let Rendered::Term(_) = expected.result {
                    expected.equivalent_to = equivalents(store, &classes, expected.class);
                }
            }
        }
        script
    }
}

impl Drop for Session<'_> {
    fn drop(&mut self) {
        let me = address(self);
        let recorder = ACTIVE.with_borrow_mut(|slot| match slot {
            Some(recorder) if recorder.session.is_none_or(|session| session == me) => slot.take(),
            _ => None,
        });
        if let Some(recorder) = recorder {
            recorder.finish(self);
        }
    }
}

fn write(base: &str, case: &Case) -> std::io::Result<()> {
    let dir = std::path::PathBuf::from(std::env::var_os(CAPTURE_DIR).unwrap_or_default());
    std::fs::create_dir_all(&dir)?;
    let temporary = dir.join(format!(".{base}.{}.tmp", std::process::id()));
    std::fs::write(&temporary, garns_cases::json::case_to_json(case).to_string())?;
    std::fs::rename(&temporary, dir.join(format!("{base}.json")))
}

fn view(diagnostic: &Diagnostic) -> DiagnosticView {
    let related = diagnostic.related.iter().map(|note| (note.file.clone(), note.line as u32, note.column as u32));
    DiagnosticView {
        code: diagnostic.code.to_owned(),
        file: diagnostic.file.clone(),
        line: diagnostic.line as u32,
        column: diagnostic.column as u32,
        related: related.collect(),
        message: diagnostic.message.clone(),
    }
}

/// One observation. `class` labels the alias-stripped result's identity, numbered by
/// first appearance in `classes`; `equivalent_to` is filled by the caller.
fn observe(
    session: &Session<'_>,
    selected: render::Selected<'_>,
    result: &Result<TermId, DiagnosticView>,
    classes: &mut Vec<TermId>,
) -> Observed {
    let term = match result {
        Ok(term) => *term,
        Err(diagnostic) => {
            let result = Rendered::Error(diagnostic.clone());
            return Observed { result, class: 0, equivalent_to: Vec::new(), dependent: false };
        }
    };
    let store = &session.store;
    let identity = store.unalias(term);
    let class = classes.iter().position(|seen| *seen == identity).unwrap_or_else(|| {
        classes.push(identity);
        classes.len() - 1
    });
    Observed {
        result: Rendered::Term(render::term(session, selected, term)),
        class: class as u32,
        equivalent_to: Vec::new(),
        dependent: store.contains_dependent(identity),
    }
}

/// The other classes whose terms `Store::equivalent` relates to class `class`.
fn equivalents(store: &Store, classes: &[TermId], class: u32) -> Vec<u32> {
    let mine = classes[class as usize];
    let related = classes.iter().enumerate().filter(|&(other, term)| other != class as usize && store.equivalent(*term, mine));
    related.map(|(other, _)| other as u32).collect()
}

/// The first environment, among the first `count`, with this rendering.
fn find_environment(
    session: &Session<'_>,
    selected: render::Selected<'_>,
    rendering: &str,
    count: u32,
) -> Option<EnvironmentId> {
    (0..count).map(EnvironmentId).find(|&id| render::context(session, selected, id) == rendering)
}

/// The file a scope belongs to, without moving the core's provenance counter.
fn scope_path(core: &Core<'_>, scope: ScopeId) -> String {
    match core.scope(scope).role {
        ScopeRole::Owned(owner) => core.note(owner).file,
        ScopeRole::File(_) => core.file_scopes().find(|(_, id)| *id == scope).map_or_else(String::new, |(path, _)| path.to_owned()),
        ScopeRole::Builtins => "<builtin>".to_owned(),
    }
}

/// The site of a query: `at` is an alias's right-hand side in the alias's own scope,
/// or a node of the innermost declaration around it: in that declaration's members
/// scope when the node follows the declaration's first `{`, otherwise in its declaring
/// scope.
fn site(core: &Core<'_>, at: &Value, scope: ScopeId) -> QueryRef {
    let (line, column) = position(at);
    let alias = match core.scope(scope).role {
        ScopeRole::Owned(owner) => {
            let symbol = core.symbol(owner);
            let rhs = symbol.origin.node().and_then(|node| after_token(node, "="));
            rhs.is_some_and(|rhs| std::ptr::eq(rhs, at)).then(|| symbol.name.clone())
        }
        _ => None,
    };
    QueryRef { file: scope_path(core, scope), line: line as u32, column: column as u32, alias }
}

type Span = ((usize, usize), (usize, usize));

fn span(value: &Value) -> Option<Span> {
    let span = match value {
        Value::Token(token) => token.span,
        Value::Tree(node) => node.span?,
    };
    Some(((span.start.line, span.start.column), (span.end.line, span.end.column)))
}

/// The node and scope a query site names (the inverse of `site`), from the documents.
fn locate<'a>(core: &Core<'a>, site: &QueryRef) -> Option<(&'a Value, ScopeId)> {
    let at = (site.line as usize, site.column as usize);
    let in_file = |symbol: SymbolId| core.note(symbol).file == site.file;
    if let Some(alias) = &site.alias {
        return core.symbols().filter(|(_, symbol)| symbol.name == *alias).find_map(|(id, symbol)| {
            let rhs = after_token(symbol.origin.node()?, "=")?;
            if position(rhs) != at || !in_file(id) {
                return None;
            }
            Some((rhs, symbol.members()?))
        });
    }
    let around = core.symbols().filter_map(|(id, symbol)| {
        let (start, end) = span(symbol.origin.node()?)?;
        (start <= at && at <= end && in_file(id)).then_some((std::cmp::Reverse(start), end, symbol))
    });
    let (_, _, owner) = around.min_by_key(|(start, end, _)| (*start, *end))?;
    let node = owner.origin.node()?;
    let body = descendant_tokens(node).find(|token| token.text == "{").map(|token| token.span.start);
    let scope = match body {
        Some(start) if (start.line, start.column) <= at => owner.members()?,
        _ => owner.scope,
    };
    Some((below(node, at)?, scope))
}

/// The outermost tree strictly below `node` that starts at `at`.
fn below(node: &Value, at: (usize, usize)) -> Option<&Value> {
    for child in children(node).iter().filter(|child| matches!(child, Value::Tree(_))) {
        let Some((start, end)) = span(child) else {
            continue;
        };
        if start == at {
            return Some(child);
        }
        if start < at && at <= end {
            return below(child, at);
        }
    }
    None
}
