//! Owned, read-only views of published scheduler results.
//!
//! Library roots include plain records and scalar-result aliases. Selected
//! application worlds publish owned records, resources, checked callables and
//! expression/syntax graphs. Unsupported features fail explicitly. Transport
//! records, portable IDs and Python wrappers consume this immutable arena.

mod build;
mod components;
mod expression;
#[allow(dead_code)]
pub(crate) mod generated;
mod import;
pub use expression::{Expression, Syntax};
use expression::{ExpressionDetails, ExpressionNode, SyntaxIdentity, SyntaxNode};
mod json_profile;
mod json_read;
mod literals;
pub use literals::RuntimeLiteral;
mod references;
mod roots;
mod text;
mod text_v2;
mod type_views;
use type_views::Attachment;
pub use type_views::{Requirement, TargetAttachment};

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

pub use build::{
    resolve_application_documents, resolve_application_program,
    resolve_documents, resolve_library_program, resolve_program,
};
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

#[derive(Clone, Debug)]
enum View {
    Base,
    Callable {
        parameters: Vec<usize>,
        body: Option<usize>,
        implementation_kind: &'static str,
    },
    World {
        declarations: Vec<usize>,
    },
    Resource {
        row_type: Option<usize>,
        identity_paths: Option<Vec<Vec<String>>>,
    },
    Type {
        fields: Vec<usize>,
    },
    CheckedType {
        fields: Vec<usize>,
        base_type: usize,
        requires: Vec<usize>,
    },
    Concept {
        condition: usize,
        constant_value: Option<usize>,
    },
    CheckedResource {
        row_type: Option<usize>,
        fields: Vec<usize>,
        identity_paths: Option<Vec<Vec<String>>>,
        constraints: Vec<usize>,
        target_name: Option<Attachment>,
    },
    Relation {
        declared_row: usize,
        key_paths: Vec<Vec<String>>,
        query: Option<usize>,
        forwarded_fields: Vec<usize>,
    },
    Field {
        declared_type: usize,
    },
    Alias {
        target: usize,
    },
    ValueAlias {
        value: usize,
    },
    Constant {
        value: usize,
    },
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
enum Target {
    Declaration(usize),
    Value(usize),
    Pack(usize),
}

#[derive(Debug, Default)]
struct Context {
    role: &'static str,
    arguments: Vec<Target>,
    bindings: Vec<(usize, Target)>,
    definition: Option<String>,
    identity_owner: Option<usize>,
    // Stable identity dependency, without physical declaration ownership.
    identity_anchor: Option<usize>,
}

#[derive(Debug)]
struct Node {
    name: String,
    kind: Kind,
    path: Vec<String>,
    origin: Option<Origin>,
    view: View,
    context: Context,
}

#[derive(Debug)]
struct Root {
    role: &'static str,
    request: RootRequest,
    declaration: Option<usize>,
    diagnostics: Vec<usize>,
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

#[derive(Debug, Default)]
pub(super) struct FieldExpressions {
    pub defaults: Vec<usize>,
    pub policies: Vec<usize>,
}

#[derive(Debug)]
pub(super) struct RequirementNode {
    pub(super) role: &'static str,
    pub(super) expression: usize,
    pub(super) origin: Option<Origin>,
}

#[derive(Debug)]
struct Data {
    identity: Arc<()>,
    nodes: Vec<Node>,
    values: Vec<Constant>,
    constant_identities: Vec<usize>,
    runtime_literals: Vec<RuntimeLiteral>,
    field_expressions: std::collections::BTreeMap<usize, FieldExpressions>,
    requirements: Vec<RequirementNode>,
    declaration_requirements: std::collections::BTreeMap<usize, Vec<usize>>,
    declaration_target_scopes: std::collections::BTreeMap<usize, Vec<Attachment>>,
    packs: Vec<Vec<Target>>,
    expressions: Vec<ExpressionNode>,
    syntax: Vec<SyntaxNode>,
    roots: Vec<Root>,
    diagnostics: Vec<GraphDiagnostic>,
    audit: RouteAudit,
    work: Work,
    // Nonsemantic canonical encoding cache. Import preserves external IDs;
    // this is counted as retained transport bytes, not a second resolver.
    imported_text: Option<String>,
    metadata: components::Metadata,
}

fn canonical_value_identities(values: &[Constant]) -> Vec<usize> {
    let mut canonical = std::collections::HashMap::new();
    values
        .iter()
        .enumerate()
        .map(|(index, value)| *canonical.entry(value).or_insert(index))
        .collect()
}

// Follow declared field links only; this inspects an immutable published graph
// and never resumes name resolution. Work is bounded by the supplied path.
fn field_members(nodes: &[Node], mut node: usize) -> Option<&[usize]> {
    let mut seen = std::collections::BTreeSet::new();
    loop {
        if !seen.insert(node) {
            return None;
        }
        match &nodes[node].view {
            View::Type { fields } => return Some(fields),
            View::CheckedType {
                fields, base_type, ..
            } => {
                if !fields.is_empty() {
                    return Some(fields);
                }
                node = *base_type;
            }
            View::Resource { row_type, .. } => node = (*row_type)?,
            View::CheckedResource { fields, .. } => return Some(fields),
            _ => return None,
        }
    }
}
fn field_path(nodes: &[Node], mut node: usize, parts: &[String]) -> Option<usize> {
    if parts.is_empty() {
        return None;
    }
    for (index, part) in parts.iter().enumerate() {
        let fields = field_members(nodes, node)?;
        let field = fields
            .iter()
            .copied()
            .find(|&field| nodes[field].name == *part)?;
        node = field;
        if index + 1 < parts.len() {
            let View::Field { declared_type } = nodes[field].view else {
                return None;
            };
            node = declared_type;
        }
    }
    Some(node)
}

// Owned records and fields share their component's captured binding table in
// memory. The portable writer emits the same shared binding-sequence identity.
fn binding_context(data: &Data, mut node: usize) -> &Context {
    loop {
        let context = &data.nodes[node].context;
        if !context.bindings.is_empty()
            || !matches!(
                context.role,
                "owned_record"
                    | "owned_field"
                    | "owned_resource"
                    | "owned_callable"
                    | "owned_type"
                    | "owned_concept"
                    | "owned_signature"
                    | "owned_alias"
                    | "enum_variant"
                    | "checked_declaration"
                    | "runtime_parameter"
                    | "runtime_local"
            )
        {
            return context;
        }
        let Some(owner) = context.identity_owner else {
            return context;
        };
        node = owner;
    }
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

    pub fn worlds(&self) -> impl Iterator<Item = Declaration> + '_ {
        let mut seen = std::collections::BTreeSet::new();
        self.data
            .roots
            .iter()
            .filter(|root| root.role == "world")
            .filter_map(move |root| root.declaration.filter(|node| seen.insert(*node)))
            .map(|node| Declaration {
                data: self.data.clone(),
                node,
            })
    }

    pub fn node_count(&self) -> usize {
        self.data.nodes.len()
            + self.data.values.len()
            + self.data.packs.len()
            + self.data.expressions.len()
            + self.data.syntax.len()
            + self.data.runtime_literals.len()
            + self.data.metadata.views.len()
            + self.data.metadata.edges.len()
            + self.data.metadata.lookups.len()
    }

    pub fn state(&self) -> &'static str {
        if self
            .data
            .roots
            .iter()
            .any(|root| root.declaration.is_none())
        {
            "failed"
        } else {
            "complete"
        }
    }

    pub fn diagnostics(&self) -> &[GraphDiagnostic] {
        &self.data.diagnostics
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
    pub fn role(&self) -> &'static str {
        self.data.roots[self.index].role
    }

    pub fn request(&self) -> &RootRequest {
        &self.data.roots[self.index].request
    }

    pub fn declaration(&self) -> Option<Declaration> {
        self.data.roots[self.index]
            .declaration
            .map(|node| Declaration {
                data: self.data.clone(),
                node,
            })
    }

    pub fn state(&self) -> &'static str {
        if self.data.roots[self.index].declaration.is_some() {
            "complete"
        } else {
            "failed"
        }
    }

    pub fn diagnostics(&self) -> impl ExactSizeIterator<Item = &GraphDiagnostic> {
        self.data.roots[self.index]
            .diagnostics
            .iter()
            .map(|&index| &self.data.diagnostics[index])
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
            node: {
                let canonical = self.data.metadata.canonical_reference(self.node);
                if let View::Constant { value } = self.data.nodes[canonical].view {
                    self.data.nodes.len() + self.data.constant_identities[value]
                } else {
                    canonical
                }
            },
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

    pub fn arguments(&self) -> impl ExactSizeIterator<Item = ArgumentView> + '_ {
        self.data.nodes[self.node]
            .context
            .arguments
            .iter()
            .map(|&target| ArgumentView {
                data: self.data.clone(),
                target,
            })
    }

    pub fn bindings(&self) -> impl ExactSizeIterator<Item = (Declaration, ArgumentView)> + '_ {
        binding_context(&self.data, self.node)
            .bindings
            .iter()
            .map(|&(formal, target)| {
                (
                    Declaration {
                        data: self.data.clone(),
                        node: formal,
                    },
                    ArgumentView {
                        data: self.data.clone(),
                        target,
                    },
                )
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

    pub fn constant_value(&self) -> Option<ValueView> {
        let value = match self.data.nodes[self.node].view {
            View::ValueAlias { value } | View::Constant { value } => value,
            View::Concept {
                constant_value: Some(value),
                ..
            } => value,
            _ => return None,
        };
        Some(ValueView {
            data: self.data.clone(),
            index: value,
        })
    }

    /// Type-view fields; None means this declaration does not expose a type view.
    /// Supported scalar builtin types have an empty field collection.
    pub fn fields(&self) -> Option<impl ExactSizeIterator<Item = Declaration> + '_> {
        let fields = match &self.data.nodes[self.node].view {
            View::Type { fields } | View::CheckedType { fields, .. } => fields,
            _ => return None,
        };
        Some(fields.iter().map(|&node| Declaration {
            data: self.data.clone(),
            node,
        }))
    }

    pub fn declarations(&self) -> Option<impl Iterator<Item = Declaration> + '_> {
        let View::World { declarations } = &self.data.nodes[self.node].view else {
            return None;
        };
        Some(
            declarations
                .iter()
                .copied()
                .filter(|&node| self.data.nodes[node].kind != Kind::Instance)
                .map(|node| Declaration {
                    data: self.data.clone(),
                    node,
                }),
        )
    }

    /// Context-preserving lookup in the current immutable graph contract.
    pub fn lookup_path(&self, parts: &[String]) -> Result<Option<Declaration>, LookupError> {
        self.data
            .metadata
            .find(&self.data.nodes, self.node, parts)
            .map(|node| {
                node.map(|node| Declaration {
                    data: self.data.clone(),
                    node,
                })
            })
            .map_err(|failure| LookupError {
                code: failure.code,
                message: failure.message,
                unsupported: failure.unsupported,
            })
    }
    pub fn find(&self, parts: &[String]) -> Option<Declaration> {
        self.lookup_path(parts).ok().flatten()
    }

    pub fn row_type(&self) -> Option<Declaration> {
        let (View::Resource {
            row_type: Some(node),
            ..
        }
        | View::CheckedResource {
            row_type: Some(node),
            ..
        }) = self.data.nodes[self.node].view
        else {
            return None;
        };
        Some(Declaration {
            data: self.data.clone(),
            node,
        })
    }

    pub fn resource_fields(&self) -> Option<impl ExactSizeIterator<Item = Declaration> + '_> {
        let fields: &[usize] = match &self.data.nodes[self.node].view {
            View::CheckedResource { fields, .. } => fields,
            View::Resource { row_type, .. } => row_type
                .and_then(|row| field_members(&self.data.nodes, row))
                .unwrap_or(&[]),
            _ => return None,
        };
        Some(fields.iter().map(|&node| Declaration {
            data: self.data.clone(),
            node,
        }))
    }

    pub fn identity_paths(&self) -> Option<&[Vec<String>]> {
        let identity_paths = match &self.data.nodes[self.node].view {
            View::Resource { identity_paths, .. }
            | View::CheckedResource { identity_paths, .. } => identity_paths,
            _ => return None,
        };
        identity_paths.as_deref()
    }

    pub fn parameters(&self) -> Option<impl ExactSizeIterator<Item = Declaration> + '_> {
        let View::Callable { parameters, .. } = &self.data.nodes[self.node].view else {
            return None;
        };
        Some(parameters.iter().map(|&node| Declaration {
            data: self.data.clone(),
            node,
        }))
    }
    pub fn body(&self) -> Option<Expression> {
        let View::Callable { body, .. } = self.data.nodes[self.node].view else {
            return None;
        };
        body.map(|index| Expression {
            data: self.data.clone(),
            index,
        })
    }
    pub fn implementation_kind(&self) -> Option<&'static str> {
        let View::Callable {
            implementation_kind,
            ..
        } = self.data.nodes[self.node].view
        else {
            return None;
        };
        Some(implementation_kind)
    }
    fn field_facet_node(&self) -> usize {
        if self.data.field_expressions.get(&self.node).is_some_and(|roots| !roots.defaults.is_empty() || !roots.policies.is_empty()) {
            return self.node;
        }
        let canonical = self.data.metadata.canonical_reference(self.node);
        self.data.metadata.contextual_referent(canonical).unwrap_or(canonical)
    }
    pub fn default_expression(&self) -> Option<Expression> {
        self.data
            .field_expressions
            .get(&self.field_facet_node())
            .and_then(|roots| (roots.defaults.len() == 1).then(|| roots.defaults[0]))
            .map(|index| Expression {
                data: self.data.clone(),
                index,
            })
    }
    pub fn default_expressions(&self) -> impl ExactSizeIterator<Item = Expression> + '_ {
        self.data
            .field_expressions
            .get(&self.field_facet_node())
            .map(|roots| roots.defaults.as_slice())
            .unwrap_or(&[])
            .iter()
            .map(|&index| Expression {
                data: self.data.clone(),
                index,
            })
    }
    pub fn policy_expressions(&self) -> impl ExactSizeIterator<Item = Expression> + '_ {
        self.data
            .field_expressions
            .get(&self.field_facet_node())
            .map(|roots| roots.policies.as_slice())
            .unwrap_or(&[])
            .iter()
            .map(|&index| Expression {
                data: self.data.clone(),
                index,
            })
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

/// Metadata-only lookup failure; unavailable queries never become successes.
#[derive(Debug)]
pub struct LookupError {
    code: &'static str,
    message: String,
    unsupported: bool,
}
impl LookupError {
    pub fn code(&self) -> &'static str {
        self.code
    }
    pub fn unsupported(&self) -> bool {
        self.unsupported
    }
}
impl std::fmt::Display for LookupError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "{}: {}", self.code, self.message)
    }
}
impl std::error::Error for LookupError {}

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

/// A bound argument: declaration, immutable value or shared ordered pack.
#[derive(Clone, Debug)]
pub struct ArgumentView {
    data: Arc<Data>,
    target: Target,
}

impl ArgumentView {
    pub fn declaration(&self) -> Option<Declaration> {
        if let Target::Declaration(node) = self.target {
            Some(Declaration {
                data: self.data.clone(),
                node,
            })
        } else {
            None
        }
    }

    pub fn value(&self) -> Option<ValueView> {
        if let Target::Value(index) = self.target {
            Some(ValueView {
                data: self.data.clone(),
                index,
            })
        } else {
            None
        }
    }

    pub fn items(&self) -> Option<impl ExactSizeIterator<Item = ArgumentView> + '_> {
        if let Target::Pack(index) = self.target {
            Some(self.data.packs[index].iter().map(|&target| ArgumentView {
                data: self.data.clone(),
                target,
            }))
        } else {
            None
        }
    }
}

/// Owned diagnostic output; imported diagnostic codes do not borrow compiler data.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct GraphDiagnostic {
    pub code: String,
    pub message: String,
    pub origin: Option<Origin>,
    pub related: Vec<GraphRelated>,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct GraphRelated {
    pub message: String,
    pub origin: Option<Origin>,
}
