//! The replay engine behind `src/bin/garns_oracle_replay.rs` (permitted edit 6). It
//! runs a case in the requested order with `garns_cases::order::replay`, locating each
//! query site from the documents and observing as the capture does, except that
//! `Session.selected` is read live, when each query returns.

use super::{equivalents, find_environment, locate, observe, render, view};
use crate::declarations::Core;
use crate::declarations::model::SymbolId;
use crate::templates::{Domain, EnvironmentId, InstanceId, Session, Term, TermId};
use garns_cases::order::{Order, Run, replay};
use garns_cases::{Case, DiagnosticView, EnvRef, Observed, QueryRef, Rendered, SessionParam, Step, json};
use garns_syntax::{Parser, Value};

/// One request of the `garns_cases::json` replay protocol, as text, to its response.
pub fn serve(input: &str) -> String {
    let response = serde_json::from_str(input)
        .map_err(|error| error.to_string())
        .and_then(|request| json::request_from_json(&request))
        .and_then(|(case, order)| run(&case, order));
    json::response_to_json(&response).to_string()
}

fn run(case: &Case, order: Order) -> Result<Run, String> {
    crate::stack::run(8192, || {
        let parser = Parser::embedded()?;
        let mut documents = Vec::new();
        for (path, text) in &case.documents {
            let (root, _) = parser.parse(text).map_err(|_| format!("{path} does not parse"))?;
            documents.push((path.clone(), root));
        }
        replay(case, order, || open(&parser, &documents, case), |state, position| Ok(state.step(case, position)))
    })?
}

struct State<'a> {
    session: Session<'a>,
    /// The latest result at each script position in this session.
    results: Vec<Option<TermId>>,
    classes: Vec<TermId>,
}

fn open<'a>(parser: &'a Parser, documents: &'a [(String, Value)], case: &Case) -> Result<State<'a>, String> {
    let mut core = Core::new(parser, documents)?;
    core.link_all();
    let mut session = Session::new(core, case.session.max_depth as usize).map_err(|failure| failure.message)?;
    session.verify_deferred_composition = case.session.verify_deferred_composition;
    Ok(State { session, results: vec![None; case.script.len()], classes: Vec::new() })
}

impl State<'_> {
    fn step(&mut self, case: &Case, position: usize) -> Option<Observed> {
        let (receiver, query, environment) = match &case.script[position] {
            Step::SetParam(SessionParam::MaxDepth(depth)) => {
                self.session.store.max_depth = *depth as usize;
                return None;
            }
            Step::SetParam(SessionParam::VerifyDeferredComposition(on)) => {
                self.session.verify_deferred_composition = *on;
                return None;
            }
            Step::Query { query, environment, .. } => (None, query, environment),
            Step::Apply { receiver, query, environment, .. } => (Some(*receiver), query, environment),
        };
        let result = self.answer(receiver, query, environment);
        self.results[position] = result.as_ref().ok().copied();
        let session = &self.session;
        let selected = |term: TermId| session.selected.get(&term).map(|(symbol, _)| *symbol);
        let mut observed = observe(session, &selected, &result, &mut self.classes);
        if let Rendered::Term(_) = observed.result {
            observed.equivalent_to = equivalents(&session.store, &self.classes, observed.class);
        }
        Some(observed)
    }

    fn answer(&mut self, receiver: Option<usize>, query: &QueryRef, environment: &EnvRef) -> Result<TermId, DiagnosticView> {
        let fault = |code: &str| DiagnosticView {
            code: code.to_owned(),
            file: query.file.clone(),
            line: query.line,
            column: query.column,
            related: Vec::new(),
            message: "the replay cannot run this step".to_owned(),
        };
        let (at, scope) = locate(&self.session.core, query).ok_or_else(|| fault("E_REPLAY_SITE"))?;
        let environment = match environment {
            None => self.session.store.empty_environment(),
            Some(rendering) => {
                let session = &self.session;
                let selected = |term: TermId| session.selected.get(&term).map(|(symbol, _)| *symbol);
                let count = u32::try_from(session.store.counters.environments + 1).unwrap_or(u32::MAX);
                match find_environment(session, &selected, rendering, count) {
                    Some(found) => found,
                    None => self.build(rendering).ok_or_else(|| fault("E_REPLAY_ENVIRONMENT"))?,
                }
            }
        };
        let result = match receiver {
            None => self.session.resolve_scheduled(at, scope, environment),
            Some(receiver) => {
                let receiver = self.results[receiver].ok_or_else(|| fault("E_REPLAY_RECEIVER"))?;
                let receiver = self.session.store.unalias(receiver);
                self.session.apply_scheduled(receiver, at, scope, environment)
            }
        };
        result.map_err(|diagnostic| view(&diagnostic))
    }

    /// Interns an environment from its `Context` rendering, for a layer the recorded
    /// session made outside any query (for example a graph builder's component
    /// environments). Each part is matched against the renderings of existing symbols,
    /// instances and terms, and the parent is found or built the same way.
    fn build(&mut self, rendering: &str) -> Option<EnvironmentId> {
        let session = &self.session;
        let selected = |term: TermId| session.selected.get(&term).map(|(symbol, _)| *symbol);
        let count = u32::try_from(session.store.counters.environments + 1).unwrap_or(u32::MAX);
        if let Some(found) = find_environment(session, &selected, rendering, count) {
            return Some(found);
        }
        let symbols = || session.core.symbols().map(|(id, _)| id);
        let symbol = |id| render::symbol(session, &selected, id);
        let instances = (0..u32::try_from(session.store.counters.instances).ok()?).map(InstanceId);
        let rest = rendering.strip_prefix("Context(owner=")?;
        let (owner, rest) = take(rest, ",instance=", symbols(), symbol)?;
        let (instance, mut rest) = take(rest, ",bindings={", instances, |id| render::instance(session, &selected, id))?;
        let mut bindings = Vec::new();
        while let Some(binding) = rest.strip_prefix("Bind(formal=") {
            let (formal, value) = take(binding, ",value=", symbols(), symbol)?;
            let terms = (0..u32::try_from(session.store.counters.terms).ok()?).map(TermId);
            let (value, after) = match take(value, ")", terms, |id| render::term(session, &selected, id)) {
                Some((Some(term), after)) => (Ok(term), after),
                _ => variable(value, symbols(), symbol)?,
            };
            bindings.push((formal?, value));
            rest = after.strip_prefix(',').unwrap_or(after);
        }
        let store = &mut self.session.store;
        let bindings = bindings.into_iter().map(|(formal, value)| {
            (formal, value.unwrap_or_else(|(symbol, domain)| store.intern(Term::Variable { symbol, domain })))
        });
        let bindings: Vec<_> = bindings.collect();
        let parent = rest.strip_prefix("},parent=")?.strip_suffix(')')?;
        let parent = if parent == "none" { None } else { Some(self.build(parent)?) };
        let store = &mut self.session.store;
        Some(match (parent, owner) {
            (None, None) => store.environment(bindings),
            (Some(parent), owner) if instance == store.environment_instance(parent) => match owner {
                Some(owner) => store.owned_environment(parent, owner, bindings),
                None => store.extend_environment(parent, bindings),
            },
            (Some(parent), Some(owner)) if bindings.is_empty() => store.component_environment(parent, owner, instance?),
            _ => return None,
        })
    }
}

/// A binding value that is a template variable no query interned (a test can build
/// one itself): `Variable(symbol=S,domain={...})` and the binding's `)`.
fn variable<'t>(
    text: &'t str,
    symbols: impl Iterator<Item = SymbolId>,
    render: impl Fn(SymbolId) -> String,
) -> Option<(Result<TermId, (SymbolId, Domain)>, &'t str)> {
    let (symbol, rest) = take(text.strip_prefix("Variable(symbol=")?, ",domain={", symbols, render)?;
    let (names, rest) = rest.split_once("})")?;
    let mut categories = names.split(',').map(|name| render::CATEGORIES.iter().find(|(_, n)| *n == name).map(|(c, _)| *c));
    let first = Domain::only(categories.next()??);
    let domain = categories.try_fold(first, |domain, category| Some(domain.union(Domain::only(category?))))?;
    Some((Err((symbol?, domain)), rest.strip_prefix(')')?))
}

/// Splits `text` after the first candidate whose rendering, followed by `separator`,
/// begins it; `none` stands for no candidate.
fn take<'t, T: Copy>(
    text: &'t str,
    separator: &str,
    candidates: impl Iterator<Item = T>,
    render: impl Fn(T) -> String,
) -> Option<(Option<T>, &'t str)> {
    if let Some(rest) = text.strip_prefix("none").and_then(|rest| rest.strip_prefix(separator)) {
        return Some((None, rest));
    }
    candidates.into_iter().find_map(|candidate| {
        let rest = text.strip_prefix(render(candidate).as_str())?.strip_prefix(separator)?;
        Some((Some(candidate), rest))
    })
}
