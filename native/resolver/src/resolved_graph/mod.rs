//! Owned, read-only views of published scheduler results.
//!
//! Supported roots are plain records with scalar builtin field types and
//! non-generic aliases resolving to scalar builtin types or exact scalar values. Unsupported graph features fail explicitly. Transport records,
//! portable hash IDs and Python wrappers are separate consumers of this API.

mod build;
#[allow(dead_code)]
pub(crate) mod generated;
mod import;
mod json_profile;
mod json_read;
mod text;

/// Schema-generated portable records; these are not mutable graph views.
pub mod records {
    pub use super::generated::api::*;
    pub use super::generated::validation::{ValidationOptions, ValidationReport};
}

use std::hash::{Hash, Hasher};
use std::sync::Arc;

use crate::declarations::kinds::Kind;
use crate::declarations::model::Diagnostic;
use crate::templates::RouteAudit;

pub use build::{resolve_documents, resolve_program};
pub use garns_values::Constant;
pub use text::{read_records, write_records};

/// A requested authored declaration, with structured, case-preserving names.
#[derive(Clone, Debug)]
pub struct RootRequest {
    pub file: String,
    pub selector: Vec<String>,
}

/// Authored coordinates copied from the parser, with no borrowed syntax nodes.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Origin {
    pub file: String,
    pub line: usize,
    pub column: usize,
    pub end_line: Option<usize>,
    pub end_column: Option<usize>,
}

/// Graph-local identity. Equality includes the owning graph, not just an index.
/// This is not a portable text ID or a database migration identifier.
#[derive(Clone, Debug)]
pub struct Identity {
    owner: Arc<()>,
    node: usize,
}

impl PartialEq for Identity {
    fn eq(&self, other: &Self) -> bool {
        Arc::ptr_eq(&self.owner, &other.owner) && self.node == other.node
    }
}

impl Eq for Identity {}

impl Hash for Identity {
    fn hash<H: Hasher>(&self, state: &mut H) {
        std::ptr::hash(Arc::as_ptr(&self.owner), state);
        self.node.hash(state);
    }
}

#[derive(Debug)]
enum View {
    Type { fields: Vec<usize> },
    Field { declared_type: usize },
    Alias { target: usize },
    ValueAlias { value: usize },
}

#[derive(Debug)]
struct Node {
    name: String,
    kind: Kind,
    path: Vec<String>,
    origin: Option<Origin>,
    view: View,
}

#[derive(Debug)]
struct Root {
    request: RootRequest,
    declaration: usize,
}

/// Construction work, kept outside the semantic node payload.
#[derive(Clone, Debug, Default)]
pub struct Work {
    pub record_visits: u64,
    pub field_visits: u64,
    pub type_requests: u64,
    pub published_nodes: u64,
    pub retained_transport_bytes: u64,
}

#[derive(Debug)]
struct Data {
    identity: Arc<()>,
    nodes: Vec<Node>,
    values: Vec<Constant>,
    roots: Vec<Root>,
    audit: RouteAudit,
    work: Work,
    // Nonsemantic canonical encoding cache. Import preserves external IDs;
    // this is counted as retained transport bytes, not a second resolver.
    imported_text: Option<String>,
}

/// Published graph. Construction has finished; no semantic session is retained.
/// Clones and declaration views share ownership of the same immutable arena.
#[derive(Clone, Debug)]
pub struct ResolvedGraph {
    data: Arc<Data>,
}

impl ResolvedGraph {
    pub fn roots(&self) -> impl ExactSizeIterator<Item = RootView> + '_ {
        (0..self.data.roots.len()).map(|index| RootView {
            data: self.data.clone(),
            index,
        })
    }

    pub fn node_count(&self) -> usize {
        self.data.nodes.len() + self.data.values.len()
    }

    pub fn route_audit(&self) -> &RouteAudit {
        &self.data.audit
    }

    pub fn work(&self) -> &Work {
        &self.data.work
    }
}

/// A selected library root, retaining its request independently of its identity.
#[derive(Clone, Debug)]
pub struct RootView {
    data: Arc<Data>,
    index: usize,
}

impl RootView {
    pub fn request(&self) -> &RootRequest {
        &self.data.roots[self.index].request
    }

    pub fn declaration(&self) -> Declaration {
        Declaration {
            data: self.data.clone(),
            node: self.data.roots[self.index].declaration,
        }
    }
}

/// Read-only declaration handle. It keeps the owning graph alive, even when
/// the original graph/root wrappers have been dropped.
#[derive(Clone, Debug)]
pub struct Declaration {
    data: Arc<Data>,
    node: usize,
}

impl Declaration {
    pub fn identity(&self) -> Identity {
        Identity {
            owner: self.data.identity.clone(),
            node: self.node,
        }
    }

    pub fn name(&self) -> &str {
        &self.data.nodes[self.node].name
    }

    pub fn kind(&self) -> Kind {
        self.data.nodes[self.node].kind
    }

    pub fn path(&self) -> &[String] {
        &self.data.nodes[self.node].path
    }

    pub fn origin(&self) -> Option<&Origin> {
        self.data.nodes[self.node].origin.as_ref()
    }

    /// Resolved alias target, preserving shared declaration identity.
    pub fn alias_target(&self) -> Option<Declaration> {
        let View::Alias { target } = self.data.nodes[self.node].view else {
            return None;
        };
        Some(Declaration {
            data: self.data.clone(),
            node: target,
        })
    }

    /// Exact immutable value target of a scalar-valued alias.
    pub fn alias_value(&self) -> Option<ValueView> {
        let View::ValueAlias { value } = self.data.nodes[self.node].view else {
            return None;
        };
        Some(ValueView {
            data: self.data.clone(),
            index: value,
        })
    }

    /// Type-view fields; None means this declaration does not expose a type view.
    /// Supported scalar builtin types have an empty field collection.
    pub fn fields(&self) -> Option<impl ExactSizeIterator<Item = Declaration> + '_> {
        let View::Type { fields } = &self.data.nodes[self.node].view else {
            return None;
        };
        Some(fields.iter().map(|&node| Declaration {
            data: self.data.clone(),
            node,
        }))
    }

    pub fn declared_type(&self) -> Option<Declaration> {
        let View::Field { declared_type } = self.data.nodes[self.node].view else {
            return None;
        };
        Some(Declaration {
            data: self.data.clone(),
            node: declared_type,
        })
    }
}

/// No partially constructed graph is returned on any failure.
#[derive(Debug)]
pub struct Error {
    code: &'static str,
    message: String,
    origin: Option<Origin>,
    diagnostics: Vec<Diagnostic>,
}

impl Error {
    pub fn code(&self) -> &'static str {
        self.code
    }

    pub fn origin(&self) -> Option<&Origin> {
        self.origin.as_ref()
    }

    /// Original semantic diagnostics, including their related notes.
    pub fn diagnostics(&self) -> &[Diagnostic] {
        &self.diagnostics
    }
}

impl std::fmt::Display for Error {
    fn fmt(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(formatter, "{}: {}", self.code, self.message)
    }
}

impl std::error::Error for Error {}

/// Read-only value node retaining its Rust graph and shared identity.
#[derive(Clone, Debug)]
pub struct ValueView {
    data: Arc<Data>,
    index: usize,
}

impl ValueView {
    pub fn constant(&self) -> &Constant {
        &self.data.values[self.index]
    }

    pub fn identity(&self) -> Identity {
        Identity {
            owner: self.data.identity.clone(),
            node: self.data.nodes.len() + self.index,
        }
    }
}
