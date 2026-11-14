//! CST/declaration adapter for production template resolution. It uses the core's
//! lexical bindings and shared reference view. Scalar/default formation is distinct
//! from consumption of an expansion's already-formed elements (H1).

use super::*;
use crate::cst::{after_token, descendant_tokens, nodes, position};
use crate::declarations::Core;
use crate::declarations::kinds::{Kind, ParameterKind};
use crate::declarations::model::{Diagnostic, Entity, FormalRole, Id, ScopeId, SymbolId};
use crate::declarations::references::{Step, spine};
use crate::intern::{Interner, Map, map};
use garns_syntax::Value;

pub(super) type Answer<T> = std::result::Result<T, Diagnostic>;

/// M0 route audit: uncached legacy (recursive or use-evaluator) transitions by
/// entry point, split into root transitions and nested escapes made while a
/// retained job is running. Strict tests assert the exact remaining sets.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct RouteAudit {
    pub root: std::collections::BTreeMap<&'static str, u64>,
    pub in_task: std::collections::BTreeMap<&'static str, u64>,
    /// M3: bounded synchronous checks and lookups (not escapes).
    pub scheduler: std::collections::BTreeMap<&'static str, u64>,
    pub helpers: std::collections::BTreeMap<&'static str, u64>,
}

/// A session borrows immutable parser trees through the collected core. Run it on
/// `stack::run` with room for `max_depth` and the parser's CST depth (R4).
pub struct Session<'a> {
    pub core: Core<'a>,
    pub store: Store,
    pub uses: uses::Uses,
    pub(super) condition_sources:
        Option<std::rc::Rc<std::cell::RefCell<Vec<super::retained_selection::ConditionSource>>>>,
    pub(super) member_selections:
        Map<(TermId, u32, u32, EnvironmentId, bool), super::member_selections::MemberSelection>,
    pub(super) structural_declarations: Map<u32, SymbolId>,
    pub(super) constructed_constraints: Map<TermId, (SymbolId, EnvironmentId)>,
    pub(super) synthetic_row_carriers: Map<(SymbolId, EnvironmentId), TermId>,
    pub(super) synthetic_field_types: Map<(SymbolId, EnvironmentId), TermId>,
    pub(super) creation_attachments:
        Map<InstanceId, super::source_attachments::CreationAttachment<'a>>,
    pub(super) report_events: super::report_events::ReportEvents,
    pub(super) substitution: uses::Substitution,
    pub(super) signatures: Map<(SymbolId, EnvironmentId), SignatureId>,
    pub(super) application_environments: Map<TermId, EnvironmentId>,
    /// Actual binder state for symbolic applications; bool certifies known layout.
    pub(super) pending_applications: Map<TermId, (TermId, SymbolId, EnvironmentId, bool)>,
    pub(super) syntax_nodes: Vec<(&'a Value, ScopeId)>,
    pub(super) syntax_index: Map<usize, u32>,
    lexical_environments: Map<(EnvironmentId, SymbolId), EnvironmentId>,
    pub(super) registries: Map<SymbolId, Registry>,
    pub(super) selected: Map<TermId, (SymbolId, EnvironmentId)>,
    pub(super) creation_uses: Map<InstanceId, uses::UseId>,
    pub(super) component_definitions: Map<InstanceId, TermId>,
    pub(super) namespace_dependencies: Map<(TermId, bool), Vec<super::NamespaceDependency>>,
    pub(super) composition_owners: Map<(SymbolId, EnvironmentId), TermId>,
    pub(super) composition_edges:
        Map<(TermId, bool), Vec<super::retained_selection::source_composition::CompositionEdge>>,
    pub(super) retained_expression_plans: super::retained_expression_plan::ExpressionPlans<'a>,
    pub(super) retained_interface_proofs: Map<TermId, super::guard_proofs::RecipeId>,
    pub(super) retained_failure_proofs: Map<TermId, super::guard_proofs::RecipeId>,
    pub(super) registered: bool,
    pub(super) registration_failure: Option<Diagnostic>,
    pub(super) registration_diagnostics: Vec<Diagnostic>,
    pub(super) compatibility: Map<(TermId, TermId), bool>,
    pub(super) retained_concepts: Map<TermId, std::rc::Rc<super::retained_values::RetainedConcept>>,
    pub(super) retained_concept_inputs: Map<(SymbolId, EnvironmentId), TermId>,
    pub(super) guard_syntax: Map<(SymbolId, bool), Option<&'a Value>>,
    pub(super) guard_proofs: super::guard_proofs::GuardProofs,
    pub(super) selection_decisions:
        Map<TermId, std::rc::Rc<super::capture_uses::SelectionDecision>>,
    pub(super) candidate_environments: Map<(TermId, SymbolId), Option<EnvironmentId>>,
    pub(super) retained_selections:
        Map<TermId, std::rc::Rc<super::retained_selection::RetainedSelection>>,
    /// Observation only: uncached root selections per primary, (retained, existing route).
    pub(super) route_selections: Map<SymbolId, (u64, u64)>,
    /// M0 route audit: uncached legacy transitions by entry point.
    pub route_audit: RouteAudit,
    /// Retained jobs currently running; legacy transitions inside one are
    /// nested escapes from the shared graph.
    pub(super) retained_active: usize,
    /// The family whose header preflight is certifying; its own formals are
    /// bound by selection, while other unbound formals are pending inputs.
    pub(super) retained_preflight_family: std::cell::Cell<Option<SymbolId>>,
    /// M1: member-of-application calls are admitted while planning member bodies.
    pub(super) retained_member_calls: std::cell::Cell<bool>,
    /// Interned member names; the final key bit separates value and support mode.
    pub(super) retained_member_names: crate::intern::Interner<String>,
    pub(super) retained_members:
        Map<(TermId, u32, bool), std::rc::Rc<super::retained_values::RetainedValue>>,
    /// M1b: member names read on module formals by each certified family and
    /// member node, with the node's certified edges, for root certification.
    pub(super) retained_formal_reads_scratch: Vec<u32>,
    pub(super) retained_bound_reads_scratch: Vec<(TermId, u32)>,
    /// M1b: the deferred root selection of `X[args].Name`, keyed by the
    /// bracket syntax node it belongs to.
    pub(super) deferred_member_bracket: Option<(usize, String)>,
    /// M1b: certifying an application for a member read (not a root selection).
    pub(super) retained_member_application: std::cell::Cell<bool>,
    /// Test control: recompute every deferred composition eagerly and fail on
    /// any difference in materialized causes or permission dependence.
    pub verify_deferred_composition: bool,
    /// Per canonical pack array: prefix counts of elements that are not atomic,
    /// not retained pack elements, and not retained application arguments.
    pub(super) retained_pack_certificates: std::cell::RefCell<Map<u32, std::rc::Rc<[[u32; 3]]>>>,
    pub(super) source_active: bool,
    pub(super) source_anchor: Option<TermId>,
    pub(super) composition_header_sites: Map<u32, ()>,
    pub(super) source_sites: Map<(usize, ScopeId), u32>,
    pub(super) source_results: Map<super::retained_selection::SourceKey, Answer<TermId>>,
    pub(super) alias_creation_paths: Map<SymbolId, bool>,
    pub(super) source_aliases: Map<
        (SymbolId, EnvironmentId, bool),
        std::rc::Rc<super::retained_selection::source_alias::Record>,
    >,
    pub(super) zip_failures: super::zip_failures::ZipFailures,
    pub(super) source_alias_projections:
        Vec<Option<super::retained_selection::source_alias::Projection>>,
    pub(super) source_depths: Map<super::retained_selection::SourceKey, usize>,
    pub(super) evaluator: garns_values::Evaluator<'a>,
    pub(super) validity: garns_values::validity::Validity<'a>,
    pub(super) constants: Interner<garns_values::Constant>,
}

pub(crate) fn category(kind: Kind) -> Option<Category> {
    Some(match kind {
        Kind::BuiltinType
        | Kind::Primitive
        | Kind::Type
        | Kind::Enum
        | Kind::ValueType
        | Kind::Format
        | Kind::Trait
        | Kind::Context
        | Kind::Signature => Category::Type,
        Kind::Record | Kind::ProjectionRow => Category::Record,
        Kind::Intent => Category::Intent,
        Kind::Module
        | Kind::World
        | Kind::Build
        | Kind::Deployment
        | Kind::Recipe
        | Kind::Profile => Category::Module,
        Kind::Instance => Category::Component,
        Kind::Target | Kind::ResourceKind => Category::Target,
        Kind::Policy | Kind::Predicate => Category::Policy,
        Kind::Value | Kind::EnumVariant | Kind::Null => Category::Value,
        Kind::Field => Category::Role,
        Kind::Projection => Category::Projection,
        Kind::Order => Category::Order,
        Kind::Fields => Category::Fields,
        Kind::Concept => Category::Concept,
        _ => {
            return None;
        }
    })
}

pub(super) fn domain(role: FormalRole) -> Domain {
    match role {
        FormalRole::Pack => Domain::ANY,
        FormalRole::Module => Domain::only(Category::Module),
        FormalRole::Family { .. } => Domain::only(Category::Family),
        FormalRole::Tagged(kind) => {
            let category = match kind {
                ParameterKind::Type => {
                    return Domain::only(Category::Type)
                        .union(Domain::only(Category::Intent))
                        .union(Domain::only(Category::Record));
                }
                ParameterKind::Intent => Category::Intent,
                ParameterKind::Target => Category::Target,
                ParameterKind::Policy => Category::Policy,
                ParameterKind::Component => Category::Component,
                ParameterKind::Value => Category::Value,
                ParameterKind::Record => Category::Record,
                ParameterKind::Role => Category::Role,
                ParameterKind::Projection => Category::Projection,
                ParameterKind::Order => Category::Order,
                ParameterKind::Fields => Category::Fields,
                ParameterKind::Assignments => Category::Assignments,
            };
            Domain::only(category)
        }
    }
}

impl<'a> Session<'a> {
    /// Read-only publication snapshot. Never selects a body or resumes evaluation.
    pub(crate) fn published_application(&self, term: TermId) -> Option<(SymbolId, EnvironmentId)> {
        self.selected.get(&term).copied()
    }

    pub(crate) fn published_component(&self, instance: InstanceId) -> Option<TermId> {
        self.component_definitions.get(&instance).copied()
    }

    pub(crate) fn published_application_environment(&self, term: TermId) -> Option<EnvironmentId> {
        self.application_environments.get(&term).copied()
    }

    pub fn new(core: Core<'a>, max_depth: usize) -> Result<Self> {
        let evaluator = garns_values::Evaluator::new(core.parser());
        let validity = garns_values::validity::Validity::new(core.parser());
        Ok(Self {
            core,
            store: Store::new(max_depth)?,
            uses: uses::Uses::default(),
            condition_sources: None,
            member_selections: map(),
            structural_declarations: map(),
            constructed_constraints: map(),
            synthetic_row_carriers: map(),
            synthetic_field_types: map(),
            creation_attachments: map(),
            report_events: Default::default(),
            substitution: uses::Substitution::default(),
            signatures: map(),
            application_environments: map(),
            pending_applications: map(),
            syntax_nodes: Vec::new(),
            syntax_index: map(),
            lexical_environments: map(),
            registries: map(),
            selected: map(),
            creation_uses: map(),
            component_definitions: map(),
            composition_edges: map(),
            composition_owners: map(),
            namespace_dependencies: map(),
            retained_expression_plans: Default::default(),
            retained_interface_proofs: map(),
            retained_failure_proofs: map(),
            registered: false,
            registration_failure: None,
            registration_diagnostics: Vec::new(),
            compatibility: map(),
            retained_concepts: map(),
            retained_concept_inputs: map(),
            guard_syntax: map(),
            guard_proofs: super::guard_proofs::GuardProofs::default(),
            selection_decisions: map(),
            candidate_environments: map(),
            retained_selections: map(),
            route_selections: map(),
            route_audit: RouteAudit::default(),
            retained_active: 0,
            retained_preflight_family: std::cell::Cell::new(None),
            retained_member_calls: std::cell::Cell::new(false),
            retained_member_names: crate::intern::Interner::default(),
            retained_members: map(),
            retained_formal_reads_scratch: Vec::new(),
            retained_bound_reads_scratch: Vec::new(),
            deferred_member_bracket: None,
            retained_member_application: std::cell::Cell::new(false),
            verify_deferred_composition: false,
            retained_pack_certificates: std::cell::RefCell::new(map()),
            source_active: false,
            source_anchor: None,
            composition_header_sites: map(),
            source_sites: map(),
            source_results: map(),
            source_aliases: map(),
            alias_creation_paths: map(),
            zip_failures: Default::default(),
            source_alias_projections: Vec::new(),
            source_depths: map(),
            evaluator,
            validity,
            constants: Interner::default(),
        })
    }

    pub(super) fn diagnostic(&self, failure: Failure, at: &Value, scope: ScopeId) -> Diagnostic {
        let (line, column) = position(at);
        Diagnostic {
            code: failure.code,
            message: failure.message,
            file: self.core.scope_file(scope).to_owned(),
            line,
            column,
            related: Vec::new(),
            source_node: Some(at as *const Value as usize),
            cycle_origin: None,
        }
    }

    pub(super) fn fail<T>(
        &self,
        code: &'static str,
        message: impl Into<String>,
        at: &Value,
        scope: ScopeId,
    ) -> Answer<T> {
        Err(self.diagnostic(Failure::new(code, message), at, scope))
    }

    pub(super) fn budget(&mut self, depth: usize, at: &Value, scope: ScopeId) -> Answer<()> {
        self.store
            .frame(depth)
            .map_err(|failure| self.diagnostic(failure, at, scope))
    }

    /// A bounded synchronous check or lookup: visible, but not a recursive
    /// semantic escape.
    pub(super) fn bounded_helper(&mut self, entry: &'static str) {
        *self.route_audit.helpers.entry(entry).or_default() += 1;
    }

    /// Observation only: uncached root selections of a primary so far,
    /// as (retained route, existing route).
    pub fn route_selections(&self, primary: SymbolId) -> (u64, u64) {
        self.route_selections
            .get(&primary)
            .copied()
            .unwrap_or_default()
    }

    /// Actual registered candidate declarations, without matching or selecting
    /// them. An abstract declaration body does not imply primary-pattern bindings.
    pub(crate) fn registered_specializations(
        &self,
    ) -> Option<impl Iterator<Item = (SymbolId, SymbolId)> + '_> {
        if !self.registered || self.registration_failure.is_some() {
            return None;
        }
        Some(self.registries.iter().flat_map(|(&primary, registry)| {
            registry
                .candidates()
                .iter()
                .map(move |candidate| (primary, SymbolId::from_index(candidate.id as usize)))
        }))
    }

    /// Published selections only; this view neither resolves terms nor invents
    /// source occurrences. Applications can be shared by multiple source sites.
    pub(crate) fn published_applications(
        &self,
    ) -> impl Iterator<Item = (TermId, SymbolId, EnvironmentId)> + '_ {
        self.selected
            .iter()
            .map(|(&application, &(selected, environment))| (application, selected, environment))
    }

    /// Actual source edge targets completed so far. These are shared semantic
    /// observations; callers validate composition before claiming body closure.
    pub(crate) fn composition_edges(
        &self,
    ) -> impl Iterator<Item = &super::retained_selection::source_composition::CompositionEdge> {
        self.composition_edges.values().flatten()
    }

    /// The ordinary producer's direct edges in authored order. Read only after
    /// successful composition validation; speculative observations are separate.
    pub(crate) fn completed_composition_edges(
        &self,
        owner: TermId,
    ) -> Option<&[super::retained_selection::source_composition::CompositionEdge]> {
        self.composition_edges
            .get(&(owner, true))
            .map(Vec::as_slice)
    }

    /// A component view's selected body/bindings and its underlying creation.
    /// An inherited view can select a base body while retaining its derived
    /// owner's instance. This observer performs no resolution or allocation.
    pub(crate) fn component_view_context(
        &self,
        component: TermId,
    ) -> Option<(SymbolId, EnvironmentId, InstanceId)> {
        let Term::Component {
            instance,
            definition,
        } = *self.store.term(self.store.unalias(component))
        else {
            return None;
        };
        let &(symbol, environment) = self.selected.get(&self.store.unalias(definition))?;
        Some((symbol, environment, instance))
    }

    /// True only for an actual finished, reusable, nonpending native
    /// application record. Published identity alone is not requirement closure.
    pub(crate) fn application_requirements_complete(&self, term: TermId) -> bool {
        let term = self.store.unalias(term);
        self.selected.contains_key(&term)
            && self.retained_selections.get(&term).is_some_and(|record| {
                record.reusable
                    && record.execution_complete
                    && record.failure_snapshot().is_none()
                    && !self.retained_selection_pending(term)
            })
    }

    pub(crate) fn component_requirements_complete(&self, component: TermId) -> bool {
        let Term::Component { definition, .. } = *self.store.term(self.store.unalias(component))
        else {
            return false;
        };
        self.application_requirements_complete(definition)
    }

    pub(super) fn pending_body_context(&self, term: TermId) -> Option<(SymbolId, EnvironmentId)> {
        self.pending_applications
            .get(&self.store.unalias(term))
            .and_then(|&(_, symbol, environment, known)| known.then_some((symbol, environment)))
    }

    /// Use the native selected/lexical body context without introducing formal
    /// bindings or evaluating a second resolver.
    pub(crate) fn declaration_body_context(
        &mut self,
        term: TermId,
        at: &'a Value,
        scope: ScopeId,
    ) -> Answer<Option<(SymbolId, EnvironmentId)>> {
        let site = self.source_site(at, scope);
        super::retained_selection::source_task::member_context(self, term, site)
            .map(|context| context.map(|(symbol, environment, _)| (symbol, environment)))
    }

    pub(super) fn identity_member_target(&self, term: TermId) -> Option<TermId> {
        let term = self.store.unalias(term);
        let term = self
            .pending_applications
            .get(&term)
            .map_or(term, |&(application, _, _, _)| application);
        let Term::Application {
            family, arguments, ..
        } = *self.store.term(term)
        else {
            return None;
        };
        let Term::Family { symbol, .. } = *self.store.term(self.store.unalias(family)) else {
            return None;
        };
        let view = self.core.symbol(symbol);
        (view.kind() == Kind::BuiltinType
            && view.name == "identity"
            && self.store.len(arguments) == 1)
            .then(|| self.store.element(arguments, 0))
            .flatten()
    }

    /// The authoritative retained outcomes and candidate states, borrowed without
    /// replaying selection. This includes pending and failed completed attempts.
    pub(crate) fn application_decisions(
        &self,
    ) -> impl Iterator<Item = (TermId, &super::capture_uses::SelectionDecision)> + '_ {
        self.selection_decisions
            .iter()
            .map(|(&application, decision)| (application, decision.as_ref()))
    }

    pub fn resolve(
        &mut self,
        at: &'a Value,
        scope: ScopeId,
        environment: EnvironmentId,
    ) -> Answer<TermId> {
        self.resolve_scheduled(at, scope, environment)
    }

    pub(super) fn declared_type(
        &mut self,
        reference: TermId,
        target: TermId,
        symbol: SymbolId,
    ) -> TermId {
        let transparent = self
            .core
            .symbol(symbol)
            .origin
            .node()
            .is_none_or(|node| !descendant_tokens(node).any(|token| token.text == "requires"));
        self.store.intern(Term::Declared {
            reference,
            target,
            transparent,
        })
    }

    pub(crate) fn declaration_environment(
        &mut self,
        symbol: SymbolId,
        environment: EnvironmentId,
    ) -> EnvironmentId {
        let role = self.core.scope(self.core.symbol(symbol).scope).role;
        let crate::declarations::model::ScopeRole::Owned(owner) = role else {
            return self.store.empty_environment();
        };
        let mut current = environment;
        let mut traversed = Vec::new();
        let result = loop {
            if let Some(&found) = self.lexical_environments.get(&(current, owner)) {
                break found;
            }
            traversed.push(current);
            if self.store.environment_owner(current) == Some(owner) {
                break current;
            }
            let Some(parent) = self.store.parent_environment(current) else {
                break self.store.empty_environment();
            };
            current = parent;
        };
        for environment in traversed {
            self.lexical_environments
                .insert((environment, owner), result);
        }
        result
    }

    pub(super) fn alias_target(
        &self,
        symbol: SymbolId,
        at: &'a Value,
        scope: ScopeId,
    ) -> Answer<(&'a Value, ScopeId)> {
        let view = self.core.symbol(symbol);
        let node = view.origin.node().ok_or_else(|| {
            self.diagnostic(Failure::new("E_INTERNAL", "alias has no syntax"), at, scope)
        })?;
        let rhs = after_token(node, "=").or_else(|| self.core.grammar().first(node, "path"));
        let Some(rhs) = rhs else {
            return self.fail("E_INTERNAL", "alias has no target", node, scope);
        };
        Ok((rhs, view.members().unwrap_or(view.scope)))
    }

    pub(super) fn application_context(
        &mut self,
        term: TermId,
        at: &'a Value,
        scope: ScopeId,
    ) -> Answer<Option<(SymbolId, EnvironmentId)>> {
        let term = self.store.unalias(term);
        match *self.store.term(term) {
            Term::Declared { reference, .. } => self.application_context(reference, at, scope),
            Term::ContextualField { referent, .. } => self.application_context(referent, at, scope),
            Term::PendingApplication { .. } => Ok(self.pending_body_context(term)),
            Term::Component {
                instance,
                definition,
            } => {
                let Some((symbol, environment)) =
                    self.application_context(definition, at, scope)?
                else {
                    return Ok(None);
                };
                Ok(Some((
                    symbol,
                    self.store
                        .component_environment(environment, symbol, instance),
                )))
            }
            Term::Nominal { symbol, .. } => {
                let env = self.store.owned_environment(
                    self.store.empty_environment(),
                    symbol,
                    Vec::new(),
                );
                Ok(Some((symbol, env)))
            }
            Term::Bound {
                symbol,
                environment,
                ..
            }
            | Term::Family {
                symbol,
                environment,
                ..
            } => {
                let env = self
                    .store
                    .owned_environment(environment, symbol, Vec::new());
                Ok(Some((symbol, env)))
            }
            Term::Application { family, .. } => {
                // Intrinsic constructors have an actual completed binder receipt,
                // but no authored candidate body to select.
                if let Some(&environment) = self.application_environments.get(&term)
                    && let Term::Family { symbol, .. } =
                        *self.store.term(self.store.unalias(family))
                    && self.core.symbol(symbol).origin.node().is_none()
                {
                    return Ok(Some((symbol, environment)));
                }
                if let Some(&context) = self.constructed_constraints.get(&term) {
                    return Ok(Some(context));
                }
                if self.retained_selection_pending(term) {
                    return Ok(None);
                }
                self.selected.get(&term).copied().map(Some).ok_or_else(|| {
                    self.diagnostic(
                        Failure::new(
                            "E_INTERNAL",
                            "application selection must be requested from the scheduler",
                        ),
                        at,
                        scope,
                    )
                })
            }
            _ => Ok(None),
        }
    }

    pub(super) fn expansion_bindings(
        &mut self,
        roots: Vec<&'a Value>,
        environment: EnvironmentId,
        at: &'a Value,
        scope: ScopeId,
    ) -> Answer<Option<Vec<(SymbolId, PackId)>>> {
        let concrete = self.expansion_sources(roots, environment, at, scope)?;
        if let Some(concrete) = &concrete {
            self.check_expansion_lengths(concrete, at, scope)?;
        }
        Ok(concrete)
    }

    pub(super) fn expansion_sources(
        &mut self,
        roots: Vec<&'a Value>,
        environment: EnvironmentId,
        at: &'a Value,
        scope: ScopeId,
    ) -> Answer<Option<Vec<(SymbolId, PackId)>>> {
        let (concrete, unknown) = self.expansion_sources_partial(roots, environment, at, scope)?;
        self.check_expansion_lengths(&concrete, at, scope)?;
        Ok((!unknown).then_some(concrete))
    }

    pub(super) fn expansion_sources_partial(
        &mut self,
        roots: Vec<&'a Value>,
        environment: EnvironmentId,
        at: &'a Value,
        scope: ScopeId,
    ) -> Answer<(Vec<(SymbolId, PackId)>, bool)> {
        let g = self.core.grammar();
        // Find lexical pack bindings once, excluding the patterns of consumed inner
        // expansions and indices. Ordinary member names are never lexical roots.
        let mut pending = roots;
        let mut packs = map();
        while let Some(node) = pending.pop() {
            if self.source_active {
                self.retained_preflight_node();
            }
            if g.is(node, "pack_expansion") {
                continue;
            }
            if let Ok(Some(view)) = spine(g, node) {
                if view
                    .steps
                    .iter()
                    .any(|step| matches!(step, Step::PackIndex { .. }))
                {
                    continue;
                }
                if let Some(name) = view.name
                    && let Some(symbol) = self.core.lookup(name, scope)
                    && let Entity::Formal(formal) = &self.core.symbol(symbol).entity
                    && formal.role == FormalRole::Pack
                {
                    packs
                        .entry(symbol)
                        .or_insert_with(|| self.store.binding(environment, symbol));
                }
                for step in view.steps {
                    if let Step::Bracket { arguments, .. } = step {
                        pending.extend(arguments.into_iter().rev());
                    }
                }
                if view.name.is_none() {
                    pending.push(view.root);
                }
            } else {
                pending.extend(nodes(node));
            }
        }
        if packs.is_empty() {
            return self.fail(
                "E_EXPANSION_NOT_PACK",
                "expansion pattern names no unexpanded pack",
                at,
                scope,
            );
        }
        let mut concrete = Vec::new();
        let mut unknown = false;
        for (symbol, value) in packs {
            match value.map(|value| self.store.term(value)) {
                Some(Term::Pack(pack)) => concrete.push((symbol, *pack)),
                _ => {
                    unknown = true;
                }
            }
        }
        concrete.sort_unstable_by_key(|&(symbol, _)| symbol);
        Ok((concrete, unknown))
    }

    pub(super) fn check_expansion_lengths(
        &self,
        concrete: &[(SymbolId, PackId)],
        at: &'a Value,
        scope: ScopeId,
    ) -> Answer<()> {
        let Some(&(_, first)) = concrete.first() else {
            return Ok(());
        };
        let length = self.store.len(first);
        if concrete
            .iter()
            .any(|&(_, pack)| self.store.len(pack) != length)
        {
            return self.fail(
                "E_PACK_LENGTH_MISMATCH",
                "packs in an expansion have different lengths",
                at,
                scope,
            );
        }
        Ok(())
    }
}
