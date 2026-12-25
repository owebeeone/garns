//! Owned, read-only views of published scheduler results.
//!
//! Selected worlds retain checked declarations, syntax and linked expressions.
//! Library roots also support plain records and scalar aliases. Transport records,
//! portable hash IDs and Python wrappers are separate consumers of this API.

mod build;
mod extended;
#[allow(dead_code)]
pub(crate) mod generated;
mod import;
mod json_profile;
mod json_read;
mod roots;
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

pub use build::{
    ApplicationDocuments, resolve_application_program, resolve_documents, resolve_library_program,
    resolve_program,
};
pub use garns_values::{Constant, Scalar};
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
    pub start: Option<usize>,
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

/// Ordered, owned syntax of a checked resource clause.
#[derive(Debug)]
pub struct Syntax {
    pub kind: String,
    pub text: Option<String>,
    pub origin: Origin,
    pub children: Vec<Syntax>,
    pub start: Option<usize>,
}

#[derive(Debug)]
enum View {
    Base,
    World {
        declarations: Vec<usize>,
    },
    Resource {
        row_type: Option<usize>,
        identity_paths: Option<Vec<Vec<String>>>,
        constraints: Vec<Syntax>,
    },
    Type {
        fields: Vec<usize>,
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
}

#[derive(Debug)]
struct Attachment {
    module: usize,
    path: Vec<String>,
    origin: Origin,
}

#[derive(Debug)]
pub struct ArithmeticStep {
    pub token: String,
    pub left: usize,
    pub right: usize,
    pub result: usize,
    pub check_result: bool,
}

#[derive(Debug, Default)]
pub struct Expr {
    // Ordered left fold. Each right operand is the next expression child.
    pub arithmetic: Vec<ArithmeticStep>,
    pub children: Vec<Expr>,
    pub ty: Option<usize>,
    pub link: Link,
    // The dependency is the path's name link. Separately retain the
    // checked resource receiving this member lookup and its direction.
    projection: Option<(usize, bool)>,
}
#[derive(Debug, Default)]
pub enum Link {
    #[default]
    Structural,
    Name(usize),
    Value(usize),
    Call(usize, Vec<(Option<String>, Vec<usize>)>),
    Concept(usize),
    Input(usize),
    Literal(usize),
}
#[derive(Debug)]
pub struct Expression {
    pub syntax: Syntax,
    pub root: Expr,
}
#[derive(Debug)]
struct Relationship {
    inverse_order: Option<i64>,
    target: usize,
    inverse: Option<String>,
    deletion: Option<String>,
    optional: bool,
}

fn property_path(path: &str) -> bool {
    path.split('.').all(|name| {
        name.starts_with(|c: char| c.is_ascii_alphabetic() || c == '_')
            && name.chars().all(|c| c.is_ascii_alphanumeric() || c == '_')
    })
}

// Paths alone cannot distinguish two creations in identically named worlds.
// Use actual inventory membership, including every world sharing a provider.
// An explicit external reference can legitimately cross a world boundary.
fn relationship_scopes(nodes: &[Node]) -> std::collections::BTreeMap<usize, &'static str> {
    let mut scopes = std::collections::BTreeMap::new();
    for node in nodes {
        let View::World { declarations } = &node.view else {
            continue;
        };
        let members = declarations
            .iter()
            .copied()
            .collect::<std::collections::BTreeSet<_>>();
        for &field in declarations {
            let Some(edge) = &nodes[field].facts.relationship else {
                continue;
            };
            if members.contains(&edge.target) {
                let source = &nodes[field].path;
                let target = &nodes[edge.target].path;
                let local = source.len() >= 2
                    && !target.is_empty()
                    && source[..source.len() - 2] == target[..target.len() - 1];
                scopes.insert(field, if local { "component" } else { "world" });
            }
        }
    }
    scopes
}

// Build the reverse view only from linked edges. Transport never duplicates
// the index, and portable node ID order need not match live arena order.
fn index_inverses(nodes: &mut [Node], roots: &[Root], imported: bool) -> Result<(), Error> {
    use json_profile::bad;
    let mut fields: Vec<_> = nodes
        .iter()
        .enumerate()
        .filter_map(|(field, node)| {
            let edge = node.facts.relationship.as_ref()?;
            edge.inverse.as_ref().map(|_| (field, edge.target))
        })
        .collect();
    if nodes
        .iter()
        .filter_map(|node| node.facts.relationship.as_ref())
        .any(|edge| edge.inverse.is_none() && edge.inverse_order.is_some())
    {
        return Err(bad("unexpected inverse order"));
    }
    if fields.is_empty() {
        return Ok(());
    }
    // Identical creations can have the same logical path and source origin.
    // Break ties by the first public world and inventory position, both
    // preserved on the wire even when node IDs reorder the arena.
    let mut position = vec![(usize::MAX, usize::MAX); nodes.len()];
    for (world, root) in roots.iter().enumerate() {
        if root.role != "world" {
            continue;
        }
        if let Some(index) = root.declaration
            && let View::World { declarations } = &nodes[index].view
        {
            for (ordinal, &field) in declarations.iter().enumerate() {
                position[field] = position[field].min((world, ordinal));
            }
        }
    }
    // Target only partitions the index. Within a target, path and world
    // inventory suffice except for distinct external creations of one field.
    let key = |(field, target): &(usize, usize)| (*target, &nodes[*field].path, position[*field]);
    fields.sort_by_key(key);
    let mut ordered = Vec::with_capacity(fields.len());
    for group in fields.chunk_by_mut(|a, b| key(a) == key(b)) {
        if group.len() > 1 {
            if imported {
                group.sort_by_key(|&(field, _)| {
                    nodes[field]
                        .facts
                        .relationship
                        .as_ref()
                        .unwrap()
                        .inverse_order
                });
            } else {
                // The retained definition includes the creation file and
                // token header at each level. No coordinates or arena IDs.
                let creation = |&(field, _): &(usize, usize)| {
                    nodes[field]
                        .context
                        .identity_owner
                        .and_then(|row| nodes[row].context.identity_owner)
                        .and_then(|provider| nodes[provider].context.definition.as_deref())
                };
                group.sort_by_key(creation);
                if creation(&group[0]).is_none()
                    || group.windows(2).any(|w| creation(&w[0]) == creation(&w[1]))
                {
                    return Err(bad("indistinguishable external inverse providers"));
                }
            }
        }
        for (ordinal, &(field, target)) in group.iter().enumerate() {
            ordered.push((field, target, (group.len() > 1).then_some(ordinal as i64)));
        }
    }
    for (field, target, rank) in ordered {
        let edge = nodes[field].facts.relationship.as_mut().unwrap();
        if imported && edge.inverse_order != rank {
            return Err(bad("missing or inconsistent inverse order"));
        }
        edge.inverse_order = rank;
        nodes[target].facts.inverse_fields.push(field);
    }
    Ok(())
}

#[derive(Debug, Default)]
struct Facts {
    operators: Vec<(String, usize, usize)>,
    variants: Vec<usize>,
    inverse_fields: Vec<usize>,
    relationship: Option<Relationship>,
    relation_row: Option<usize>,
    keys: Vec<Syntax>,

    body: Option<Expression>,
    parameters: Vec<usize>,
    rules: Vec<Expression>,
    requires: Vec<Expression>,
    requirements: Vec<(&'static str, Origin, Expression)>,
    value: Option<usize>,
    scopes: Vec<Attachment>,
    target_name: Option<Attachment>,
    base: Option<usize>,
}

#[derive(Debug)]
struct Node {
    facts: Facts,
    name: String,
    kind: Kind,
    path: Vec<String>,
    origin: Option<Origin>,
    view: View,
    context: Context,
}

// Shared markers use the receiver's path but name the provider. A nonlocal
// provider may have the same leaf as a direct declaration or another share.
// Qualify only these synthetic labels, leaving the local creation addressable
// and retaining independent evidence of the selected provider on import.
fn shared_marker_labels(nodes: &[Node], declarations: &[usize]) -> Option<Vec<(usize, String)>> {
    let mut counts = std::collections::BTreeMap::new();
    let mut shares = Vec::new();
    for &id in declarations {
        let node = &nodes[id];
        if node.kind != Kind::Shared {
            continue;
        }
        let View::Alias { target } = node.view else {
            return None;
        };
        let (_, receiver) = node.path.split_last()?;
        let (_, provider) = nodes[target].path.split_last()?;
        let (leaf, parent) = provider.split_last()?;
        *counts.entry((receiver, leaf)).or_insert(0usize) += 1;
        shares.push((id, receiver, provider, leaf, parent));
    }
    if !shares.is_empty() {
        for &id in declarations {
            let node = &nodes[id];
            if node.kind != Kind::Shared
                && let Some((leaf, owner)) = node.path.split_last()
                && let Some(count) = counts.get_mut(&(owner, leaf))
            {
                *count += 1;
            }
        }
    }
    let mut labels = Vec::new();
    for (id, receiver, provider, leaf, parent) in shares {
        let label = if receiver != parent && counts[&(receiver, leaf)] > 1 {
            format!("@{}", provider.join("."))
        } else {
            leaf.clone()
        };
        labels.push((id, label));
    }
    Some(labels)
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

#[derive(Debug)]
struct Data {
    identity: Arc<()>,
    nodes: Vec<Node>,
    values: Vec<Constant>,
    packs: Vec<Vec<Target>>,
    roots: Vec<Root>,
    diagnostics: Vec<GraphDiagnostic>,
    audit: RouteAudit,
    work: Work,
    // Nonsemantic canonical encoding cache. Import preserves external IDs;
    // this is counted as retained transport bytes, not a second resolver.
    imported_text: Option<String>,
}

impl View {
    fn is_keyless(&self) -> bool {
        matches!(self, View::Resource { constraints, .. }
            if matches!(&constraints[..], [marker] if marker.kind == "KW_KEYLESS"))
    }
}

// Follow declared field links only; this inspects an immutable published graph
// and never resumes name resolution. Work is bounded by the supplied path.
fn field_path(nodes: &[Node], mut node: usize, parts: &[String]) -> Option<usize> {
    if parts.is_empty() {
        return None;
    }
    for (index, part) in parts.iter().enumerate() {
        if let View::Resource { row_type, .. } = &nodes[node].view {
            node = (*row_type)?;
        } else if matches!(nodes[node].kind, Kind::Source | Kind::View) {
            node = nodes[node].facts.relation_row?;
        }
        let View::Type { fields } = &nodes[node].view else {
            return None;
        };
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
                "owned_record" | "owned_field" | "owned_resource" | "owned_member"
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
        self.data.nodes.len() + self.data.values.len() + self.data.packs.len()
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

    /// A host declaration can describe a typed data slot or a callable.
    pub fn is_callable(&self) -> bool {
        if matches!(self.data.nodes[self.node].view, View::Field { .. }) {
            return false;
        }
        matches!(
            self.kind(),
            Kind::BuiltinFunction
                | Kind::Query
                | Kind::Recipe
                | Kind::Operation
                | Kind::Derived
                | Kind::Policy
                | Kind::Predicate
                | Kind::Host
                | Kind::Function
                | Kind::Method
        )
    }
    pub fn start(&self) -> Option<usize> {
        self.origin().and_then(|o| o.start)
    }
    pub fn related(&self, node: usize) -> Self {
        Self {
            data: self.data.clone(),
            node,
        }
    }
    pub fn value_view(&self, index: usize) -> ValueView {
        ValueView {
            data: self.data.clone(),
            index,
        }
    }
    pub fn relation_row(&self) -> Option<Self> {
        self.data.nodes[self.node]
            .facts
            .relation_row
            .map(|n| self.related(n))
    }
    pub fn keys(&self) -> &[Syntax] {
        &self.data.nodes[self.node].facts.keys
    }
    pub fn body(&self) -> Option<&Expression> {
        self.data.nodes[self.node].facts.body.as_ref()
    }
    pub fn parameters(&self) -> impl Iterator<Item = Self> {
        self.data.nodes[self.node]
            .facts
            .parameters
            .iter()
            .map(|&i| self.related(i))
    }
    pub fn rules(&self) -> &[Expression] {
        &self.data.nodes[self.node].facts.rules
    }
    pub fn requires(&self) -> &[Expression] {
        &self.data.nodes[self.node].facts.requires
    }
    pub fn requirements(&self) -> &[(&'static str, Origin, Expression)] {
        &self.data.nodes[self.node].facts.requirements
    }
    pub fn result_value(&self) -> Option<ValueView> {
        self.data.nodes[self.node]
            .facts
            .value
            .map(|i| self.value_view(i))
    }
    pub fn base_type(&self) -> Option<Self> {
        self.data.nodes[self.node].facts.base.map(|node| Self {
            node,
            data: self.data.clone(),
        })
    }
    fn attachment<'a>(&self, a: &'a Attachment) -> (Self, &'a [String], &'a Origin) {
        (
            Self {
                node: a.module,
                data: self.data.clone(),
            },
            &a.path,
            &a.origin,
        )
    }
    pub fn target_name(&self) -> Option<(Self, &[String], &Origin)> {
        self.data.nodes[self.node]
            .facts
            .target_name
            .as_ref()
            .map(|a| self.attachment(a))
    }
    pub fn target_scopes(&self) -> impl Iterator<Item = (Self, &[String], &Origin)> {
        self.data.nodes[self.node]
            .facts
            .scopes
            .iter()
            .map(|a| self.attachment(a))
    }
    pub fn in_application(&self) -> bool {
        self.data.roots.iter().any(|root| root.role == "world")
    }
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

    /// Ordered member declarations of a nominal enum.
    pub fn variants(&self) -> Option<impl ExactSizeIterator<Item = Declaration> + '_> {
        let owner = &self.data.nodes[self.node];
        (owner.kind == Kind::Enum).then(|| owner.facts.variants.iter().map(|&node| Declaration {
            data: self.data.clone(),
            node,
        }))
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

    pub fn declarations(&self) -> Option<impl Iterator<Item = Declaration> + '_> {
        let View::World { declarations } = &self.data.nodes[self.node].view else {
            return None;
        };
        Some(
            declarations
                .iter()
                .copied()
                .filter(|&node| {
                    !matches!(self.data.nodes[node].kind, Kind::Instance | Kind::Shared)
                })
                .map(|node| Declaration {
                    data: self.data.clone(),
                    node,
                }),
        )
    }

    pub fn find(&self, parts: &[String]) -> Option<Declaration> {
        let View::World { declarations } = &self.data.nodes[self.node].view else {
            return None;
        };
        if parts.is_empty() || parts.iter().any(String::is_empty) {
            return None;
        }
        let prefix = &self.path()[..self.path().len() - 1];
        declarations
            .iter()
            .copied()
            .find(|&node| {
                let path = &self.data.nodes[node].path;
                path.len() == prefix.len() + parts.len()
                    && path.starts_with(prefix)
                    && path[prefix.len()..] == *parts
            })
            .or_else(|| {
                declarations.iter().copied().find_map(|node| {
                    let path = &self.data.nodes[node].path;
                    if !path.starts_with(prefix) || path.len() < prefix.len() {
                        return None;
                    }
                    let relative = &path[prefix.len()..];
                    if parts.len() <= relative.len() || !parts.starts_with(relative) {
                        return None;
                    }
                    field_path(&self.data.nodes, node, &parts[relative.len()..])
                })
            })
            .map(|node| {
                let node = if matches!(self.data.nodes[node].kind, Kind::Instance | Kind::Shared) {
                    if let View::Alias { target } = self.data.nodes[node].view {
                        target
                    } else {
                        node
                    }
                } else {
                    node
                };
                Declaration {
                    data: self.data.clone(),
                    node,
                }
            })
    }

    pub fn row_type(&self) -> Option<Declaration> {
        let View::Resource {
            row_type: Some(node),
            ..
        } = self.data.nodes[self.node].view
        else {
            return None;
        };
        Some(Declaration {
            data: self.data.clone(),
            node,
        })
    }

    /// Incoming fields with an authored inverse, ordered by logical path.
    pub fn inverse_fields(&self) -> impl Iterator<Item = Declaration> + '_ {
        self.data.nodes[self.node]
            .facts
            .inverse_fields
            .iter()
            .map(|&node| Declaration {
                data: self.data.clone(),
                node,
            })
    }

    pub fn resource_fields(&self) -> Option<impl ExactSizeIterator<Item = Declaration> + '_> {
        let View::Resource { row_type, .. } = self.data.nodes[self.node].view else {
            return None;
        };
        let fields: &[usize] = if let Some(row) = row_type {
            let View::Type { fields } = &self.data.nodes[row].view else {
                return None;
            };
            fields
        } else {
            &[]
        };
        Some(fields.iter().map(|&node| Declaration {
            data: self.data.clone(),
            node,
        }))
    }

    pub fn constraints(&self) -> Option<&[Syntax]> {
        let View::Resource { constraints, .. } = &self.data.nodes[self.node].view else {
            return None;
        };
        Some(constraints)
    }

    /// True only for an explicit keyless resource prefix.
    pub fn is_keyless(&self) -> bool {
        self.data.nodes[self.node].view.is_keyless()
    }

    pub fn identity_paths(&self) -> Option<&[Vec<String>]> {
        let View::Resource { identity_paths, .. } = &self.data.nodes[self.node].view else {
            return None;
        };
        identity_paths.as_deref()
    }

    pub fn relationship_target(&self) -> Option<Declaration> {
        let edge = self.data.nodes[self.node].facts.relationship.as_ref()?;
        Some(Declaration {
            data: self.data.clone(),
            node: edge.target,
        })
    }

    pub fn inverse(&self) -> Option<&str> {
        self.data.nodes[self.node]
            .facts
            .relationship
            .as_ref()?
            .inverse
            .as_deref()
    }

    pub fn deletion(&self) -> Option<&str> {
        self.data.nodes[self.node]
            .facts
            .relationship
            .as_ref()?
            .deletion
            .as_deref()
    }

    pub fn relationship_optional(&self) -> bool {
        self.data.nodes[self.node]
            .facts
            .relationship
            .as_ref()
            .is_some_and(|edge| edge.optional)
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
