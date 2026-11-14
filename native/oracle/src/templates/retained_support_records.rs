//! Actual support operations, abstracted with their candidate's marker map.
use super::EnvironmentId;
use super::guard_proofs::RecipeId;
use super::retained_support::{SupportChild, SupportOutcome, SupportResult};
use super::uses::EvidenceId;
use crate::declarations::model::{Diagnostic, ScopeId};

pub(super) struct SupportObservation {
    pub evidence: EvidenceId,
    pub canonical_cause: Option<RecipeId>,
    source: usize,
    scope: ScopeId,
    environment: EnvironmentId,
    child: Option<SupportChild>,
    outcome: SupportOutcome,
    child_failure: Option<Diagnostic>,
}

#[derive(Clone)]
pub(super) struct RetainedSupport {
    pub source: usize,
    pub scope: ScopeId,
    pub environment: EnvironmentId,
    pub child: Option<SupportChild>,
    pub outcome: SupportOutcome,
    /// A canonical child failure can be false in this probe.
    pub child_failure: Option<Diagnostic>,
    pub cause: RecipeId,
}

impl SupportObservation {
    pub(super) fn from_result(result: &SupportResult<'_>) -> Self {
        Self {
            evidence: result.stage.evidence,
            canonical_cause: result.stage.canonical_cause,
            source: result.source as *const garns_syntax::Value as usize,
            scope: result.scope,
            environment: result.environment,
            child: result.child,
            outcome: result.outcome,
            child_failure: result.child_failure.clone(),
        }
    }

    pub(super) fn retain(self, cause: RecipeId) -> RetainedSupport {
        RetainedSupport {
            source: self.source,
            scope: self.scope,
            environment: self.environment,
            child: self.child,
            outcome: self.outcome,
            child_failure: self.child_failure,
            cause,
        }
    }
}
