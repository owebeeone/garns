//! Resolver core (Rust resolver plan, Phase 2): loading, static path admission,
//! declaration collection, scopes, imports and exports.
//!
//! Behavior follows the Python reference up to the point where it starts checking
//! (`Resolver.__init__` followed by `link_file` for every file). Responsibilities:
//!
//! - `syntax`, `references`: decode CST shapes into views, the core's one syntax boundary;
//! - `model`, `kinds`: typed IDs, symbols, scopes and closed vocabularies;
//! - `files`: file identity and the path normalization contract;
//! - `collect`: construction, static path admission and declaration collection;
//! - `link`: imports, exports and static path lookup, on recorded views and IDs;
//! - `packs`: the declaration-time pack rules (variadic D2, D3, D4);
//! - `parity`: the entry points and the canonical dump compared with
//!   `tools/core_parity.py`, a projection of the typed model to the reference's strings.

pub mod files;
pub mod kinds;
pub mod model;
mod collect;
mod link;
mod operators;
mod packs;
mod parity;
pub mod references;
mod syntax;
mod specializations;

use garns_syntax::Value;
use std::cell::RefCell;

use crate::cst::{position, Grammar};
use crate::intern::Map;
use model::*;
use syntax::{ExportView, ImportView};

pub use parity::{core_dump, link_documents, link_program, Linked};

/// How far linking has got with a file. A file's export table exists from the moment
/// linking enters it.
#[derive(Clone, Copy, PartialEq, Eq)]
enum LinkState {
    Unlinked,
    Busy(ExportsId),
    Done(ExportsId),
}

struct File<'a> {
    /// The path as supplied, used in diagnostics and output.
    path: String,
    root: &'a Value,
    scope: ScopeId,
    state: LinkState,
    imports: Vec<ImportView<'a>>,
    exports: Vec<ExportView<'a>>,
}

pub struct Core<'a> {
    grammar: Grammar<'a>,
    symbols: Arena<SymbolId, Symbol<'a>>,
    /// The reference's `self.symbols`: declarations in collection order (no formals).
    declared: Vec<SymbolId>,
    pending_operators: Vec<(ScopeId, &'a Value)>,
    /// Canonical ordered integer signatures (left, token, right, result).
    /// Instances are supplied by the left operand at use sites.
    pub operators: Vec<(SymbolId, &'a str, SymbolId, SymbolId)>,
    scopes: Arena<ScopeId, Scope>,
    files: Arena<FileId, File<'a>>,
    file_index: files::FileIndex,
    exports: Arena<ExportsId, Names>,
    builtins: ScopeId,
    type_union: SymbolId,
    diagnostics: Diagnostics,
    /// Imports inside file-scope deployments, linked with their file.
    deployment_imports: Map<SymbolId, Vec<ImportView<'a>>>,
    /// Files being linked, outermost first: the ancestry a cycle message names.
    import_stack: Vec<FileId>,
    /// Name lookups that need more than the core resolves (for example a member of a
    /// created instance), recorded instead of guessed.
    unsupported: Vec<String>,
    counters: Counters,
    /// Path-compressed lexical lookup after collection/linking. Name mutations
    /// invalidate the cache; negative results are cached as well. Keys use interned
    /// names (`lookup_names`), so a lookup step never copies its name.
    lookup_cache: RefCell<Map<(ScopeId, u32), Option<SymbolId>>>,
    lookup_names: RefCell<Map<String, u32>>,
    /// Formal prefix scopes and their chains: a run of a header's prefix scopes is read
    /// in one indexed lookup step instead of one step per earlier formal.
    prefixes: Map<ScopeId, (u32, u32)>,
    prefix_chains: Vec<PrefixChain>,
    /// Stack position when linking started, and the deepest link nesting and stack use.
    stack_top: usize,
    deepest_link: usize,
    link_stack_bytes: usize,
}

/// One header's formal prefix scopes. The scope at position k binds formal k - 1 and
/// has the scope at position k - 1 as its parent; position 0 extends `continues`. So
/// the scope at position k sees the latest of its first k formals with a name, or else
/// what `continues` sees, and `names` answers that from the positions binding the name.
struct PrefixChain {
    continues: Option<ScopeId>,
    /// Prefix scopes made so far: positions 0 to `scopes - 1`.
    scopes: u32,
    /// For each name, the positions binding it, ascending, with their symbols.
    names: Map<String, Vec<(u32, SymbolId)>>,
}

// ---- Read access ------------------------------------------------------------------------

impl<'a> Core<'a> {
    pub fn symbol(&self, id: SymbolId) -> &Symbol<'a> {
        &self.symbols[id]
    }

    pub fn symbols(&self) -> impl Iterator<Item = (SymbolId, &Symbol<'a>)> {
        self.symbols.iter()
    }

    pub fn grammar(&self) -> Grammar<'a> {
        self.grammar
    }

    pub fn parser(&self) -> &'a garns_syntax::Parser {
        self.grammar.parser()
    }

    /// The type union constructor has no name in any lexical scope.
    pub fn type_union(&self) -> SymbolId {
        self.type_union
    }

    pub fn intrinsic(&self, name: &str) -> Option<SymbolId> {
        self.names(self.builtins).get(name)
    }

    /// Root scopes in document order, without a filesystem or scope scan.
    pub fn file_scopes(&self) -> impl Iterator<Item = (&str, ScopeId)> {
        self.files.iter().map(|(_, file)| (file.path.as_str(), file.scope))
    }

    /// The symbol `name` denotes in `scope`: its binding in the nearest scope of the
    /// parent chain. A formal prefix scope and the earlier prefixes of its header are
    /// read in one step from the header's chain, then the walk continues where the
    /// prefixes end. Each step is one lookup counter.
    pub fn lookup(&self, name: &str, scope: ScopeId) -> Option<SymbolId> {
        let key = self.lookup_key(name);
        let mut current = Some(scope);
        let mut traversed = Vec::new();
        let mut result = None;
        while let Some(id) = current {
            if let Some(&cached) = self.lookup_cache.borrow().get(&(id, key)) {
                result = cached;
                break;
            }
            self.counters.lookups.bump();
            traversed.push(id);
            if let Some(&(chain, position)) = self.prefixes.get(&id) {
                let chain = &self.prefix_chains[chain as usize];
                if let Some(symbol) = self.prefix_binding(chain, position, name) {
                    result = Some(symbol);
                    break;
                }
                current = chain.continues;
                continue;
            }
            if let Some(symbol) = self.names(id).get(name) {
                result = Some(symbol);
                break;
            }
            current = self.scopes[id].parent;
        }
        let mut cache = self.lookup_cache.borrow_mut();
        for scope in traversed {
            cache.insert((scope, key), result);
        }
        result
    }

    /// The interned key of `name`; only a name never looked up before is copied.
    fn lookup_key(&self, name: &str) -> u32 {
        if let Some(&key) = self.lookup_names.borrow().get(name) {
            return key;
        }
        let mut names = self.lookup_names.borrow_mut();
        let key = u32::try_from(names.len()).expect("lookup names fit in u32");
        names.insert(name.to_owned(), key);
        key
    }

    /// The latest formal named `name` among the first `position` of a prefix chain.
    /// A name bound at several positions (a duplicate formal) costs a binary search,
    /// and each comparison is counted.
    fn prefix_binding(&self, chain: &PrefixChain, position: u32, name: &str) -> Option<SymbolId> {
        let positions = chain.names.get(name)?;
        if positions.len() > 1 {
            for _ in 0..usize::BITS - positions.len().leading_zeros() {
                self.counters.lookups.bump();
            }
        }
        let index = positions.partition_point(|&(at, _)| at <= position);
        index.checked_sub(1).map(|index| positions[index].1)
    }

    pub fn scope(&self, id: ScopeId) -> &Scope {
        &self.scopes[id]
    }

    /// Declarations in collection order.
    pub fn declared(&self) -> &[SymbolId] {
        &self.declared
    }

    pub fn diagnostics(&self) -> &[Diagnostic] {
        self.diagnostics.as_slice()
    }

    pub fn unsupported(&self) -> &[String] {
        &self.unsupported
    }

    pub fn counters(&self) -> &Counters {
        &self.counters
    }

    pub fn names(&self, scope: ScopeId) -> &Names {
        match &self.scopes[scope].names {
            NamesRef::Own(names) => names,
            NamesRef::Exports(exports) => &self.exports[*exports],
        }
    }
}

// ---- Scopes, provenance and diagnostics -------------------------------------------------

impl<'a> Core<'a> {
    fn new_scope(&mut self, parent: Option<ScopeId>, role: ScopeRole) -> ScopeId {
        self.scopes.push(Scope { parent, role, names: NamesRef::Own(Names::new()) })
    }

    /// The first formal prefix scope of a header owned by `owner`: it sees no formal and
    /// extends `parent`. It starts the header's prefix chain.
    fn formal_prefix(&mut self, parent: ScopeId, owner: SymbolId) -> ScopeId {
        let prefix = self.new_scope(Some(parent), ScopeRole::Owned(owner));
        let chain = u32::try_from(self.prefix_chains.len()).expect("prefix chains fit in u32");
        self.prefix_chains.push(PrefixChain { continues: Some(parent), scopes: 1, names: crate::intern::map() });
        self.prefixes.insert(prefix, (chain, 0));
        prefix
    }

    /// The formal prefix scope after `prefix`, the newest of its chain, binding `formal`
    /// as `name`: it sees that formal and every formal `prefix` sees.
    fn next_prefix(&mut self, prefix: ScopeId, owner: SymbolId, name: &str, formal: SymbolId) -> ScopeId {
        let (chain, position) = self.prefixes[&prefix];
        assert_eq!(position + 1, self.prefix_chains[chain as usize].scopes, "a formal prefix extends the newest prefix");
        let next = self.new_scope(Some(prefix), ScopeRole::Owned(owner));
        self.prefix_chains[chain as usize].scopes += 1;
        self.prefixes.insert(next, (chain, position + 1));
        self.bind(next, name, formal);
        next
    }

    /// Bind `name` in `scope`, replacing an earlier binding (callers check duplicates).
    /// A binding in a formal prefix scope is recorded in its chain as well.
    fn bind(&mut self, scope: ScopeId, name: &str, symbol: SymbolId) {
        *self.lookup_cache.get_mut() = crate::intern::map();
        self.counters.bindings.bump();
        if let Some(&(chain, position)) = self.prefixes.get(&scope) {
            let positions = self.prefix_chains[chain as usize].names.entry(name.to_owned()).or_default();
            match positions.binary_search_by_key(&position, |&(at, _)| at) {
                Ok(index) => {
                    positions[index].1 = symbol;
                }
                Err(index) => {
                    positions.insert(index, (position, symbol));
                }
            }
        }
        match self.scopes[scope].names {
            NamesRef::Own(ref mut names) => names.insert(name, symbol),
            NamesRef::Exports(exports) => self.exports[exports].insert(name, symbol),
        }
    }

    /// Declare `symbol` in `scope` (`Resolver._insert`): a name already there is
    /// `E_DUPLICATE` and the symbol stays undeclared.
    fn insert(&mut self, scope: ScopeId, symbol: SymbolId, at: &'a Value) {
        let name = self.symbols[symbol].name.clone();
        if let Some(existing) = self.names(scope).get(&name) {
            let _ = self.error("E_DUPLICATE", format!("duplicate declaration {name}"), at, scope, &[existing]);
            return;
        }
        self.bind(scope, &name, symbol);
        self.declared.push(symbol);
    }

    fn origin_file(&self, origin: Origin<'a>) -> &str {
        match origin {
            Origin::Builtin => "<builtin>",
            Origin::Node { file, .. } => &self.files[file].path,
        }
    }

    /// The file a scope belongs to (`Resolver.scope_file`), from its role in one step.
    pub fn scope_file(&self, scope: ScopeId) -> &str {
        self.counters.provenance.bump();
        match self.scopes[scope].role {
            ScopeRole::Builtins => "<input>",
            ScopeRole::File(file) => &self.files[file].path,
            ScopeRole::Owned(owner) => self.origin_file(self.symbols[owner].origin),
        }
    }

    pub fn note(&self, symbol: SymbolId) -> Note {
        let s = &self.symbols[symbol];
        let (line, column) = s.origin.position();
        Note { file: self.origin_file(s.origin).to_owned(), line, column, declaration: s.name.clone() }
    }

    /// Record a diagnostic as `Resolver.error` does, then stop.
    fn error(&mut self, code: &'static str, message: String, at: &Value, scope: ScopeId, related: &[SymbolId]) -> Stop {
        let mut notes: Vec<Note> = Vec::new();
        for &symbol in related {
            let note = self.note(symbol);
            if !notes.contains(&note) {
                notes.push(note);
            }
        }
        self.report(code, message, at, scope, notes)
    }

    /// Record a diagnostic with notes given directly, for syntax without a symbol (such
    /// as a specialization's formals).
    fn report(&mut self, code: &'static str, message: String, at: &Value, scope: ScopeId, notes: Vec<Note>) -> Stop {
        let file = self.scope_file(scope).to_owned();
        let (line, column) = position(at);
        self.diagnostics.record(Diagnostic { code, message, file, line, column, related: notes, source_node: Some(at as *const Value as usize), cycle_origin: None });
        Stop
    }
}
