//! CST/declaration adapter for production template resolution. It uses the core's
//! lexical bindings and shared reference view. Scalar/default formation is distinct
//! from consumption of an expansion's already-formed elements (H1).

use super::*;
use crate::cst::{after_token, descendant_tokens, nodes, position};
use crate::declarations::Core;
use crate::declarations::kinds::{Kind, ParameterKind, Visibility};
use crate::declarations::model::{Diagnostic, Entity, FormalRole, ScopeId, SymbolId};
use crate::declarations::references::{Step, spine};
use crate::intern::{Interner, Map, map};
use garns_syntax::Value;

pub(super) type Answer<T> = std::result::Result<T, Diagnostic>;

#[derive(Clone, Copy)]
pub(super) enum Memo<T> {
    Busy,
    Done(T),
}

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
    pub(super) substitution: uses::Substitution,
    pub(super) signatures: Map<(SymbolId, EnvironmentId), Memo<SignatureId>>,
    aliases: Map<(SymbolId, EnvironmentId), Memo<TermId>>,
    members: Map<(TermId, String), Memo<TermId>>,
    queries: Map<(usize, ScopeId, EnvironmentId), Memo<TermId>>,
    pub(super) application_environments: Map<TermId, EnvironmentId>,
    pub(super) syntax_nodes: Vec<(&'a Value, ScopeId)>,
    pub(super) syntax_index: Map<usize, u32>,
    lexical_environments: Map<(EnvironmentId, SymbolId), EnvironmentId>,
    pub(super) registries: Map<SymbolId, Registry>,
    pub(super) selected: Map<TermId, (SymbolId, EnvironmentId)>,
    pub(super) retained_expression_plans: super::retained_expression_plan::ExpressionPlans<'a>,
    pub(super) retained_family_eligibility: Map<(SymbolId, EnvironmentId, bool), bool>,
    pub(super) retained_interface_proofs: Map<TermId, super::guard_proofs::RecipeId>,
    pub(super) retained_failure_proofs: Map<TermId, super::guard_proofs::RecipeId>,
    pub(super) registered: bool,
    pub(super) registration_failure: Option<Diagnostic>,
    pub(super) registration_diagnostics: Vec<Diagnostic>,
    pub(super) selecting: Map<TermId, ()>,
    pub(super) admitting: Map<(TermId, TermId), ()>,
    pub(super) compatibility: Map<(TermId, TermId), bool>,
    pub(super) pending_compatibility: Map<(TermId, TermId), bool>,
    pub(super) retained_concepts: Map<TermId, std::rc::Rc<super::retained_values::RetainedConcept>>,
    pub(super) retained_concept_inputs: Map<(SymbolId, EnvironmentId), TermId>,
    pub(super) concepts: Map<(SymbolId, EnvironmentId), Memo<TermId>>,
    pub(super) guard_syntax: Map<(SymbolId, bool), Option<&'a Value>>,
    pub(super) condition_results: Map<(usize, ScopeId, EnvironmentId), Memo<Option<bool>>>,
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
    pub(super) retained_member_eligibility: Map<(SymbolId, EnvironmentId, u32), bool>,
    /// M1b: member names read on module formals by each certified family and
    /// member node, with the node's certified edges, for root certification.
    pub(super) retained_formal_reads_scratch: Vec<u32>,
    pub(super) retained_bound_reads_scratch: Vec<(TermId, u32)>,
    pub(super) retained_family_reads: Map<
        (SymbolId, EnvironmentId),
        (std::rc::Rc<[u32]>, std::rc::Rc<[(SymbolId, EnvironmentId)]>),
    >,
    pub(super) retained_member_reads: Map<
        (SymbolId, EnvironmentId, u32),
        (
            std::rc::Rc<[u32]>,
            std::rc::Rc<[(SymbolId, EnvironmentId, u32)]>,
        ),
    >,
    /// M1b: the deferred root selection of `X[args].Name`, keyed by the
    /// bracket syntax node it belongs to.
    pub(super) deferred_member_bracket: Option<(usize, String)>,
    pub(super) retained_name_sets: crate::intern::Interner<Vec<u32>>,
    /// M1b: certifying an application for a member read (not a root selection).
    pub(super) retained_member_application: std::cell::Cell<bool>,
    pub(super) deferred_selection_sites: Map<TermId, &'a Value>,
    pub(super) signature_in_graph: bool,
    /// M4: per-session ids for argument/default evaluation frames.
    pub(super) retained_argument_owners: u32,
    /// Test control (M4 oracle): when false, every argument and default is
    /// formed by the binder's synchronous route, as before M4.
    pub retained_argument_route: bool,
    /// Test control (M4b oracle): when false, a written constructor argument of
    /// a support guard excludes its family from the retained route, as before
    /// M4b.
    pub retained_constructor_route: bool,
    pub(super) retained_universe_certificates: Map<(u32, u32), std::rc::Rc<[u32]>>,
    /// Test control: recompute every deferred composition eagerly and fail on
    /// any difference in materialized causes or permission dependence.
    pub verify_deferred_composition: bool,
    /// Test control (migration oracle): when false, member reads of module
    /// applications take the legacy route even where M1 would run them.
    pub retained_member_route: bool,
    /// Per canonical pack array: prefix counts of elements that are not atomic,
    /// not retained pack elements, and not retained application arguments.
    pub(super) retained_pack_certificates: std::cell::RefCell<Map<u32, std::rc::Rc<[[u32; 3]]>>>,
    pub(super) alias_uses:
        Map<(SymbolId, EnvironmentId, uses::Token, uses::UseEnvironmentId), Memo<uses::UseId>>,
    pub(super) active_alias_uses: Map<(SymbolId, EnvironmentId), ()>,
    pub(super) use_queries: Map<
        (
            usize,
            ScopeId,
            EnvironmentId,
            uses::Token,
            uses::UseEnvironmentId,
        ),
        Memo<std::result::Result<uses::UseId, super::reference_uses::UseFailure>>,
    >,
    pub(super) source_active: bool,
    pub(super) source_anchor: Option<TermId>,
    pub(super) source_sites: Map<(usize, ScopeId), u32>,
    pub(super) source_results: Map<super::retained_selection::SourceKey, TermId>,
    pub(super) source_depths: Map<super::retained_selection::SourceKey, usize>,
    active_frames: usize,
    pub(super) evaluator: garns_values::Evaluator<'a>,
    pub(super) validity: garns_values::validity::Validity<'a>,
    pub(super) constants: Interner<garns_values::Constant>,
}

pub(super) fn category(kind: Kind) -> Option<Category> {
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
        Kind::Record => Category::Record,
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
        Kind::Value | Kind::EnumVariant => Category::Value,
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
            substitution: uses::Substitution::default(),
            signatures: map(),
            aliases: map(),
            members: map(),
            queries: map(),
            application_environments: map(),
            syntax_nodes: Vec::new(),
            syntax_index: map(),
            lexical_environments: map(),
            registries: map(),
            selected: map(),
            retained_family_eligibility: map(),
            retained_expression_plans: Default::default(),
            retained_interface_proofs: map(),
            retained_failure_proofs: map(),
            registered: false,
            registration_failure: None,
            registration_diagnostics: Vec::new(),
            selecting: map(),
            admitting: map(),
            compatibility: map(),
            pending_compatibility: map(),
            concepts: map(),
            retained_concepts: map(),
            retained_concept_inputs: map(),
            guard_syntax: map(),
            condition_results: map(),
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
            retained_member_eligibility: map(),
            retained_formal_reads_scratch: Vec::new(),
            retained_bound_reads_scratch: Vec::new(),
            retained_family_reads: map(),
            retained_member_reads: map(),
            deferred_member_bracket: None,
            retained_name_sets: crate::intern::Interner::default(),
            retained_member_application: std::cell::Cell::new(false),
            deferred_selection_sites: map(),
            signature_in_graph: false,
            retained_argument_owners: 0,
            retained_argument_route: true,
            retained_constructor_route: true,
            retained_universe_certificates: map(),
            verify_deferred_composition: false,
            retained_member_route: true,
            retained_pack_certificates: std::cell::RefCell::new(map()),
            alias_uses: map(),
            active_alias_uses: map(),
            use_queries: map(),
            source_active: false,
            source_anchor: None,
            source_sites: map(),
            source_results: map(),
            source_depths: map(),
            active_frames: 0,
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

    pub(super) fn enter(&mut self, at: &Value, scope: ScopeId) -> Answer<()> {
        self.budget(self.active_frames, at, scope)?;
        self.active_frames += 1;
        Ok(())
    }

    pub(super) fn leave(&mut self) {
        self.active_frames -= 1;
    }

    pub(super) fn retained_depth(&self) -> usize {
        self.active_frames
    }

    /// M3: a signature requested as a graph node. The shared algorithm and the
    /// session memo; not a legacy transition (nested resolution it performs is
    /// counted at its own entry points).
    pub(super) fn signature_node(
        &mut self,
        symbol: SymbolId,
        environment: EnvironmentId,
        at: &'a Value,
        scope: ScopeId,
        depth: usize,
    ) -> Answer<SignatureId> {
        let previous = std::mem::replace(&mut self.signature_in_graph, true);
        // The requesting job's depth: nested resolution inside the signature
        // continues the effective limit rather than restarting it.
        let result = self.signature_for(symbol, environment, at, scope, depth);
        self.signature_in_graph = previous;
        result
    }

    /// A formal's constraint. A bare builtin type name is a bounded lookup (the
    /// same `symbol_term` that `resolve_at` reaches through `head`); every
    /// other constraint is resolved by `resolve_at` and stays visible.
    pub(super) fn resolve_constraint(
        &mut self,
        node: &'a Value,
        scope: ScopeId,
        environment: EnvironmentId,
        depth: usize,
    ) -> Answer<TermId> {
        if let Ok(Some(reference)) = spine(self.core.grammar(), node)
            && reference.steps.is_empty()
            && let Some(symbol) = reference
                .name
                .and_then(|name| self.core.lookup(name, scope))
            && matches!(
                self.core.symbol(symbol).entity,
                Entity::Builtin(Kind::BuiltinType)
            )
        {
            self.bounded_helper("builtin-constraint");
            return self.symbol_term(symbol, environment, node, scope, depth);
        }
        self.resolve_at(node, scope, environment, depth)
    }

    /// A bounded synchronous check or lookup: visible, but not a recursive
    /// semantic escape.
    pub(super) fn bounded_helper(&mut self, entry: &'static str) {
        *self.route_audit.helpers.entry(entry).or_default() += 1;
    }

    /// M0: count one uncached legacy transition at a named entry point.
    pub(super) fn legacy_route(
        &mut self,
        entry: &'static str,
        at: &Value,
        scope: ScopeId,
    ) -> Answer<()> {
        if self.source_active {
            return self.fail(
                "E_SCHEDULER_UNSUPPORTED",
                format!("recursive {entry} dependency is not migrated"),
                at,
                scope,
            );
        }
        let table = if self.retained_active > 0 {
            &mut self.route_audit.in_task
        } else {
            &mut self.route_audit.root
        };
        *table.entry(entry).or_default() += 1;
        Ok(())
    }

    /// Observation only: uncached root selections of a primary so far,
    /// as (retained route, existing route).
    pub fn route_selections(&self, primary: SymbolId) -> (u64, u64) {
        self.route_selections
            .get(&primary)
            .copied()
            .unwrap_or_default()
    }

    pub fn resolve(
        &mut self,
        at: &'a Value,
        scope: ScopeId,
        environment: EnvironmentId,
    ) -> Answer<TermId> {
        self.register_specializations()?;
        self.resolve_at(at, scope, environment, 0)
    }

    pub(super) fn resolve_at(
        &mut self,
        at: &'a Value,
        scope: ScopeId,
        environment: EnvironmentId,
        depth: usize,
    ) -> Answer<TermId> {
        if self.source_active {
            return self.fail(
                "E_SCHEDULER_UNSUPPORTED",
                "recursive source dependency is not migrated",
                at,
                scope,
            );
        }
        self.budget(depth, at, scope)?;
        let key = (at as *const Value as usize, scope, environment);
        match self.queries.get(&key) {
            Some(Memo::Done(result)) => {
                return Ok(*result);
            }
            Some(Memo::Busy) => {
                return self.fail("E_ALIAS_CYCLE", "cyclic reference resolution", at, scope);
            }
            None => {}
        }
        self.queries.insert(key, Memo::Busy);
        let result = self.resolve_uncached(at, scope, environment, depth);
        match &result {
            Ok(term) => {
                self.queries.insert(key, Memo::Done(*term));
            }
            Err(_) => {
                self.queries.remove(&key);
            }
        }
        result
    }

    fn resolve_uncached(
        &mut self,
        at: &'a Value,
        scope: ScopeId,
        environment: EnvironmentId,
        depth: usize,
    ) -> Answer<TermId> {
        self.legacy_route("reference", at, scope)?;
        let g = self.core.grammar();
        let view = spine(g, at).map_err(|failure| {
            self.diagnostic(
                Failure::new("E_INTERNAL", failure.message),
                failure.at,
                scope,
            )
        })?;
        let Some(view) = view else {
            return self.constant(at, scope, environment, None, depth);
        };
        self.resolve_view(view, at, scope, environment, depth)
    }

    pub(super) fn symbol_term(
        &mut self,
        symbol: SymbolId,
        environment: EnvironmentId,
        at: &'a Value,
        scope: ScopeId,
        depth: usize,
    ) -> Answer<TermId> {
        if let Some(value) = self.store.binding(environment, symbol) {
            if matches!(
                self.core.symbol(symbol).entity,
                Entity::Formal(crate::declarations::model::Formal {
                    role: FormalRole::Family { .. },
                    ..
                })
            ) {
                let signature = self.signature_for(symbol, environment, at, scope, depth)?;
                return Ok(self.store.intern(Term::FamilyView {
                    family: value,
                    formal: symbol,
                    signature,
                    environment,
                }));
            }
            return Ok(value);
        }
        let environment = self.declaration_environment(symbol, environment);
        let s = self.core.symbol(symbol);
        for (name, builtin) in [
            ("pack_length", PackBuiltin::Length),
            ("pack_element", PackBuiltin::Element),
        ] {
            if self.core.intrinsic(name) == Some(symbol) {
                return Ok(self.store.intern(Term::PackBuiltin(builtin)));
            }
        }
        if let Entity::Formal(formal) = &s.entity {
            if formal.role == FormalRole::Pack {
                return Ok(self.store.intern(Term::DependentPack(symbol)));
            }
            if !matches!(formal.role, FormalRole::Family { .. }) {
                return Ok(self.store.intern(Term::Variable {
                    symbol,
                    domain: domain(formal.role),
                }));
            }
            let signature = self.signature_for(symbol, environment, at, scope, depth)?;
            return Ok(self
                .store
                .intern(Term::FamilyVariable { symbol, signature }));
        }
        let kind = s.kind();
        if !s.formals.is_empty() {
            let signature = self.signature_for(symbol, environment, at, scope, depth)?;
            return Ok(self.store.intern(Term::Family {
                symbol,
                environment,
                signature,
            }));
        }
        if kind == Kind::Type && s.origin.node().is_some() {
            let target = self.alias(symbol, environment, at, scope, depth)?;
            let reference = if environment == self.store.empty_environment() {
                self.store.intern(Term::Nominal {
                    symbol,
                    category: Category::Type,
                })
            } else {
                self.store.intern(Term::Bound {
                    symbol,
                    environment,
                    category: Category::Type,
                })
            };
            return Ok(self.declared_type(reference, target, symbol));
        }
        if kind == Kind::NameAlias && s.origin.node().is_some() {
            let target = self.alias(symbol, environment, at, scope, depth)?;
            let reference = if environment == self.store.empty_environment() {
                self.store.intern(Term::Nominal {
                    symbol,
                    category: Category::Type,
                })
            } else {
                self.store.intern(Term::Bound {
                    symbol,
                    environment,
                    category: Category::Type,
                })
            };
            return Ok(self.store.intern(Term::Alias { reference, target }));
        }
        if kind == Kind::Concept && s.origin.node().is_some() {
            return self.concept_value(symbol, environment, None, at, scope, depth);
        }
        if let Some(category) = category(kind) {
            if environment != self.store.empty_environment() {
                return Ok(self.store.intern(Term::Bound {
                    symbol,
                    environment,
                    category,
                }));
            }
            return Ok(self.store.intern(Term::Nominal { symbol, category }));
        }
        // A package is a namespace, not a template argument; retaining its symbol
        // allows its exported members to be resolved without guessing a category.
        if kind == Kind::Package {
            return Ok(self.store.intern(Term::Nominal {
                symbol,
                category: Category::Module,
            }));
        }
        self.fail(
            "E_ARGUMENT",
            format!("{} has no template argument classification", s.name),
            at,
            scope,
        )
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

    pub(super) fn declaration_environment(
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

    pub(super) fn signature_for(
        &mut self,
        symbol: SymbolId,
        environment: EnvironmentId,
        at: &'a Value,
        scope: ScopeId,
        depth: usize,
    ) -> Answer<SignatureId> {
        self.budget(depth, at, scope)?;
        let key = (symbol, environment);
        match self.signatures.get(&key) {
            Some(Memo::Done(signature)) => {
                return Ok(*signature);
            }
            Some(Memo::Busy) => {
                return self.fail("E_ALIAS_CYCLE", "cyclic template signature", at, scope);
            }
            None => {}
        }
        // Only the signature a graph node requested is uncounted; a nested
        // signature computed inside its algorithm still counts.
        if !std::mem::replace(&mut self.signature_in_graph, false) {
            self.legacy_route("signature", at, scope)?;
        }
        self.signatures.insert(key, Memo::Busy);
        let result = self.make_signature(symbol, environment, at, scope, depth);
        match &result {
            Ok(signature) => {
                self.signatures.insert(key, Memo::Done(*signature));
            }
            Err(_) => {
                self.signatures.remove(&key);
            }
        }
        result
    }

    fn make_signature(
        &mut self,
        symbol: SymbolId,
        environment: EnvironmentId,
        at: &'a Value,
        scope: ScopeId,
        depth: usize,
    ) -> Answer<SignatureId> {
        let formals = self.core.symbol(symbol).formals.clone();
        let mut result = Vec::with_capacity(formals.len());
        for symbol in formals {
            let Entity::Formal(formal) = &self.core.symbol(symbol).entity else {
                return self.fail("E_INTERNAL", "non-formal in a template header", at, scope);
            };
            let (role, constraint, default, prefix) = (
                formal.role,
                formal.constraint,
                formal.default,
                formal.constraint_scope,
            );
            let constraint_spelling = constraint.map(|node| {
                self.store.constraint_spelling(
                    descendant_tokens(node)
                        .map(|token| (token.kind, token.text.clone()))
                        .collect(),
                )
            });
            let slot = if role == FormalRole::Pack {
                Slot::Pack
            } else {
                let constraint = constraint
                    .map(|node| self.resolve_constraint(node, prefix, environment, depth + 1))
                    .transpose()?;
                let default = if let Some(node) = default
                    && role == FormalRole::Tagged(ParameterKind::Value)
                {
                    // M4b: a value default is recorded, not evaluated. The binder
                    // forms it only when its formal is omitted, in the binding so
                    // far (a graph value on the retained route), so a supplied
                    // formal never evaluates its default.
                    Some(self.defer_constant(node, prefix, environment))
                } else if let Some(node) = default {
                    // Type, module and other non-value defaults are still resolved
                    // here (with the type/module argument work, E5).
                    let value = self.resolve_at(node, prefix, environment, depth + 1);
                    Some(match value {
                        Err(error)
                            if rules::untyped_empty_list(error.code, &error.message)
                                && constraint
                                    .is_some_and(|ty| self.store.contains_dependent(ty)) =>
                        {
                            self.defer_constant(node, prefix, environment)
                        }
                        other => other?,
                    })
                } else {
                    None
                };
                let family = if matches!(role, FormalRole::Family { .. }) {
                    Some(self.signature_for(symbol, environment, at, scope, depth + 1)?)
                } else {
                    None
                };
                Slot::Fixed {
                    domain: domain(role),
                    constraint,
                    default,
                    family,
                }
            };
            result.push(Formal {
                symbol,
                slot,
                constraint_spelling,
            });
        }
        let signature = Signature { formals: result };
        signature
            .validate()
            .map_err(|failure| self.diagnostic(failure, at, scope))?;
        Ok(self.store.signature(signature))
    }

    pub(super) fn alias(
        &mut self,
        symbol: SymbolId,
        environment: EnvironmentId,
        at: &'a Value,
        scope: ScopeId,
        depth: usize,
    ) -> Answer<TermId> {
        if self.source_active {
            return self.fail(
                "E_SCHEDULER_UNSUPPORTED",
                "recursive semantic dependency is not migrated",
                at,
                scope,
            );
        }
        self.budget(depth, at, scope)?;
        let key = (symbol, environment);
        match self.aliases.get(&key) {
            Some(Memo::Done(term)) => {
                return Ok(*term);
            }
            Some(Memo::Busy) => {
                return self.fail("E_ALIAS_CYCLE", "cyclic alias expansion", at, scope);
            }
            None => {}
        }
        let (rhs, members) = self.alias_target(symbol, at, scope)?;
        self.enter(at, scope)?;
        self.aliases.insert(key, Memo::Busy);
        self.legacy_route("alias", at, scope)?;
        let result = self.resolve_at(rhs, members, environment, depth + 1);
        self.leave();
        match &result {
            Ok(term) => {
                self.aliases.insert(key, Memo::Done(*term));
            }
            Err(_) => {
                self.aliases.remove(&key);
            }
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
        match self.store.term(term).clone() {
            Term::Declared { reference, .. } => self.application_context(reference, at, scope),
            Term::Nominal { symbol, .. } => {
                let environment = self.store.owned_environment(
                    self.store.empty_environment(),
                    symbol,
                    Vec::new(),
                );
                Ok(Some((symbol, environment)))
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
                let environment = self
                    .store
                    .owned_environment(environment, symbol, Vec::new());
                Ok(Some((symbol, environment)))
            }
            Term::Application {
                family, arguments, ..
            } => {
                let Term::Family {
                    symbol,
                    environment,
                    signature,
                } = *self.store.term(family)
                else {
                    return self.fail(
                        "E_INTERNAL",
                        "application has no family identity",
                        at,
                        scope,
                    );
                };
                if let Some(&environment) = self.application_environments.get(&term) {
                    let selected = self.select_body(term, symbol, environment, at, scope)?;
                    return Ok((!self.retained_selection_pending(term)).then_some(selected));
                }
                let formals = &self.store.signature_of(signature).formals;
                let bindings = formals
                    .iter()
                    .zip(self.store.elements(arguments))
                    .map(|(f, value)| (f.symbol, value))
                    .collect();
                let environment = self.store.owned_environment(environment, symbol, bindings);
                self.application_environments.insert(term, environment);
                let selected = self.select_body(term, symbol, environment, at, scope)?;
                Ok((!self.retained_selection_pending(term)).then_some(selected))
            }
            _ => Ok(None),
        }
    }

    pub(super) fn member(
        &mut self,
        receiver: TermId,
        name: &str,
        _environment: EnvironmentId,
        at: &'a Value,
        scope: ScopeId,
        depth: usize,
    ) -> Answer<TermId> {
        if self.source_active {
            return self.fail(
                "E_SCHEDULER_UNSUPPORTED",
                "recursive semantic dependency is not migrated",
                at,
                scope,
            );
        }
        let receiver = self.store.unalias(receiver);
        let (base, surface) = match self.store.term(receiver) {
            Term::Surface(inner) => (*inner, true),
            _ => (receiver, false),
        };
        // M1: a certified member of a concrete module application is one
        // retained graph: selection, the member body and every nested member
        // call it makes. Certification precedes any task.
        if !surface
            && self.retained_member_route
            && let Term::Application { family, .. } = *self.store.term(base)
            && let Term::Family {
                symbol: primary, ..
            } = *self.store.term(family)
            && !self.store.contains_dependent(base)
            && let Some(&input) = self.application_environments.get(&base)
            && self.retained_member_eligible(primary, base, input, name)?
        {
            let site = self
                .deferred_selection_sites
                .get(&base)
                .copied()
                .unwrap_or(at);
            let value = self.retained_member_value(base, primary, input, name, site, scope)?;
            if let Some(error) = &value.failure {
                // A shared selection failure is reported at this read's own
                // demand site, as the legacy route reports each requester.
                if let Some(projected) = self.retained_failure(base, site, scope) {
                    return Err(projected);
                }
                return Err(error.clone());
            }
            return match &value.value {
                Some(constant) => self.intern_constant(constant.clone(), at, scope, depth),
                // An open selection keeps the legacy symbolic identity: the
                // pending application and the member read on it.
                None if self.retained_selection_pending(base) => {
                    let Term::Application {
                        family, arguments, ..
                    } = *self.store.term(base)
                    else {
                        unreachable!("a member root is an application")
                    };
                    let receiver = self.store.intern(Term::PendingApplication {
                        family,
                        segments: vec![Segment::Known(arguments)],
                    });
                    Ok(self.store.intern(Term::Member {
                        receiver,
                        name: name.to_owned(),
                    }))
                }
                None => Ok(self.defer_constant(at, scope, input)),
            };
        }
        let Some((symbol, environment)) = self.application_context(base, at, scope)? else {
            return Ok(self.store.intern(Term::Member {
                receiver,
                name: name.to_owned(),
            }));
        };
        if matches!(self.core.symbol(symbol).entity, Entity::Formal(_)) {
            return Ok(self.store.intern(Term::Member {
                receiver,
                name: name.to_owned(),
            }));
        }
        if self.store.contains_dependent(base)
            && (self.registries.contains_key(&symbol)
                || self
                    .core
                    .symbol(symbol)
                    .declaration()
                    .is_some_and(|view| view.declaration_only))
        {
            return Ok(self.store.intern(Term::Member {
                receiver,
                name: name.to_owned(),
            }));
        }
        if name == "Surface" && self.core.symbol(symbol).kind() == Kind::Module {
            if self
                .registries
                .get(&symbol)
                .is_some_and(|r| !r.candidates().is_empty())
                && matches!(self.store.term(base), Term::Family { .. })
            {
                return self.fail("E_FAMILY_SURFACE", "unspecialized family has no implicit common surface; require an explicit interface", at, scope);
            }
            return Ok(self.store.intern(Term::Surface(base)));
        }
        let key = (receiver, name.to_owned());
        // Visibility is per requesting scope, so check it before consulting the
        // receiver/member memo (otherwise an internal access can admit an outsider).
        let members = self.core.symbol(symbol).members();
        let mut found = members.and_then(|members| self.core.names(members).get(name));
        // P0-1 rule 3: primary public formals belong to every selected body.
        if found.is_none()
            && let Term::Application { family, .. } = *self.store.term(receiver)
            && let Term::Family {
                symbol: primary, ..
            } = *self.store.term(family)
            && primary != symbol
        {
            found = self
                .core
                .symbol(primary)
                .members()
                .and_then(|members| self.core.names(members).get(name))
                .filter(|&id| {
                    let view = self.core.symbol(id);
                    view.visibility == Visibility::Public
                        && matches!(view.entity, Entity::Formal(_))
                });
        }
        let Some(found) = found else {
            if let Term::Declared { target, .. } = *self.store.term(base) {
                return self.member(target, name, _environment, at, scope, depth + 1);
            }
            return self.fail(
                "E_MEMBER",
                format!("{} has no member {name}", self.core.symbol(symbol).name),
                at,
                scope,
            );
        };
        let view = self.core.symbol(found);
        if surface && view.visibility != Visibility::Public {
            return self.fail(
                "E_MEMBER",
                format!(
                    "{} has no resolvable member {name}",
                    self.core.symbol(symbol).name
                ),
                at,
                scope,
            );
        }
        if view.visibility != Visibility::Public && !self.inside(scope, symbol) {
            let mut failure = self.diagnostic(
                Failure::new("E_VISIBILITY", format!("member {name} is not public")),
                at,
                scope,
            );
            failure.related.push(self.core.note(found));
            return Err(failure);
        }
        match self.members.get(&key) {
            Some(Memo::Done(term)) => {
                return Ok(*term);
            }
            Some(Memo::Busy) => {
                return self.fail("E_ALIAS_CYCLE", "cyclic member resolution", at, scope);
            }
            None => {}
        }
        self.members.insert(key.clone(), Memo::Busy);
        self.legacy_route("member", at, scope)?;
        let result = self.symbol_term(found, environment, at, scope, depth + 1);
        match &result {
            Ok(term) => {
                self.members.insert(key, Memo::Done(*term));
            }
            Err(_) => {
                self.members.remove(&key);
            }
        }
        result
    }

    fn inside(&self, scope: ScopeId, owner: SymbolId) -> bool {
        let mut current = Some(scope);
        while let Some(scope) = current {
            let view = self.core.scope(scope);
            if view.role == crate::declarations::model::ScopeRole::Owned(owner) {
                return true;
            }
            current = view.parent;
        }
        false
    }

    pub(super) fn bracket(
        &mut self,
        receiver: TermId,
        arguments: &[&'a Value],
        environment: EnvironmentId,
        at: &'a Value,
        scope: ScopeId,
        depth: usize,
    ) -> Answer<TermId> {
        if self.source_active {
            return self.fail(
                "E_SCHEDULER_UNSUPPORTED",
                "recursive semantic dependency is not migrated",
                at,
                scope,
            );
        }
        self.budget(depth, at, scope)?;
        let receiver = self.store.unalias(receiver);
        if let Term::PackBuiltin(builtin) = *self.store.term(receiver) {
            return self.pack_builtin(builtin, receiver, arguments, environment, at, scope, depth);
        }
        if let Term::FamilyView {
            family,
            formal,
            signature,
            environment: contract,
        } = *self.store.term(receiver)
        {
            let completed = self.bind_source(
                signature,
                arguments,
                environment,
                contract,
                at,
                scope,
                depth,
            )?;
            let result = self.apply_completed_family(
                family,
                signature,
                completed.clone(),
                at,
                scope,
                depth,
            )?;
            self.check_family_result(formal, contract, &completed, result, at, scope, depth)?;
            return Ok(result);
        }
        let g = self.core.grammar();
        if matches!(
            self.store.term(receiver),
            Term::Constant { .. } | Term::PendingValue { .. } | Term::PendingIndex { .. }
        ) || matches!(self.store.term(receiver), Term::Variable { domain, .. } if *domain == Domain::only(Category::Value))
        {
            return self.constant_index(receiver, arguments, environment, at, scope, depth);
        }
        let (symbol, outer, signature) = match self.store.term(receiver).clone() {
            Term::Family {
                symbol,
                environment,
                signature,
            } => (symbol, environment, signature),
            Term::Nominal { symbol, category }
                if category != Category::Value && category != Category::Component =>
            {
                let signature = self.signature_for(symbol, environment, at, scope, depth)?;
                (symbol, environment, signature)
            }
            Term::Bound {
                symbol,
                environment: outer,
                category,
            } if category != Category::Value && category != Category::Component => {
                let signature = self.signature_for(symbol, outer, at, scope, depth)?;
                (symbol, outer, signature)
            }
            Term::Variable { .. }
            | Term::FamilyVariable { .. }
            | Term::Member { .. }
            | Term::PendingApplication { .. }
            | Term::PendingReference { .. } => {
                let actuals = self.arguments(arguments, None, environment, at, scope, depth)?;
                let segments = match actuals {
                    ArgumentList::Concrete(pack) => vec![Segment::Known(pack)],
                    ArgumentList::Pending(segments) => segments,
                };
                return Ok(self.store.intern(Term::PendingApplication {
                    family: receiver,
                    segments,
                }));
            }
            _ => {
                if arguments.iter().any(|arg| g.is(arg, "pack_expansion")) {
                    return self.fail(
                        "E_PACK_EXPANSION_CONTEXT",
                        "pack expansion requires a template receiver",
                        at,
                        scope,
                    );
                }
                if arguments.is_empty() {
                    return self.fail("E_INDEX_EMPTY", "indexing requires an index", at, scope);
                }
                return self.fail(
                    "E_TYPE_FORM",
                    "receiver is not a template family",
                    at,
                    scope,
                );
            }
        };
        let binding =
            self.bind_source(signature, arguments, environment, outer, at, scope, depth)?;
        let Binding::Bound {
            arguments,
            environment: local,
        } = binding
        else {
            let Binding::Pending(ArgumentList::Pending(segments)) = binding else {
                unreachable!()
            };
            return Ok(self.store.intern(Term::PendingApplication {
                family: receiver,
                segments,
            }));
        };
        let family = self.store.intern(Term::Family {
            symbol,
            environment: outer,
            signature,
        });
        let (term, selected, bound) =
            self.instantiate_application(family, symbol, outer, arguments, local, at, scope)?;
        if self.core.symbol(symbol).kind() == Kind::Concept {
            if matches!(self.store.term(term), Term::PendingApplication { .. }) {
                return Ok(self.defer_constant(at, scope, bound));
            }
            return self.concept_value(selected, bound, Some(term), at, scope, depth + 1);
        }
        if self.core.symbol(symbol).kind() == Kind::Type {
            let target = self.alias(selected, bound, at, scope, depth + 1)?;
            return Ok(self.declared_type(term, target, selected));
        }
        if self.core.symbol(symbol).kind() == Kind::NameAlias {
            let target = self.alias(selected, bound, at, scope, depth + 1)?;
            return Ok(self.store.intern(Term::Alias {
                reference: term,
                target,
            }));
        }
        Ok(term)
    }

    pub(super) fn instantiate_application(
        &mut self,
        family: TermId,
        symbol: SymbolId,
        outer: EnvironmentId,
        arguments: PackId,
        local: EnvironmentId,
        at: &'a Value,
        scope: ScopeId,
    ) -> Answer<(TermId, SymbolId, EnvironmentId)> {
        let bound =
            self.store
                .owned_environment(outer, symbol, self.store.bindings(local).to_vec());
        let category = category(self.core.symbol(symbol).kind()).unwrap_or(Category::Module);
        let term = self.store.intern(Term::Application {
            family,
            arguments,
            category,
        });
        self.application_environments.insert(term, bound);
        self.legacy_route("application", at, scope)?;
        // M1b: the member read that follows this bracket selects the
        // application inside its own graph; nothing is selected here.
        if let Some((node, name)) = self.deferred_member_bracket.clone()
            && node == at as *const Value as usize
            && self.core.symbol(symbol).kind() == Kind::Module
            && !self.store.contains_dependent(term)
            && self.retained_member_route
            && self.retained_member_eligible(symbol, term, bound, &name)?
        {
            self.deferred_member_bracket = None;
            self.store.counters.retained_deferred_selections += 1;
            // The bracket stays the selection's demand site, as for legacy.
            self.deferred_selection_sites.insert(term, at);
            return Ok((term, symbol, bound));
        }
        if self.core.symbol(symbol).kind() == Kind::Concept
            && self.retained_selection_eligible(symbol, term, bound)?
        {
            let record = self.ensure_retained_concept(term, symbol, bound, at, scope)?;
            if self.selected.get(&term).is_none() {
                if let Some(error) = &record.value.failure {
                    return Err(if record.failure_at_callsite {
                        self.diagnostic(Failure::new(error.code, error.message.clone()), at, scope)
                    } else {
                        error.clone()
                    });
                }
            }
        }
        let (selected, bound) = self.select_body(term, symbol, bound, at, scope)?;
        if self.retained_selection_pending(term) {
            let pending = self.store.intern(Term::PendingApplication {
                family,
                segments: vec![Segment::Known(arguments)],
            });
            return Ok((pending, selected, bound));
        }
        Ok((term, selected, bound))
    }

    fn apply_completed_family(
        &mut self,
        family: TermId,
        formal_signature: SignatureId,
        completed: Binding,
        at: &'a Value,
        scope: ScopeId,
        depth: usize,
    ) -> Answer<TermId> {
        self.budget(depth, at, scope)?;
        let Binding::Bound { arguments, .. } = completed else {
            let Binding::Pending(ArgumentList::Pending(segments)) = completed else {
                unreachable!()
            };
            return Ok(self
                .store
                .intern(Term::PendingApplication { family, segments }));
        };
        let signature = self.store.signature_of(formal_signature);
        let actuals = if signature.formals.len() == 1 && signature.formals[0].slot == Slot::Pack {
            let Term::Pack(pack) = *self.store.term(self.store.element(arguments, 0).unwrap())
            else {
                return self.fail("E_INTERNAL", "completed pack slot is not a pack", at, scope);
            };
            pack
        } else {
            let mut flat = Vec::new();
            for (formal, value) in signature.formals.iter().zip(self.store.elements(arguments)) {
                if formal.slot == Slot::Pack {
                    let Term::Pack(pack) = *self.store.term(value) else {
                        return self.fail(
                            "E_INTERNAL",
                            "completed pack slot is not a pack",
                            at,
                            scope,
                        );
                    };
                    flat.extend(self.store.elements(pack));
                } else {
                    flat.push(value);
                }
            }
            self.store.pack(flat)
        };
        if let Term::FamilyView {
            family: supplied,
            formal,
            signature,
            environment,
        } = *self.store.term(family)
        {
            let completed =
                self.bind_formed_source(signature, actuals, environment, at, scope, depth)?;
            let result = self.apply_completed_family(
                supplied,
                signature,
                completed.clone(),
                at,
                scope,
                depth + 1,
            )?;
            self.check_family_result(formal, environment, &completed, result, at, scope, depth)?;
            return Ok(result);
        }
        let Term::Family {
            symbol,
            environment,
            signature,
        } = *self.store.term(family)
        else {
            return self.fail(
                "E_FAMILY_ARGUMENT_KIND",
                "family formal is not bound to an unapplied family",
                at,
                scope,
            );
        };
        let binding = self.bind_formed_source(signature, actuals, environment, at, scope, depth)?;
        let Binding::Bound {
            arguments,
            environment: local,
        } = binding
        else {
            unreachable!()
        };
        let (term, selected, bound) =
            self.instantiate_application(family, symbol, environment, arguments, local, at, scope)?;
        if self.core.symbol(symbol).kind() == Kind::Concept {
            if matches!(self.store.term(term), Term::PendingApplication { .. }) {
                return Ok(self.defer_constant(at, scope, bound));
            }
            return self.concept_value(selected, bound, Some(term), at, scope, depth + 1);
        }
        if self.core.symbol(symbol).kind() == Kind::Type {
            let target = self.alias(selected, bound, at, scope, depth + 1)?;
            return Ok(self.declared_type(term, target, selected));
        }
        if self.core.symbol(symbol).kind() == Kind::NameAlias {
            let target = self.alias(selected, bound, at, scope, depth + 1)?;
            return Ok(self.store.intern(Term::Alias {
                reference: term,
                target,
            }));
        }
        Ok(term)
    }

    pub(super) fn argument_segments(
        &mut self,
        arguments: &[&'a Value],
        signature: Option<SignatureId>,
        environment: EnvironmentId,
        _at: &'a Value,
        scope: ScopeId,
        depth: usize,
    ) -> Answer<Vec<Segment>> {
        let g = self.core.grammar();
        let mut segments = Vec::new();
        let mut fixed = Vec::new();
        let mut pending = false;
        let mut position = 0;
        for &argument in arguments {
            if g.is(argument, "pack_expansion") {
                let pattern = nodes(argument).next().ok_or_else(|| {
                    self.diagnostic(
                        Failure::new("E_INTERNAL", "empty expansion pattern"),
                        argument,
                        scope,
                    )
                })?;
                match self.expand_syntax(pattern, environment, argument, scope, depth)? {
                    Expansion::Concrete(pack) => {
                        position += self.store.len(pack);
                        if !fixed.is_empty() {
                            segments
                                .push(Segment::Known(self.store.pack(std::mem::take(&mut fixed))));
                        }
                        segments.push(Segment::Known(pack));
                    }
                    Expansion::Pending => {
                        pending = true;
                        if !fixed.is_empty() {
                            segments
                                .push(Segment::Known(self.store.pack(std::mem::take(&mut fixed))));
                        }
                        let pointer = pattern as *const Value as usize;
                        let syntax = *self.syntax_index.entry(pointer).or_insert_with(|| {
                            let id = self.syntax_nodes.len() as u32;
                            self.syntax_nodes.push((pattern, scope));
                            id
                        });
                        let unknown = self.store.intern(Term::PendingExpansion {
                            syntax,
                            environment,
                        });
                        segments.push(Segment::Pending(unknown));
                    }
                }
            } else {
                let expected = signature
                    .filter(|_| !pending)
                    .and_then(|signature| {
                        match self
                            .store
                            .signature_of(signature)
                            .formals
                            .get(position)
                            .map(|f| &f.slot)
                        {
                            Some(Slot::Fixed {
                                domain, constraint, ..
                            }) if *domain == Domain::only(Category::Value) => *constraint,
                            _ => None,
                        }
                    })
                    .and_then(|ty| self.constant_type(ty));
                let mut value = if let Some(expected) = expected {
                    self.constant(argument, scope, environment, Some(expected), depth + 1)?
                } else {
                    self.resolve_at(argument, scope, environment, depth + 1)?
                };
                value = self.store.unalias(value);
                if matches!(
                    self.store.term(value),
                    Term::Pack(_) | Term::DependentPack(_)
                ) {
                    return self.fail(
                        "E_PACK_UNEXPANDED",
                        "a pack name must be expanded",
                        argument,
                        scope,
                    );
                }
                // Only an authored scalar actual can auto-apply for a module slot.
                // Expansion elements bypass this formation step entirely (H1).
                if !pending && let Some(signature) = signature {
                    let slot = self
                        .store
                        .signature_of(signature)
                        .formals
                        .get(position)
                        .map(|f| &f.slot);
                    if matches!(slot, Some(Slot::Fixed { domain, .. }) if domain.accepts(Category::Module))
                        && let Term::Family { signature, .. } = self.store.term(value)
                        && self.store.signature_of(*signature).formals.iter().all(|f| {
                            matches!(
                                f.slot,
                                Slot::Pack
                                    | Slot::Fixed {
                                        default: Some(_),
                                        ..
                                    }
                            )
                        })
                    {
                        value =
                            self.bracket(value, &[], environment, argument, scope, depth + 1)?;
                    }
                }
                fixed.push(value);
                position += 1;
            }
        }
        if !fixed.is_empty() {
            segments.push(Segment::Known(self.store.pack(fixed)));
        }
        Ok(segments)
    }

    pub(super) fn arguments(
        &mut self,
        arguments: &[&'a Value],
        signature: Option<SignatureId>,
        environment: EnvironmentId,
        at: &'a Value,
        scope: ScopeId,
        depth: usize,
    ) -> Answer<ArgumentList> {
        let segments =
            self.argument_segments(arguments, signature, environment, at, scope, depth)?;
        if segments
            .iter()
            .any(|segment| matches!(segment, Segment::Pending(_)))
        {
            return Ok(ArgumentList::Pending(segments));
        }
        if let [Segment::Known(pack)] = segments.as_slice() {
            return Ok(ArgumentList::Concrete(*pack));
        }
        let mut elements = Vec::new();
        for segment in segments {
            let Segment::Known(pack) = segment else {
                return self.fail(
                    "E_INTERNAL",
                    "pending segment in concrete arguments",
                    at,
                    scope,
                );
            };
            elements.extend(self.store.elements(pack));
        }
        Ok(ArgumentList::Concrete(self.store.pack(elements)))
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

    pub(super) fn expand_syntax(
        &mut self,
        pattern: &'a Value,
        environment: EnvironmentId,
        at: &'a Value,
        scope: ScopeId,
        depth: usize,
    ) -> Answer<Expansion> {
        let g = self.core.grammar();
        let Some(concrete) = self.expansion_bindings(vec![pattern], environment, at, scope)? else {
            return Ok(Expansion::Pending);
        };
        if let Ok(Some(view)) = spine(g, pattern)
            && view.steps.is_empty()
            && view.name.is_some()
            && concrete.len() == 1
        {
            return Ok(Expansion::Concrete(concrete[0].1));
        }
        let result = self.map_expansion_elements(&concrete, environment, |session, local, _| {
            let term = session.resolve_at(pattern, scope, local, depth + 1)?;
            Ok::<_, Diagnostic>(session.store.unalias(term))
        })?;
        Ok(Expansion::Concrete(self.store.pack(result)))
    }

    pub(super) fn map_expansion_elements<T, E>(
        &mut self,
        concrete: &[(SymbolId, PackId)],
        environment: EnvironmentId,
        mut form: impl FnMut(&mut Self, EnvironmentId, usize) -> std::result::Result<T, E>,
    ) -> std::result::Result<Vec<T>, E> {
        let length = self.store.len(concrete[0].1);
        let mut result = Vec::with_capacity(length);
        for i in 0..length {
            let bindings = concrete
                .iter()
                .map(|&(symbol, pack)| (symbol, self.store.element(pack, i).unwrap()))
                .collect();
            let local = self.store.extend_environment(environment, bindings);
            self.store.counters.expansion_elements += 1;
            result.push(form(self, local, i)?);
        }
        Ok(result)
    }
}
