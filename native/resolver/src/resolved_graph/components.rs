//! Frozen v2 component relationships and metadata-only lookup/validation.
//! No source lookup, type checking, selection or evaluation occurs here.
use super::json_profile::bad;
use super::*;
use std::collections::{BTreeMap, BTreeSet};
use std::sync::OnceLock;

#[derive(Debug, Default)]
pub(super) struct Metadata {
    pub owners: Vec<Option<usize>>,
    pub reference_links: Vec<ReferenceLinks>,
    pub declaration_views: Vec<Option<usize>>,
    pub views: Vec<ComponentView>,
    pub edges: Vec<ComponentEdge>,
    pub lookups: Vec<Lookup>,
    pub worlds: BTreeMap<usize, WorldMetadata>,
    pub(super) lookup_cache: OnceLock<BTreeMap<(usize, usize, &'static str, String), usize>>,
}
#[derive(Debug, Default, Clone, Copy)]
pub(super) struct ReferenceLinks {
    pub semantic_reference: Option<usize>,
    pub referent: Option<usize>,
    pub role_owner: Option<usize>,
}
#[derive(Debug)]
pub(super) struct ProjectionMember {
    pub name: String,
    pub public_sources: Vec<usize>,
}
#[derive(Debug)]
pub(super) struct ComponentView {
    pub member_lookup_status: &'static str,
    pub projection_of: Option<usize>,
    pub projection_members: Vec<ProjectionMember>,
    pub role: &'static str,
    pub component: Option<usize>,
    pub facade: usize,
    pub definition: usize,
    pub bindings: Vec<(usize, Target)>,
    pub members: Vec<usize>,
    pub edges: Vec<usize>,
    pub lexical_scopes: Vec<LexicalScope>,
}
#[derive(Debug)]
pub(super) struct LexicalScope {
    pub members: Vec<usize>,
    pub bindings: Vec<(usize, Target)>,
}
#[derive(Debug)]
pub(super) struct ComponentEdge {
    pub source_view: usize,
    pub target_view: usize,
    pub role: &'static str,
    pub alias: Option<String>,
    pub visibility: &'static str,
    pub origin: Option<Origin>,
    pub binding_formal: Option<usize>,
}
#[derive(Debug)]
pub(super) struct Lookup {
    pub root_world: usize,
    pub context_view: usize,
    pub mode: &'static str,
    pub name: String,
    pub outcome: &'static str,
    pub selected_source: Option<usize>,
    pub target: Option<usize>,
    pub continuation_view: Option<usize>,
    pub candidates: Vec<usize>,
    pub unavailable_reason: Option<&'static str>,
}
#[derive(Debug)]
pub(super) struct WorldMetadata {
    pub primary_view: usize,
    pub lookups: Vec<usize>,
}
#[derive(Debug)]
pub(super) struct LookupFailure {
    pub code: &'static str,
    pub message: String,
    pub unsupported: bool,
}
impl LookupFailure {
    fn new(code: &'static str, name: &str, unsupported: bool) -> Self {
        Self {
            code,
            message: format!("{code}: lookup cannot select {name:?}"),
            unsupported,
        }
    }
}

type Domain = BTreeMap<String, BTreeSet<usize>>;

mod domain;
mod inventory;
mod locals;
mod lookup;
mod lookup_validation;
mod projections;
mod relationships;
mod validation;

#[cfg(test)]
mod tests {
    include!("components/tests/support.rs");
    mod bases;
    mod defaults;
    mod inventory;
    mod lookup;
    mod namespaces;
    mod ownership;
    mod specialized;
}
