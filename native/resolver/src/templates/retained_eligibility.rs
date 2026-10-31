//! Preflight for atomic selection and one positive support edge to an atomic leaf.
//! Every required source path is checked before any retained producer starts.
use super::resolve::Answer;
use super::*;
use crate::declarations::kinds::{Kind, ParameterKind};
use crate::declarations::model::{Entity, FormalRole, Id, ScopeId, SymbolId};
use crate::declarations::references::{Step, spine};
use garns_syntax::Value;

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
        if !self.registered || self.core.symbol(primary).kind() != Kind::Module {
            return Ok(false);
        }
        let Term::Application { arguments, .. } = *self.store.term(application) else {
            return Ok(false);
        };
        if self
            .store
            .elements(arguments)
            .any(|term| !self.retained_atomic_term(term))
        {
            return Ok(false);
        }
        self.retained_family_eligible(primary, environment, true)
    }

    fn retained_family_eligible(
        &mut self,
        primary: SymbolId,
        environment: EnvironmentId,
        allow_support: bool,
    ) -> Answer<bool> {
        self.store.counters.retained_preflight_requests += 1;
        let key = (primary, environment, allow_support);
        if let Some(&eligible) = self.retained_family_eligibility.get(&key) {
            return Ok(eligible);
        }
        let result = self.retained_family_eligible_uncached(primary, environment, allow_support)?;
        self.retained_family_eligibility.insert(key, result);
        Ok(result)
    }

    fn retained_family_eligible_uncached(
        &mut self,
        primary: SymbolId,
        environment: EnvironmentId,
        allow_support: bool,
    ) -> Answer<bool> {
        self.store.counters.retained_preflight_headers += 1;
        if self.core.symbol(primary).kind() != Kind::Module {
            return Ok(false);
        }
        let entry = self.guard_expression(primary, true)?;
        let fallback = self.guard_expression(primary, false)?;
        let candidates = self
            .registries
            .get(&primary)
            .map(|registry| registry.candidates().to_vec())
            .unwrap_or_default();
        if candidates.is_empty() && entry.is_none() && fallback.is_none() {
            return Ok(false);
        }
        if let Some(guard) = entry {
            let view = self.core.symbol(primary);
            let scope = view.members().unwrap_or(view.scope);
            if !self.evaluated_guard_only(guard)
                || !self.retained_scalar_syntax(guard, scope, environment)
            {
                return Ok(false);
            }
        }
        for symbol in std::iter::once(primary).chain(
            candidates
                .iter()
                .map(|c| SymbolId::from_index(c.id as usize)),
        ) {
            for &formal in &self.core.symbol(symbol).formals {
                self.store
                    .counters
                    .retained_preflight_nodes
                    .set(self.store.counters.retained_preflight_nodes.get() + 1);
                let Entity::Formal(view) = &self.core.symbol(formal).entity else {
                    unreachable!()
                };
                if !matches!(view.role, FormalRole::Tagged(_)) {
                    return Ok(false);
                }
                // Default result recipes currently describe scalar values. Captured
                // type uses retain their original paths; defaulted types can carry
                // structural member contexts and stay on the existing route.
                if view.default.is_some() && view.role != FormalRole::Tagged(ParameterKind::Value) {
                    return Ok(false);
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
                        return Ok(false);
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
                        return Ok(false);
                    }
                }
                if view.default.is_some_and(|node| {
                    !self.retained_scalar_syntax(node, view.constraint_scope, environment)
                }) {
                    return Ok(false);
                }
            }
            if let Some(guard) = self.guard_expression(symbol, false)? {
                let scope = self
                    .core
                    .symbol(symbol)
                    .members()
                    .unwrap_or(self.core.symbol(symbol).scope);
                if self.evaluated_guard_only(guard) {
                    if !self.retained_scalar_syntax(guard, scope, environment) {
                        return Ok(false);
                    }
                    continue;
                }
                if !allow_support || symbol == primary {
                    return Ok(false);
                }
                let Some(support) = self.retained_support_guard(guard, scope) else {
                    return Ok(false);
                };
                if support
                    .arguments
                    .iter()
                    .any(|argument| !self.retained_scalar_syntax(argument, scope, environment))
                {
                    return Ok(false);
                }
                // Candidate prefixes are ownerless until completion. Children
                // declared inside that candidate require a later lexical migration.
                if self
                    .core
                    .scope(self.core.symbol(support.primary).scope)
                    .role
                    == crate::declarations::model::ScopeRole::Owned(symbol)
                {
                    return Ok(false);
                }
                let outer = self.declaration_environment(support.primary, environment);
                if !self.retained_family_eligible(support.primary, outer, false)? {
                    return Ok(false);
                }
            }
        }
        for candidate in candidates {
            let mut pending = vec![candidate.pattern];
            while let Some(term) = pending.pop() {
                match self.store.term(term) {
                    Term::Pack(pack) => pending.extend(self.store.elements(*pack)),
                    Term::Variable { .. } => {}
                    Term::Nominal { .. } | Term::Constant { .. }
                        if self.retained_atomic_term(term) => {}
                    Term::PendingValue { syntax, .. } => {
                        let (node, scope) = self.syntax_nodes[*syntax as usize];
                        if !self.retained_scalar_syntax(node, scope, environment) {
                            return Ok(false);
                        }
                    }
                    _ => return Ok(false),
                }
            }
        }
        Ok(true)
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
        let reference = spine(self.core.grammar(), source).ok()??;
        let primary = self.core.lookup(reference.name?, scope)?;
        if self.core.symbol(primary).kind() != Kind::Module || reference.steps.len() != 1 {
            return None;
        }
        let Step::Bracket { arguments, .. } = reference.steps.into_iter().next()? else {
            return None;
        };
        Some(SupportGuard {
            primary,
            arguments,
            source,
        })
    }

    fn retained_atomic_term(&self, term: TermId) -> bool {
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
            _ => false,
        }
    }

    fn retained_scalar_syntax(
        &self,
        node: &'a Value,
        scope: ScopeId,
        environment: EnvironmentId,
    ) -> bool {
        let mut pending = vec![node];
        while let Some(node) = pending.pop() {
            self.store
                .counters
                .retained_preflight_nodes
                .set(self.store.counters.retained_preflight_nodes.get() + 1);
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
                "supports_expr" | "list_literal" | "set_literal" | "object_literal"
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
