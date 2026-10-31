//! Symbols, scopes and diagnostics of the resolver core (Rust resolver plan, Phase 2).
//!
//! Symbols and scopes live in arenas and are referred to by index. A scope's name table
//! keeps insertion order beside a hash index, so lookups are O(1) and anything that
//! reaches output can follow authoring order (plan R1, R5).

use std::collections::BTreeSet;

use garns_syntax::Value;

use crate::intern::{map, Map};

pub type SymbolId = usize;
pub type ScopeId = usize;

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

pub struct Scope {
    pub parent: Option<ScopeId>,
    pub owner: Option<SymbolId>,
    pub names: NamesRef,
}

/// A scope's name table, or a view of another table (a package's members are its
/// target file's export table, shared, as in the Python reference).
pub enum NamesRef {
    Own(Names),
    Exports(usize), // index into Core::exports
}

/// Where a symbol was declared; builtins have no syntax node.
#[derive(Clone, Copy)]
pub enum Origin<'a> {
    Node(&'a Value),
    Builtin,
}

pub struct Symbol<'a> {
    pub name: String,
    pub kind: String,
    pub origin: Origin<'a>,
    pub file: String,
    pub scope: ScopeId,
    pub visibility: String,
    pub flags: BTreeSet<Option<String>>,
    pub members: Option<ScopeId>,
    pub formals: Vec<SymbolId>,
    pub constraint: Option<&'a Value>,
    pub default: Option<&'a Value>,
    pub constraint_scope: Option<ScopeId>,
    pub declared_type: Option<&'a Value>,
    pub declaration_only: bool,
}

#[derive(Clone, PartialEq, Eq, PartialOrd, Ord, Debug)]
pub struct Note {
    pub file: String,
    pub line: usize,
    pub column: usize,
    pub declaration: String,
}

#[derive(Clone, Debug)]
pub struct Diagnostic {
    pub code: &'static str,
    pub message: String,
    pub file: String,
    pub line: usize,
    pub column: usize,
    pub related: Vec<Note>,
}

/// Raised once a diagnostic is recorded, as the reference's `StopResolution`.
#[derive(Debug)]
pub struct Stop;

pub type Outcome<T> = Result<T, Stop>;
