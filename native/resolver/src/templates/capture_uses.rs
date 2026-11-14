//! Causal projection consumes the record retained by authoritative selection.
//! Records contain semantic identities and input paths, never a caller's token.
use super::matching::MatchRecord;
use super::*;
use crate::declarations::model::SymbolId;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum CandidateState {
    PatternRejected,
    AdmissionRejected,
    ReplayRejected,
    GuardRejected,
    Pending,
    Viable,
}

#[derive(Clone, Debug)]
pub(crate) struct CandidateDecision {
    pub candidate: SymbolId,
    pub(super) matching: MatchRecord,
    pub state: CandidateState,
    /// A strictly dominated candidate is retained for audit but cannot change the choice.
    pub needed_for_choice: bool,
    /// A hard failure ends selection at this stage; it is never a candidate rejection.
    pub failure: Option<&'static str>,
}

#[derive(Clone, Debug)]
pub(crate) enum SelectionOutcome {
    Pending,
    Primary,
    Selected(SymbolId),
    NoImplementation,
    Ambiguous(Vec<u32>),
    HardFailure(&'static str),
}

#[derive(Clone, Debug)]
pub(crate) struct SelectionDecision {
    pub primary: SymbolId,
    pub outcome: SelectionOutcome,
    pub candidates: Vec<CandidateDecision>,
}

impl<'a> Session<'a> {}
