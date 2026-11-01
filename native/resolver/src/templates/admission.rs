//! Source constraint admission. Structural module contracts bind public formals
//! in order, so a later requirement can refer to an earlier supplied member.
use super::resolve::Answer;
use super::*;
use crate::cst::descendant_tokens;
use crate::declarations::kinds::{Kind, Visibility};
use crate::declarations::model::{Entity, ScopeId, SymbolId};
use crate::intern::{Map, map};
use garns_syntax::Value;

// Execution-independent admission policy. Drivers differ only in how member
// dependencies are obtained; both consume this same structural obligation.
pub(super) enum CompatibilityPlan {
    Done(bool),
    Structural(TermId, TermId),
}

impl<'a> Session<'a> {
    /// Inspect the constraint declaration without selecting a body or evaluating it.
    /// Declared types keep their reference here: an intent's underlying scalar does
    /// not erase its nominal admission contract.
    pub(super) fn constraint_kind(&self, mut term: TermId) -> Option<Kind> {
        loop {
            term = self.store.unalias(term);
            match *self.store.term(term) {
                Term::Declared { reference, .. } => term = reference,
                Term::Application { family, .. } => term = family,
                Term::Nominal { symbol, .. }
                | Term::Bound { symbol, .. }
                | Term::Family { symbol, .. } => return Some(self.core.symbol(symbol).kind()),
                _ => return None,
            }
        }
    }

    pub(super) fn check_family_result(
        &mut self,
        formal: SymbolId,
        outer: EnvironmentId,
        completed: &Binding,
        result: TermId,
        at: &'a Value,
        scope: ScopeId,
        depth: usize,
    ) -> Answer<()> {
        let Entity::Formal(view) = &self.core.symbol(formal).entity else {
            unreachable!()
        };
        let (Some(constraint), prefix) = (view.constraint, view.constraint_scope) else {
            return Ok(());
        };
        let Binding::Bound { environment, .. } = completed else {
            return Ok(());
        };
        let local =
            self.store
                .owned_environment(outer, formal, self.store.bindings(*environment).to_vec());
        let expected = self.resolve_at(constraint, prefix, local, depth + 1)?;
        if self.compatible(result, expected, at, scope)? {
            return Ok(());
        }
        self.fail(
            "E_FAMILY_RESULT_SURFACE",
            format!(
                "selected family result does not satisfy {} contract",
                self.core.symbol(formal).name
            ),
            at,
            scope,
        )
    }

    pub(super) fn compatible(
        &mut self,
        actual: TermId,
        expected: TermId,
        at: &'a Value,
        scope: ScopeId,
    ) -> Answer<bool> {
        let key = (actual, expected);
        if let Some(&result) = self
            .compatibility
            .get(&key)
            .or_else(|| self.pending_compatibility.get(&key))
        {
            return Ok(result);
        }
        if self.admitting.contains_key(&key) {
            return Ok(true);
        }
        self.enter(at, scope)?;
        self.admitting.insert(key, ());
        self.store.counters.constraint_pairs += 1;
        let result = self.compatible_at(actual, expected, at, scope, &mut map(), 0);
        self.admitting.remove(&key);
        self.leave();
        if let Ok(result) = result {
            self.pending_compatibility.insert(key, result);
        }
        if self.admitting.is_empty() {
            // Nested coinductive successes may rely on the root obligation.
            // Publish them together only after the whole proof succeeds.
            let pending = std::mem::take(&mut self.pending_compatibility);
            if matches!(result, Ok(true)) {
                self.compatibility.extend(pending);
            } else {
                self.compatibility
                    .extend(pending.into_iter().filter(|(_, result)| !result));
            }
        }
        result
    }

    fn compatible_at(
        &mut self,
        actual: TermId,
        expected: TermId,
        at: &'a Value,
        scope: ScopeId,
        seen: &mut Map<(TermId, TermId), ()>,
        depth: usize,
    ) -> Answer<bool> {
        self.budget(depth, at, scope)?;
        if seen.insert((actual, expected), ()).is_some() {
            return Ok(true);
        }
        match self.compatibility_plan(actual, expected, at, scope)? {
            CompatibilityPlan::Done(value) => Ok(value),
            CompatibilityPlan::Structural(actual, expected) => {
                self.structural(actual, expected, at, scope, seen, depth + 1)
            }
        }
    }

    pub(super) fn compatibility_plan(
        &mut self,
        actual: TermId,
        expected: TermId,
        at: &'a Value,
        scope: ScopeId,
    ) -> Answer<CompatibilityPlan> {
        if self.store.equivalent(actual, expected)
            || self.store.contains_dependent(actual)
            || self.store.contains_dependent(expected)
        {
            return Ok(CompatibilityPlan::Done(true));
        }
        if let Term::Surface(inner) = *self.store.term(expected) {
            if self.store.category(actual) != Some(Category::Module) {
                return Ok(CompatibilityPlan::Done(false));
            }
            return Ok(CompatibilityPlan::Structural(actual, inner));
        }
        let (Some((a, _)), Some((e, _))) = (
            self.application_context(actual, at, scope)?,
            self.application_context(expected, at, scope)?,
        ) else {
            return Ok(CompatibilityPlan::Done(false));
        };
        if let Term::Family { symbol, .. } = *self.store.term(expected)
            && let Term::Application { family, .. } = *self.store.term(actual)
            && matches!(self.store.term(family), Term::Family { symbol: actual, .. } if *actual == symbol)
        {
            return Ok(CompatibilityPlan::Done(true));
        }
        match self.core.symbol(e).kind() {
            Kind::Signature => Ok(CompatibilityPlan::Structural(actual, expected)),
            Kind::Record | Kind::ValueType | Kind::Context
                if self.core.symbol(a).kind() == self.core.symbol(e).kind() =>
            {
                Ok(CompatibilityPlan::Structural(actual, expected))
            }
            Kind::BuiltinType
            | Kind::Type
            | Kind::Enum
            | Kind::Primitive
            | Kind::Intent
            | Kind::Format => Ok(CompatibilityPlan::Done(false)),
            _ => self.fail(
                "E_CONSTANT_UNSUPPORTED",
                "constraint requires semantic admission",
                at,
                scope,
            ),
        }
    }

    pub(super) fn structural_requirements(
        &mut self,
        actual: TermId,
        expected: TermId,
        at: &'a Value,
        scope: ScopeId,
    ) -> Answer<Option<(EnvironmentId, EnvironmentId, Vec<(String, SymbolId)>)>> {
        let (Some((_, actual_environment)), Some((owner, bindings))) = (
            self.application_context(actual, at, scope)?,
            self.application_context(expected, at, scope)?,
        ) else {
            return Ok(None);
        };
        let Some(members) = self.core.symbol(owner).members() else {
            return Ok(None);
        };
        let required: Vec<_> = self
            .core
            .names(members)
            .iter()
            .filter(|&(_, id)| self.core.symbol(id).visibility == Visibility::Public)
            .map(|(name, id)| (name.to_owned(), id))
            .collect();
        Ok(Some((actual_environment, bindings, required)))
    }

    fn structural(
        &mut self,
        actual: TermId,
        expected: TermId,
        at: &'a Value,
        scope: ScopeId,
        seen: &mut Map<(TermId, TermId), ()>,
        depth: usize,
    ) -> Answer<bool> {
        self.budget(depth, at, scope)?;
        let Some((actual_environment, mut bindings, required)) =
            self.structural_requirements(actual, expected, at, scope)?
        else {
            return Ok(false);
        };
        let public = self.store.intern(Term::Surface(actual));
        for (name, requirement) in required {
            self.store.counters.constraint_members += 1;
            let supplied =
                match self.member(public, &name, actual_environment, at, scope, depth + 1) {
                    Ok(term) => term,
                    Err(error) if rules::structural_member_non_match(error.code) => {
                        return Ok(false);
                    }
                    Err(error) => {
                        return Err(error);
                    }
                };
            if matches!(self.core.symbol(requirement).entity, Entity::Formal(_)) {
                let slot = self.slot_for(requirement, bindings, at, scope, depth + 1)?;
                match self.admit_source(&slot, supplied, at, scope) {
                    Ok(()) => {}
                    Err(error) if rules::structural_constraint_non_match(error.code) => {
                        return Ok(false);
                    }
                    Err(error) => {
                        return Err(error);
                    }
                }
                if let Some(selected) = self.store.binding(bindings, requirement)
                    && !self.store.equivalent(supplied, selected)
                {
                    return Ok(false);
                }
                bindings = self
                    .store
                    .extend_environment(bindings, vec![(requirement, supplied)]);
                continue;
            }
            let Some((provided, environment)) = self.application_context(supplied, at, scope)?
            else {
                return Ok(false);
            };
            let kind = self.core.symbol(requirement).kind();
            if self.core.symbol(provided).kind() != kind {
                return Ok(false);
            }
            let required = self.symbol_term(requirement, bindings, at, scope, depth + 1)?;
            match kind {
                Kind::Type | Kind::Intent | Kind::Format | Kind::Enum | Kind::Primitive => {
                    if !self.compatible_at(supplied, required, at, scope, seen, depth + 1)? {
                        return Ok(false);
                    }
                }
                Kind::Module | Kind::Record | Kind::Signature | Kind::ValueType | Kind::Context => {
                    if !self.structural(supplied, required, at, scope, seen, depth + 1)? {
                        return Ok(false);
                    }
                }
                Kind::Field => {
                    let left = self.member_type(provided, environment, at, scope, depth + 1)?;
                    let right = self.member_type(requirement, bindings, at, scope, depth + 1)?;
                    let (Some(left), Some(right)) = (left, right) else {
                        return Ok(false);
                    };
                    if !self.compatible_at(left, right, at, scope, seen, depth + 1)? {
                        return Ok(false);
                    }
                }
                _ => {
                    return self.fail(
                        "E_CONSTANT_UNSUPPORTED",
                        "structural member contract requires semantic admission",
                        at,
                        scope,
                    );
                }
            }
            self.structural_requirement_complete(requirement, at, scope)?;
        }
        Ok(true)
    }

    pub(super) fn structural_requirement_complete(
        &self,
        requirement: SymbolId,
        at: &'a Value,
        scope: ScopeId,
    ) -> Answer<()> {
        if self
            .core
            .symbol(requirement)
            .origin
            .node()
            .is_some_and(|node| descendant_tokens(node).any(|token| token.text == "requires"))
        {
            return self.fail(
                "E_CONSTANT_UNSUPPORTED",
                "member requirement needs the condition evaluator",
                at,
                scope,
            );
        }
        Ok(())
    }

    pub(super) fn member_type(
        &mut self,
        symbol: SymbolId,
        environment: EnvironmentId,
        at: &'a Value,
        scope: ScopeId,
        depth: usize,
    ) -> Answer<Option<TermId>> {
        let view = self.core.symbol(symbol);
        let Some(syntax) = view.declaration().and_then(|view| view.declared_type) else {
            return Ok(None);
        };
        let local = view.members().unwrap_or(scope);
        self.budget(depth, at, scope)?;
        self.resolve_at(syntax, local, environment, depth + 1)
            .map(Some)
    }
}
