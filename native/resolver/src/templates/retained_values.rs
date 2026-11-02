//! Canonical values returned by retained concept and expression producers.
//! Value dependence, interface validity and caller rejection are separate facts.
use super::guard_proofs::RecipeId;
use super::retained_candidate::RetainedObligation;
use super::*;
use crate::declarations::model::{Diagnostic, ScopeId, SymbolId};
use garns_values::{Constant, validity::ValidType};
use std::rc::Rc;

#[derive(Clone)]
pub(super) struct RetainedValue {
    pub value: Option<Constant>,
    pub ty: ValidType,
    /// Value, kind, type, validity, shape and member, in ALL_FACETS order.
    pub facets: [RecipeId; 6],
    pub failure: Option<Diagnostic>,
    pub zip_failure: Option<super::zip_failures::ZipRecipeId>,
    pub reusable: bool,
    pub execution_complete: bool,
    pub obligations: Vec<RetainedObligation>,
}

pub(super) struct RetainedConcept {
    pub application: TermId,
    pub primary: SymbolId,
    pub selected: SymbolId,
    pub environment: EnvironmentId,
    pub source: usize,
    pub scope: ScopeId,
    pub body_source: Option<usize>,
    pub body_scope: Option<ScopeId>,
    pub failure_at_callsite: bool,
    pub interface: RecipeId,
    pub value: Rc<RetainedValue>,
}

impl RetainedValue {
    pub(super) fn pending(closed: RecipeId, ty: ValidType) -> Self {
        Self {
            value: None,
            ty,
            facets: [closed; 6],
            failure: None,
            zip_failure: None,
            reusable: true,
            execution_complete: true,
            obligations: Vec::new(),
        }
    }
    pub(super) fn failed(closed: RecipeId, failure: Diagnostic) -> Self {
        Self {
            failure: Some(failure),
            ..Self::pending(closed, ValidType::UNKNOWN)
        }
    }
}

/// Ephemeral interpretation in one evaluation frame. Never stored in a canonical
/// concept record: each caller must obtain these bits from its actual input uses.
pub(super) struct ValueUse {
    pub canonical: Rc<RetainedValue>,
    pub dependent: [bool; 6],
}
impl std::ops::Deref for ValueUse {
    type Target = RetainedValue;
    fn deref(&self) -> &RetainedValue {
        &self.canonical
    }
}
impl ValueUse {
    pub(super) fn closed(value: RetainedValue) -> Self {
        Self {
            canonical: Rc::new(value),
            dependent: [false; 6],
        }
    }
}
