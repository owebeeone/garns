//! Symbols, scopes and diagnostics of the resolver core (Rust resolver plan, Phase 2).
//!
//! Symbols, scopes, files and export tables live in arenas addressed by distinct ID
//! types, so an ID of one arena cannot index another. What only one role of symbol
//! has (a declaration's members, a formal's constraint, a package's export view) lives
//! in that role's variant of `Entity`, so it cannot be set on another role. A scope's
//! name table keeps insertion order beside a hash index: lookups are O(1) and anything
//! that reaches output can follow authoring order (plan R1, R5).

use std::cell::Cell;
use std::marker::PhantomData;
use std::ops::{Index, IndexMut};

use garns_syntax::Value;

use super::kinds::{FormalCategory, Kind, Modifiers, ParameterKind, Visibility};
use crate::cst::position;
use crate::intern::{map, Map};

/// An arena index.
pub trait Id: Copy {
    fn from_index(index: usize) -> Self;
    fn index(self) -> usize;
}

macro_rules! ids {
    ($($(#[$doc:meta])* $name:ident;)*) => {$(
        $(#[$doc])*
        #[derive(Clone, Copy, PartialEq, Eq, Hash, PartialOrd, Ord, Debug)]
        pub struct $name(u32);

        impl Id for $name {
            fn from_index(index: usize) -> Self {
                Self(u32::try_from(index).expect("arena index fits in u32"))
            }

            fn index(self) -> usize {
                self.0 as usize
            }
        }
    )*};
}

ids! {
    /// A symbol of `Core`.
    SymbolId;
    /// A scope of `Core`.
    ScopeId;
    /// A file of the program.
    FileId;
    /// A file's export table.
    ExportsId;
}

/// Storage addressed by one ID type. Items are only ever appended.
pub struct Arena<I, T> {
    items: Vec<T>,
    ids: PhantomData<I>,
}

impl<I: Id, T> Arena<I, T> {
    pub fn new() -> Self {
        Self { items: Vec::new(), ids: PhantomData }
    }

    /// The ID the next `push` returns, for items that must name themselves.
    pub fn next_id(&self) -> I {
        I::from_index(self.items.len())
    }

    pub fn push(&mut self, item: T) -> I {
        self.items.push(item);
        I::from_index(self.items.len() - 1)
    }

    pub fn len(&self) -> usize {
        self.items.len()
    }

    pub fn is_empty(&self) -> bool {
        self.items.is_empty()
    }

    pub fn iter(&self) -> impl Iterator<Item = (I, &T)> {
        self.items.iter().enumerate().map(|(index, item)| (I::from_index(index), item))
    }
}

impl<I: Id, T> Default for Arena<I, T> {
    fn default() -> Self {
        Self::new()
    }
}

impl<I: Id, T> Index<I> for Arena<I, T> {
    type Output = T;

    fn index(&self, id: I) -> &T {
        &self.items[id.index()]
    }
}

impl<I: Id, T> IndexMut<I> for Arena<I, T> {
    fn index_mut(&mut self, id: I) -> &mut T {
        &mut self.items[id.index()]
    }
}

/// An insertion-ordered map from names to symbols.
#[derive(Default)]
pub struct Names {
    order: Vec<(String, SymbolId)>,
    index: Map<String, usize>,
}

impl Names {
    pub fn new() -> Self {
        Self { order: Vec::new(), index: map() }
    }

    pub fn get(&self, name: &str) -> Option<SymbolId> {
        self.index.get(name).map(|&i| self.order[i].1)
    }

    pub fn contains(&self, name: &str) -> bool {
        self.index.contains_key(name)
    }

    /// Insert or replace, keeping the first insertion position (as a Python dict does).
    pub fn insert(&mut self, name: &str, symbol: SymbolId) {
        if let Some(&i) = self.index.get(name) {
            self.order[i].1 = symbol;
        } else {
            self.index.insert(name.to_owned(), self.order.len());
            self.order.push((name.to_owned(), symbol));
        }
    }

    pub fn iter(&self) -> impl Iterator<Item = (&str, SymbolId)> {
        self.order.iter().map(|(n, s)| (n.as_str(), *s))
    }
}

/// What a scope belongs to. Every scope has exactly one role, so a scope's file is
/// known without walking or scanning.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum ScopeRole {
    Builtins,
    /// The root scope of a file.
    File(FileId),
    /// A scope owned by a symbol: its members, or a formal prefix of its header.
    Owned(SymbolId),
}

pub struct Scope {
    pub parent: Option<ScopeId>,
    pub role: ScopeRole,
    pub names: NamesRef,
}

/// A scope's name table, or a view of a file's export table (a package's members are
/// its target file's exports, shared, as in the Python reference).
pub enum NamesRef {
    Own(Names),
    Exports(ExportsId),
}

/// Where a symbol was declared; builtins have no file or syntax.
#[derive(Clone, Copy)]
pub enum Origin<'a> {
    Builtin,
    Node { file: FileId, node: &'a Value },
}

impl<'a> Origin<'a> {
    pub fn node(self) -> Option<&'a Value> {
        match self {
            Self::Node { node, .. } => Some(node),
            Self::Builtin => None,
        }
    }

    pub fn position(self) -> (usize, usize) {
        self.node().map_or((1, 1), position)
    }
}

pub struct Symbol<'a> {
    pub name: String,
    pub origin: Origin<'a>,
    /// The scope the symbol was declared in.
    pub scope: ScopeId,
    pub visibility: Visibility,
    /// Template formals (of a declaration, a builtin type or a family formal).
    pub formals: Vec<SymbolId>,
    pub entity: Entity<'a>,
}

/// The role of a symbol and the data only that role has.
pub enum Entity<'a> {
    /// A builtin type, function, constructor or constant.
    Builtin(Kind),
    Declaration(Declaration<'a>),
    EnumVariant,
    Formal(Formal<'a>),
    /// An import's package. Its members are the target file's export table.
    Package { members: ScopeId },
}

pub struct Declaration<'a> {
    pub kind: Kind,
    pub members: ScopeId,
    pub modifiers: Modifiers,
    pub declared_type: Option<&'a Value>,
    /// A module or world declared without a body.
    pub declaration_only: bool,
}

pub struct Formal<'a> {
    pub role: FormalRole,
    pub constraint: Option<&'a Value>,
    pub default: Option<&'a Value>,
    /// The scope the constraint and default are read in: the header up to this formal.
    pub constraint_scope: ScopeId,
}

/// A formal's category; a module-family formal carries its members.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum FormalRole {
    Tagged(ParameterKind),
    Module,
    Family { members: ScopeId },
    Pack,
}

impl FormalRole {
    pub fn category(self) -> FormalCategory {
        match self {
            Self::Tagged(kind) => FormalCategory::Tagged(kind),
            Self::Module => FormalCategory::Module,
            Self::Family { .. } => FormalCategory::Family,
            Self::Pack => FormalCategory::Pack,
        }
    }
}

impl<'a> Symbol<'a> {
    pub fn kind(&self) -> Kind {
        match &self.entity {
            Entity::Builtin(kind) => *kind,
            Entity::Declaration(declaration) => declaration.kind,
            Entity::EnumVariant => Kind::EnumVariant,
            Entity::Formal(_) => Kind::Parameter,
            Entity::Package { .. } => Kind::Package,
        }
    }

    /// The symbol's member scope, if it has one.
    pub fn members(&self) -> Option<ScopeId> {
        match &self.entity {
            Entity::Declaration(declaration) => Some(declaration.members),
            Entity::Formal(Formal { role: FormalRole::Family { members }, .. }) => Some(*members),
            Entity::Package { members } => Some(*members),
            _ => None,
        }
    }

    pub fn declaration(&self) -> Option<&Declaration<'a>> {
        match &self.entity {
            Entity::Declaration(declaration) => Some(declaration),
            _ => None,
        }
    }
}

#[derive(Clone, PartialEq, Eq, PartialOrd, Ord, Debug)]
pub struct Note {
    pub file: String,
    pub line: usize,
    pub column: usize,
    pub declaration: String,
}

#[derive(Clone)]
pub struct Diagnostic {
    pub code: &'static str,
    pub message: String,
    pub file: String,
    pub line: usize,
    pub column: usize,
    pub related: Vec<Note>,
    /// Internal source identity for causal adapters; never part of report output.
    pub(crate) source_node: Option<usize>,
    /// Exact retained SCC ownership, shared through internal error propagation.
    /// Neither source locations nor formatted diagnostics identify a cycle.
    /// This identity is never reported or used to order public diagnostics.
    pub(crate) cycle_origin: Option<std::sync::Arc<()>>,
}

impl std::fmt::Debug for Diagnostic {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("Diagnostic").field("code", &self.code).field("message", &self.message)
            .field("file", &self.file).field("line", &self.line).field("column", &self.column)
            .field("related", &self.related).finish()
    }
}

/// Diagnostics in first-report order. A repeat of the same code, message and position
/// adds its notes to the first report, as `Resolver.error` does.
#[derive(Default)]
pub struct Diagnostics {
    list: Vec<Diagnostic>,
    index: Map<(&'static str, String, String, usize, usize), usize>,
    attempted_epoch: u64,
    related_context: Vec<Note>,
    recorded: Vec<usize>,
}

impl Diagnostics {
    pub fn record(&mut self, mut diagnostic: Diagnostic) {
        self.note_cached_failure();
        for note in &self.related_context {
            if !diagnostic.related.contains(note) {
                diagnostic.related.push(note.clone());
            }
        }
        let key = (diagnostic.code, diagnostic.message.clone(), diagnostic.file.clone(), diagnostic.line, diagnostic.column);
        if let Some(&existing) = self.index.get(&key) {
            self.recorded.push(existing);
            let related = &mut self.list[existing].related;
            for note in diagnostic.related {
                if !related.contains(&note) {
                    related.push(note);
                }
            }
        } else {
            self.recorded.push(self.list.len());
            self.index.insert(key, self.list.len());
            self.list.push(diagnostic);
        }
    }

    pub(crate) fn related_context_checkpoint(&self) -> usize {
        self.related_context.len()
    }

    pub(crate) fn push_related_context(&mut self, note: Note) {
        if !self.related_context.contains(&note) {
            self.related_context.push(note);
        }
    }

    pub(crate) fn truncate_related_context(&mut self, checkpoint: usize) {
        self.related_context.truncate(checkpoint);
    }

    pub(crate) fn recorded_checkpoint(&self) -> usize {
        self.recorded.len()
    }

    pub(crate) fn recorded_since(&self, checkpoint: usize) -> Vec<usize> {
        let mut recorded = self.recorded[checkpoint..].to_vec();
        recorded.sort_unstable();
        recorded.dedup();
        recorded
    }

    /// Reuse actual recorded causes, adding only the active caller's source notes.
    pub(crate) fn replay_failures(&mut self, recorded: &[usize]) {
        self.note_cached_failure();
        for &index in recorded {
            let related = &mut self.list[index].related;
            for note in &self.related_context {
                if !related.contains(note) {
                    related.push(note.clone());
                }
            }
            self.recorded.push(index);
        }
    }

    /// Every diagnostic attempt advances validation state, including deduplicated ones.
    pub fn attempted_epoch(&self) -> u64 {
        self.attempted_epoch
    }

    /// Propagate an already recorded failed dependency without duplicating its presentation.
    pub fn note_cached_failure(&mut self) {
        self.attempted_epoch = self.attempted_epoch.saturating_add(1);
    }

    pub fn as_slice(&self) -> &[Diagnostic] {
        &self.list
    }
}

/// Raised once a diagnostic is recorded, as the reference's `StopResolution`.
#[derive(Debug)]
pub struct Stop;

pub type Outcome<T> = Result<T, Stop>;

/// A syntax shape the grammar does not produce. Never turned into a default value:
/// it stops the core with an internal error.
#[derive(Clone, Debug)]
pub struct Malformed {
    pub what: String,
    pub line: usize,
    pub column: usize,
}

impl Malformed {
    pub fn at(node: &Value, what: impl Into<String>) -> Self {
        let (line, column) = position(node);
        Self { what: what.into(), line, column }
    }
}

/// A work counter (plan R2). Interior mutability lets read-only passes, such as the
/// parity dump, count their work too.
#[derive(Default, Clone, Debug)]
pub struct Counter(Cell<u64>);

impl Counter {
    pub fn bump(&self) {
        self.0.set(self.0.get() + 1);
    }

    pub fn get(&self) -> u64 {
        self.0.get()
    }
}

/// Work done by the core, for complexity tests (plan R2).
#[derive(Default, Clone, Debug)]
pub struct Counters {
    /// Scope-chain steps taken by name lookups.
    pub lookups: Counter,
    /// Steps taken to find the file of a scope (diagnostics and the dump).
    pub provenance: Counter,
    /// Files entered by linking.
    pub files_linked: Counter,
    /// Import-stack entries pushed or read (ancestry for cycle messages).
    pub ancestry: Counter,
    /// Names bound into scopes and export tables.
    pub bindings: Counter,
    /// Names looked up against the packs in scope (declaration-time pack rules).
    pub pack_lookups: Counter,
    /// Syntax nodes and owner-index entries visited while finding specializations.
    pub specialization_nodes: Counter,
}
