//! Resolver core (Rust resolver plan, Phase 2): loading, static path admission,
//! declaration collection, scopes, imports and exports.
//!
//! Behavior follows the Python reference up to the point where it starts checking
//! (`Resolver.__init__` followed by `link_file` for every file). `dump` renders the
//! state in the same canonical form as `tools/core_parity.py`, so the two can be
//! compared program by program.

pub mod model;
mod collect;
mod link;
mod parity;
mod syntax;

use garns_syntax::{Parser, Value};

use crate::intern::Map;
use model::*;

pub use parity::core_dump;

#[derive(Clone, Copy, PartialEq, Eq)]
enum FileState {
    Busy,
    Done,
}

struct File<'a> {
    path: String,
    root: &'a Value,
    scope: ScopeId,
}

pub struct Core<'a> {
    parser: &'a Parser,
    pub symbols: Vec<Symbol<'a>>,
    /// The reference's `self.symbols`: declarations in collection order (no formals).
    pub declared: Vec<SymbolId>,
    pub scopes: Vec<Scope>,
    files: Vec<File<'a>>,
    file_index: Map<String, usize>,
    pub exports: Vec<Names>,
    export_index: Map<String, usize>,
    file_state: Map<String, FileState>,
    builtins: ScopeId,
    pub diagnostics: Vec<Diagnostic>,
    diagnostic_index: Map<(String, String, String, usize, usize), usize>,
    /// Name lookups that need more than the core resolves (for example a member of a
    /// created instance), recorded instead of guessed.
    pub unsupported: Vec<String>,
}
