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
mod packs;
mod parity;
pub(crate) mod references;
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
    scopes: Arena<ScopeId, Scope>,
    files: Arena<FileId, File<'a>>,
    file_index: files::FileIndex,
    exports: Arena<ExportsId, Names>,
    builtins: ScopeId,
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
    /// invalidate the cache; negative results are cached as well.
    lookup_cache: RefCell<Map<(ScopeId, String), Option<SymbolId>>>,
    /// Stack position when linking started, and the deepest link nesting and stack use.
    stack_top: usize,
    deepest_link: usize,
    link_stack_bytes: usize,
}

// ---- Read access ------------------------------------------------------------------------

impl<'a> Core<'a> {
    pub fn symbol(&self, id: SymbolId) -> &Symbol<'a> {
        &self.symbols[id]
    }

    pub fn symbols(&self) -> impl Iterator<Item = (SymbolId, &Symbol<'a>)> {
        self.symbols.iter()
    }

    pub(crate) fn grammar(&self) -> Grammar<'a> {
        self.grammar
    }

    pub(crate) fn parser(&self) -> &'a garns_syntax::Parser {
        self.grammar.parser()
    }

    pub(crate) fn intrinsic(&self, name: &str) -> Option<SymbolId> {
        self.names(self.builtins).get(name)
    }

    /// Root scopes in document order, without a filesystem or scope scan.
    pub fn file_scopes(&self) -> impl Iterator<Item = (&str, ScopeId)> {
        self.files.iter().map(|(_, file)| (file.path.as_str(), file.scope))
    }

    pub fn lookup(&self, name: &str, scope: ScopeId) -> Option<SymbolId> {
        let key = name.to_owned();
        let mut current = Some(scope);
        let mut traversed = Vec::new();
        let mut result = None;
        while let Some(id) = current {
            if let Some(&cached) = self.lookup_cache.borrow().get(&(id, key.clone())) {
                result = cached;
                break;
            }
            self.counters.lookups.bump();
            traversed.push(id);
            if let Some(symbol) = self.names(id).get(name) {
                result = Some(symbol);
                break;
            }
            current = self.scopes[id].parent;
        }
        let mut cache = self.lookup_cache.borrow_mut();
        for scope in traversed {
            cache.insert((scope, key.clone()), result);
        }
        result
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

    /// Bind `name` in `scope`, replacing an earlier binding (callers check duplicates).
    fn bind(&mut self, scope: ScopeId, name: &str, symbol: SymbolId) {
        *self.lookup_cache.get_mut() = crate::intern::map();
        self.counters.bindings.bump();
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
    pub(crate) fn scope_file(&self, scope: ScopeId) -> &str {
        self.counters.provenance.bump();
        match self.scopes[scope].role {
            ScopeRole::Builtins => "<input>",
            ScopeRole::File(file) => &self.files[file].path,
            ScopeRole::Owned(owner) => self.origin_file(self.symbols[owner].origin),
        }
    }

    pub(crate) fn note(&self, symbol: SymbolId) -> Note {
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
        self.diagnostics.record(Diagnostic { code, message, file, line, column, related: notes, source_node: Some(at as *const Value as usize) });
        Stop
    }
}
