//! Cycle-safe preflight for atomic selection and positive scalar support graphs.
//! Every required source path is checked before any retained producer starts.
use super::resolve::Answer;
use super::retained_expression_plan::{ExprId, ExpressionKind};
use super::*;
use crate::declarations::kinds::{Kind, ParameterKind};
use crate::declarations::model::{Entity, FormalRole, Id, ScopeId, SymbolId};
use crate::declarations::references::spine;
use crate::intern::{Map, map};
use garns_syntax::Value;

type EligibilityKey = (SymbolId, EnvironmentId, bool);

struct FamilyNode {
    key: EligibilityKey,
    parents: Vec<usize>,
    eligible: bool,
}

pub(super) struct SupportGuard<'a> {
    pub primary: SymbolId,
    pub arguments: Vec<&'a Value>,
    pub source: &'a Value,
}

impl<'a> Session<'a> {
    /// Eligibility is decided before creating any producer. A running migrated
    /// operation never falls back by restarting the old synchronous selection.
    pub(super) fn retained_selection_eligible(
        &mut self,
        primary: SymbolId,
        application: TermId,
        environment: EnvironmentId,
    ) -> Answer<bool> {
        // Registration may itself select applications while constructing patterns.
        // Never publish a retained decision against an incomplete registry.
        if !self.registered
            || !matches!(
                self.core.symbol(primary).kind(),
                Kind::Module | Kind::Concept
            )
        {
            return Ok(false);
        }
        // Plain modules keep their existing root route even if a concept/support
        // graph previously certified this family as an interface dependency.
        if self.core.symbol(primary).kind() == Kind::Module
            && self
                .registries
                .get(&primary)
                .is_none_or(|registry| registry.candidates().is_empty())
            && self.guard_expression(primary, true)?.is_none()
            && self.guard_expression(primary, false)?.is_none()
        {
            return Ok(false);
        }
        let Term::Application { arguments, .. } = *self.store.term(application) else {
            return Ok(false);
        };
        if self
            .store
            .elements(arguments)
            .any(|term| !self.retained_argument_term(term))
        {
            return Ok(false);
        }
        self.retained_family_eligible(primary, environment)
    }

    fn retained_family_eligible(
        &mut self,
        primary: SymbolId,
        environment: EnvironmentId,
    ) -> Answer<bool> {
        self.store.counters.retained_preflight_requests += 1;
        // The final component remains for cache compatibility; every certified
        // family now permits the same recursively positive support domain.
        let key = (primary, environment, true);
        if let Some(&eligible) = self.retained_family_eligibility.get(&key) {
            return Ok(eligible);
        }
        let mut indices: Map<EligibilityKey, usize> = map();
        indices.insert(key, 0);
        let mut nodes = vec![FamilyNode {
            key,
            parents: Vec::new(),
            eligible: true,
        }];
        let mut invalid = Vec::new();
        let mut cursor = 0;
        while cursor < nodes.len() {
            self.retained_preflight_node();
            let (family, environment, _) = nodes[cursor].key;
            if cursor != 0 {
                self.store.counters.retained_preflight_requests += 1;
            }
            let dependencies = match self.retained_family_eligibility.get(&nodes[cursor].key) {
                Some(true) => Some(Vec::new()),
                Some(false) => None,
                None => self.retained_family_dependencies(family, environment)?,
            };
            if let Some(dependencies) = dependencies {
                for (child, outer) in dependencies {
                    let child_key = (child, outer, true);
                    let child_index = *indices.entry(child_key).or_insert_with(|| {
                        let index = nodes.len();
                        nodes.push(FamilyNode {
                            key: child_key,
                            parents: Vec::new(),
                            eligible: true,
                        });
                        index
                    });
                    nodes[child_index].parents.push(cursor);
                }
            } else {
                nodes[cursor].eligible = false;
                invalid.push(cursor);
            }
            cursor += 1;
        }
        // Local success is provisional until every reachable header is known.
        // Propagate each invalid node once through its incoming edges, including
        // back edges. An SCC containing any unsupported dependency is all false.
        while let Some(index) = invalid.pop() {
            self.retained_preflight_node();
            for parent in std::mem::take(&mut nodes[index].parents) {
                self.store.counters.retained_preflight_propagations += 1;
                if nodes[parent].eligible {
                    nodes[parent].eligible = false;
                    invalid.push(parent);
                }
            }
        }
        let result = nodes[0].eligible;
        for node in nodes {
            self.retained_preflight_node();
            self.retained_family_eligibility
                .insert(node.key, node.eligible);
        }
        Ok(result)
    }

    pub(super) fn retained_preflight_node(&self) {
        let counter = &self.store.counters.retained_preflight_nodes;
        counter.set(counter.get() + 1);
    }

    fn retained_family_dependencies(
        &mut self,
        primary: SymbolId,
        environment: EnvironmentId,
    ) -> Answer<Option<Vec<(SymbolId, EnvironmentId)>>> {
        self.store.counters.retained_preflight_headers += 1;
        let mut dependencies = Vec::new();
        let kind = self.core.symbol(primary).kind();
        if !matches!(kind, Kind::Module | Kind::Concept) {
            return Ok(None);
        }
        let mut inspected = map();
        let entry = self.guard_expression(primary, true)?;
        let candidates = self
            .registries
            .get(&primary)
            .map(|registry| registry.candidates().to_vec())
            .unwrap_or_default();
        if let Some(guard) = entry {
            let view = self.core.symbol(primary);
            let scope = view.members().unwrap_or(view.scope);
            let Some(plan) = self.retained_expression_plan(guard, scope, environment, true)? else {
                return Ok(None);
            };
            if !self.retained_plan_dependencies(
                plan,
                None,
                environment,
                &mut inspected,
                &mut dependencies,
            ) {
                return Ok(None);
            }
        }
        for symbol in std::iter::once(primary).chain(
            candidates
                .iter()
                .map(|c| SymbolId::from_index(c.id as usize)),
        ) {
            self.retained_preflight_node();
            for &formal in &self.core.symbol(symbol).formals {
                self.retained_preflight_node();
                let Entity::Formal(view) = &self.core.symbol(formal).entity else {
                    unreachable!()
                };
                match view.role {
                    FormalRole::Tagged(_) => {}
                    // I6: an unconstrained, undefaulted pack formal captures already
                    // formed atomic elements; nothing is formed or admitted per element.
                    FormalRole::Pack if view.default.is_none() && view.constraint.is_none() => {
                        continue;
                    }
                    _ => {
                        return Ok(None);
                    }
                }
                // Default result recipes currently describe scalar values. Captured
                // type uses retain their original paths; defaulted types can carry
                // structural member contexts and stay on the existing route.
                if view.default.is_some() && view.role != FormalRole::Tagged(ParameterKind::Value) {
                    return Ok(None);
                }
                if let Some(constraint) = view.constraint {
                    let Some(reference) = spine(self.core.grammar(), constraint).map_err(|e| {
                        self.diagnostic(
                            Failure::new("E_INTERNAL", e.message),
                            e.at,
                            view.constraint_scope,
                        )
                    })?
                    else {
                        return Ok(None);
                    };
                    if !reference.steps.is_empty()
                        || reference
                            .name
                            .and_then(|name| self.core.lookup(name, view.constraint_scope))
                            .is_none_or(|symbol| {
                                !matches!(
                                    self.core.symbol(symbol).entity,
                                    Entity::Builtin(Kind::BuiltinType)
                                )
                            })
                    {
                        return Ok(None);
                    }
                }
                if view.default.is_some_and(|node| {
                    !self.retained_scalar_syntax(node, view.constraint_scope, environment)
                }) {
                    return Ok(None);
                }
            }
            let scope = self
                .core
                .symbol(symbol)
                .members()
                .unwrap_or(self.core.symbol(symbol).scope);
            let forbidden_owner = (symbol != primary).then_some(symbol);
            // Concept evaluation reaches the selected declaration's own clauses
            // as well as the primary selection interface.
            if kind == Kind::Concept && symbol != primary {
                if let Some(guard) = self.guard_expression(symbol, true)? {
                    let Some(plan) =
                        self.retained_expression_plan(guard, scope, environment, true)?
                    else {
                        return Ok(None);
                    };
                    if !self.retained_plan_dependencies(
                        plan,
                        forbidden_owner,
                        environment,
                        &mut inspected,
                        &mut dependencies,
                    ) {
                        return Ok(None);
                    }
                }
            }
            if let Some(guard) = self.guard_expression(symbol, false)? {
                let Some(plan) = self.retained_expression_plan(guard, scope, environment, true)?
                else {
                    return Ok(None);
                };
                if !self.retained_plan_dependencies(
                    plan,
                    forbidden_owner,
                    environment,
                    &mut inspected,
                    &mut dependencies,
                ) {
                    return Ok(None);
                }
            }
            if kind == Kind::Concept
                && !self
                    .core
                    .symbol(symbol)
                    .declaration()
                    .is_some_and(|d| d.declaration_only)
            {
                let Ok(body) = self.retained_concept_body(symbol) else {
                    return Ok(None);
                };
                let Some(plan) = self.retained_expression_plan(body, scope, environment, true)?
                else {
                    return Ok(None);
                };
                if !self.retained_plan_dependencies(
                    plan,
                    forbidden_owner,
                    environment,
                    &mut inspected,
                    &mut dependencies,
                ) {
                    return Ok(None);
                }
            }
        }
        for candidate in candidates {
            let mut pending = vec![candidate.pattern];
            while let Some(term) = pending.pop() {
                self.retained_preflight_node();
                match self.store.term(term) {
                    Term::Pack(pack) => pending.extend(self.store.elements(*pack)),
                    // I6: fixed atomic elements and one trailing pack formal.
                    Term::Sequence { fixed, tail } => {
                        pending.extend(self.store.elements(*fixed));
                        if let Some(tail) = *tail {
                            let pack_formal = match self.store.term(tail) {
                                Term::DependentPack(symbol) => matches!(
                                    &self.core.symbol(*symbol).entity,
                                    Entity::Formal(view) if view.role == FormalRole::Pack
                                ),
                                _ => false,
                            };
                            if !pack_formal {
                                return Ok(None);
                            }
                        }
                    }
                    Term::Variable { .. } => {}
                    Term::Nominal { .. } | Term::Constant { .. }
                        if self.retained_atomic_term(term) => {}
                    Term::PendingValue { syntax, .. } => {
                        let (node, scope) = self.syntax_nodes[*syntax as usize];
                        if !self.retained_scalar_syntax(node, scope, environment) {
                            return Ok(None);
                        }
                    }
                    _ => return Ok(None),
                }
            }
        }
        Ok(Some(dependencies))
    }

    fn retained_plan_dependencies(
        &mut self,
        root: ExprId,
        forbidden_owner: Option<SymbolId>,
        environment: EnvironmentId,
        inspected: &mut Map<ExprId, ()>,
        dependencies: &mut Vec<(SymbolId, EnvironmentId)>,
    ) -> bool {
        let mut pending = vec![root];
        while let Some(id) = pending.pop() {
            self.retained_preflight_node();
            if inspected.insert(id, ()).is_some() {
                continue;
            }
            let plan = self.retained_expression_plans.shared(id);
            let calls = match &plan.kind {
                ExpressionKind::Scalar { calls } => calls.as_slice(),
                ExpressionKind::Concept(call) | ExpressionKind::Support(call) => {
                    std::slice::from_ref(call)
                }
                ExpressionKind::Not(child) => {
                    pending.push(*child);
                    continue;
                }
                ExpressionKind::Boolean { operands, .. } => {
                    pending.extend(operands.iter().copied());
                    continue;
                }
            };
            for call in calls {
                // I6: retained support and concept proofs compose atomic Root paths
                // only. A callee with a pack formal yields Element/Slice paths, so
                // its caller keeps the existing route before any task starts.
                if self.retained_has_pack_formal(call.primary) {
                    return false;
                }
                if forbidden_owner.is_some_and(|owner| {
                    self.core.scope(self.core.symbol(call.primary).scope).role
                        == crate::declarations::model::ScopeRole::Owned(owner)
                }) {
                    return false;
                }
                let outer = self.retained_proof_environment(call.primary, environment);
                self.store.counters.retained_preflight_edges += 1;
                dependencies.push((call.primary, outer));
            }
        }
        true
    }

    /// This context carries only already-known bindings for syntax certification;
    /// it is never used as the semantic environment of a child application. A
    /// future lexical owner has no layer yet. Keep known ambient bindings rather
    /// than treating them as absent: a referenced outer list must still exclude
    /// the route. New child scalar bindings are checked at their argument sites.
    fn retained_proof_environment(
        &mut self,
        primary: SymbolId,
        environment: EnvironmentId,
    ) -> EnvironmentId {
        let lexical = self.declaration_environment(primary, environment);
        if lexical == self.store.empty_environment()
            && matches!(
                self.core.scope(self.core.symbol(primary).scope).role,
                crate::declarations::model::ScopeRole::Owned(_)
            )
        {
            environment
        } else {
            lexical
        }
    }

    pub(super) fn retained_support_guard(
        &self,
        mut node: &'a Value,
        scope: ScopeId,
    ) -> Option<SupportGuard<'a>> {
        loop {
            if self.core.grammar().is(node, "supports_expr") {
                break;
            }
            if crate::cst::child_tokens(node).any(|token| !matches!(token.text.as_str(), "(" | ")"))
            {
                return None;
            }
            let mut nodes = crate::cst::nodes(node);
            let only = nodes.next()?;
            if nodes.next().is_some() {
                return None;
            }
            node = only;
        }
        let source = crate::cst::nodes(node).next()?;
        let call = self.retained_call_spec(source, scope, true)?;
        Some(SupportGuard {
            primary: call.primary,
            arguments: call.arguments,
            source: call.source,
        })
    }

    /// Whether the family or any registered candidate declares a pack formal.
    fn retained_has_pack_formal(&self, primary: SymbolId) -> bool {
        let candidates = self
            .registries
            .get(&primary)
            .map(|registry| registry.candidates())
            .unwrap_or_default();
        std::iter::once(primary)
            .chain(
                candidates
                    .iter()
                    .map(|c| SymbolId::from_index(c.id as usize)),
            )
            .any(|symbol| {
                self.core.symbol(symbol).formals.iter().any(|&formal| {
                    matches!(
                        &self.core.symbol(formal).entity,
                        Entity::Formal(view) if view.role == FormalRole::Pack
                    )
                })
            })
    }

    /// I6: an application argument is atomic, or one already formed pack of
    /// atomic elements bound to a pack formal. Nested packs stay on the old route.
    fn retained_argument_term(&self, term: TermId) -> bool {
        match self.store.term(term) {
            Term::Pack(pack) => self
                .store
                .elements(*pack)
                .all(|element| self.retained_atomic_term(element)),
            _ => self.retained_atomic_term(term),
        }
    }

    pub(super) fn retained_atomic_term(&self, term: TermId) -> bool {
        match self.store.term(term) {
            Term::Constant { .. } => matches!(
                self.constant_value(term),
                Some(
                    garns_values::Constant::Integer(_)
                        | garns_values::Constant::Boolean(_)
                        | garns_values::Constant::Text(_)
                )
            ),
            Term::Nominal { symbol, .. } => matches!(
                self.core.symbol(*symbol).entity,
                Entity::Builtin(Kind::BuiltinType)
            ),
            Term::Variable { .. } => true,
            Term::PendingValue { syntax, .. } => {
                // Selection never evaluates this unresolved scalar: its
                // application completes Pending before candidate/body work.
                // Check shape without following symbolic binding chains.
                let (source, scope) = self.syntax_nodes[*syntax as usize];
                self.retained_scalar_syntax(source, scope, self.store.empty_environment())
            }
            _ => false,
        }
    }

    pub(super) fn retained_scalar_syntax(
        &self,
        node: &'a Value,
        scope: ScopeId,
        environment: EnvironmentId,
    ) -> bool {
        let mut pending = vec![node];
        while let Some(node) = pending.pop() {
            self.retained_preflight_node();
            if let Some(child) = self.retained_scalar_child(node) {
                pending.push(child);
                continue;
            }
            if let Ok(Some(reference)) = spine(self.core.grammar(), node) {
                if !reference.steps.is_empty() {
                    return false;
                }
                if let Some(symbol) = reference
                    .name
                    .and_then(|name| self.core.lookup(name, scope))
                {
                    if !matches!(
                        self.core.symbol(symbol).entity,
                        Entity::Formal(_) | Entity::Builtin(_)
                    ) {
                        return false;
                    }
                    // Inspect only referenced outer bindings through the indexed
                    // lookup. Never flatten or rescan the enclosing environment.
                    if self
                        .store
                        .binding(environment, symbol)
                        .is_some_and(|term| !self.retained_atomic_term(term))
                    {
                        return false;
                    }
                }
            }
            if matches!(
                self.core.grammar().rule(node),
                "supports_expr"
                    | "evaluate_expr"
                    | "list_literal"
                    | "set_literal"
                    | "object_literal"
            ) {
                return false;
            }
            if crate::cst::child_tokens(node).any(|token| token.text == "...") {
                return false;
            }
            pending.extend(crate::cst::nodes(node));
        }
        true
    }
}
