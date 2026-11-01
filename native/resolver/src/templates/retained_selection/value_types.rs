//! Task-owned evaluation contexts never leave an ambient Session borrow suspended.
use super::super::reference_uses::UseContext;
use super::*;
use garns_values::ConstantType;

#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub(in super::super) enum EvaluationOwner {
    Entry,
    Fallback,
    Candidate(usize),
    Concept,
    ConceptEntry,
    /// M1: a member alias's right-hand side in the selected body.
    Member(u32, bool),
    /// M4: one argument or default value formed for a call in this job.
    Argument(u32),
}

pub(in super::super) struct EvaluationFrame<'a> {
    pub environment: EnvironmentId,
    pub context: UseContext,
    pub seed: u32,
    pub source: &'a Value,
    pub scope: ScopeId,
    pub expected: Option<ConstantType>,
    pub root_expr: Option<super::super::retained_expression_plan::ExprId>,
    /// M1: plan the source as a member body (member calls admitted).
    pub member: bool,
    /// M4: plan the source as a value (an argument or default), not a condition.
    pub value: bool,
}
