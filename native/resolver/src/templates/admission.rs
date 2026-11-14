//! Source constraint admission. Structural module contracts bind public formals
//! in order, so a later requirement can refer to an earlier supplied member.
use super::resolve::Answer;
use super::*;
use crate::cst::descendant_tokens;
use crate::declarations::kinds::{Kind, Visibility};
use crate::declarations::model::{ScopeId, SymbolId};
use garns_syntax::Value;

// Execution-independent admission policy. Drivers differ only in how member
// dependencies are obtained; both consume this same structural obligation.
pub(super) enum CompatibilityPlan {
    Done(bool),
    Structural(TermId, TermId),
    Nominal(TermId, TermId),
    Role(TermId, TermId),
    Constructor(TermId, TermId),
}

impl<'a> Session<'a> {
    /// Inspect the constraint declaration without selecting a body or evaluating it.
    /// Declared types keep their reference here: an intent's underlying scalar does
    /// not erase its nominal admission contract.
    pub(super) fn constraint_kind(&self, mut term: TermId) -> Option<Kind> {
        loop {
            term = self.store.unalias(term);
            match *self.store.term(term) {
                Term::Declared {
                    reference,
                    target,
                    transparent,
                } => term = if transparent { target } else { reference },
                Term::IdentityRole { .. } => return Some(Kind::RoleConstraint),
                Term::Application { family, .. } => term = family,
                Term::Nominal { symbol, .. }
                | Term::Bound { symbol, .. }
                | Term::Family { symbol, .. } => return Some(self.core.symbol(symbol).kind()),
                _ => return None,
            }
        }
    }

    pub(super) fn compatible(
        &mut self,
        actual: TermId,
        expected: TermId,
        at: &'a Value,
        scope: ScopeId,
    ) -> Answer<bool> {
        if let Some(&value) = self.compatibility.get(&(actual, expected)) {
            return Ok(value);
        }
        match self.compatibility_plan(actual, expected, at, scope)? {
            CompatibilityPlan::Done(value) => Ok(value),
            CompatibilityPlan::Structural(_, _)
            | CompatibilityPlan::Nominal(_, _)
            | CompatibilityPlan::Role(_, _)
            | CompatibilityPlan::Constructor(_, _) => self.fail(
                "E_INTERNAL",
                "structural compatibility must be requested from the scheduler",
                at,
                scope,
            ),
        }
    }

    pub(super) fn compatibility_plan(
        &mut self,
        actual: TermId,
        expected: TermId,
        at: &'a Value,
        scope: ScopeId,
    ) -> Answer<CompatibilityPlan> {
        let transparent = |mut term| {
            loop {
                term = self.store.unalias(term);
                match *self.store.term(term) {
                    Term::Declared {
                        target,
                        transparent: true,
                        ..
                    } => term = target,
                    _ => return term,
                }
            }
        };
        let actual = transparent(actual);
        let expected = transparent(expected);
        if self.store.equivalent(actual, expected)
            || self.store.contains_dependent(actual)
            || self.store.contains_dependent(expected)
        {
            return Ok(CompatibilityPlan::Done(true));
        }
        if let Term::IdentityRole { owner } = *self.store.term(self.store.unalias(expected)) {
            return Ok(CompatibilityPlan::Role(actual, owner));
        }
        if let Term::Surface(inner) = *self.store.term(expected) {
            if !matches!(
                self.store.category(actual),
                Some(Category::Module | Category::Component)
            ) {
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
            Kind::ConstraintConstructor => Ok(CompatibilityPlan::Constructor(actual, expected)),
            Kind::ResourceKind => Ok(CompatibilityPlan::Done(
                self.core.symbol(a).kind() == Kind::Target,
            )),
            Kind::Target => Ok(CompatibilityPlan::Done(
                self.store.equivalent(actual, expected),
            )),
            Kind::Signature => Ok(CompatibilityPlan::Structural(actual, expected)),
            Kind::Record | Kind::ProjectionRow | Kind::ValueType | Kind::Context
                if self.core.symbol(a).kind() == self.core.symbol(e).kind()
                    || matches!(
                        (self.core.symbol(a).kind(), self.core.symbol(e).kind()),
                        (
                            Kind::Record | Kind::ProjectionRow,
                            Kind::Record | Kind::ProjectionRow
                        )
                    ) =>
            {
                Ok(CompatibilityPlan::Structural(actual, expected))
            }
            Kind::Intent if matches!(self.core.symbol(a).kind(), Kind::Intent | Kind::Type) => {
                Ok(CompatibilityPlan::Nominal(actual, expected))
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

    pub(super) fn structural_requirement_complete(
        &self,
        provided: SymbolId,
        requirement: SymbolId,
    ) -> bool {
        let tokens = |symbol| {
            self.core
                .symbol(symbol)
                .origin
                .node()
                .map(|node| {
                    descendant_tokens(node)
                        .map(|token| token.text.as_str())
                        .collect::<Vec<_>>()
                })
                .unwrap_or_default()
        };
        let required = tokens(requirement);
        let Some(start) = required.iter().position(|token| *token == "requires") else {
            return true;
        };
        let provided = tokens(provided);
        provided
            .iter()
            .position(|token| *token == "requires")
            .is_some_and(|index| provided[index..] == required[start..])
    }
}
