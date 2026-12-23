//! Details belong to a failure, independently of other reads at the same site.
use super::{Db, Dep, FaultKind, Stop, SymbolId, q};

#[derive(Clone, Copy, Debug, Eq, Hash, PartialEq)]
pub enum Detail {
    Plain,
    RuntimeCall,
    Arguments(u32),
    FamilyMember(SymbolId),
    RequiredMember(SymbolId),
    MissingInput { member: SymbolId, parameter: SymbolId, actual: SymbolId, forwarded: q::Site },
    Captured(u32),
    Name(q::Name),
    Explanation(q::Name),
    Member(SymbolId, q::Name),
    InheritedAmbiguity(q::Name),
    StaticPath(q::Name),
    NoMatch(SymbolId),
    Requirement { symbol: SymbolId, entry: bool },
    Text(&'static str),
    ConceptLimit,
    Duplicate([SymbolId; 2]),
}
pub type Diagnostic = (FaultKind, q::Site, Detail);

impl Db<'_> {
    pub(crate) fn fail(&self, kind: FaultKind, at: q::Site, d: Dep) -> Stop {
        self.fail_with(kind, at, d, Detail::Plain)
    }
    pub(crate) fn fail_with(&self, kind: FaultKind, at: q::Site, d: Dep, detail: Detail) -> Stop {
        Stop::Failed(self.failure((kind, at, detail), d))
    }
    pub(crate) fn failure(&self, diagnostic: Diagnostic, d: Dep) -> q::FailureReport {
        let kind = diagnostic.0;
        let id = q::FaultId(self.ids.borrow_mut().faults.intern((diagnostic, false)).0);
        let reported = if kind == FaultKind::Limit {
            q::Issue::Limit(id)
        } else if kind.permits_rejection() {
            q::Issue::Rejectable(id)
        } else {
            q::Issue::Fixed(id)
        };
        q::FailureReport { reasons: q::Failure::one(reported.clone(), d), reported }
    }
    // An ordinary condition may lose its last input when projected onto
    // a literal. That is different from crossing a classification barrier.
    // The sealed bit belongs to the presentation, not to the ordered reasons.
    pub(crate) fn seal(&self, issue: q::Issue) -> q::Issue {
        match issue {
            q::Issue::Rejectable(_) | q::Issue::Fixed(_) => {
                let diagnostic = self.diagnostic(&issue);
                let id = self.ids.borrow_mut().faults.intern((diagnostic, true)).0;
                q::Issue::Fixed(q::FaultId(id))
            }
            other => other,
        }
    }
    pub(crate) fn is_sealed(&self, issue: &q::Issue) -> bool {
        matches!(issue, q::Issue::Limit(_))
            || matches!(issue, q::Issue::Fixed(id) if self.ids.borrow().faults.get(id.0).1)
    }
    pub(crate) fn duplicate(&self, at: q::Site, first: SymbolId, primary: SymbolId) -> Stop {
        Stop::Failed(self.failure(
            (FaultKind::DuplicateSpecialization, at, Detail::Duplicate([first, primary])),
            Dep::default(),
        ))
    }
    pub fn duplicate_notes(&self, detail: Detail) -> Vec<(String, u32, u32)> {
        let Detail::Duplicate(symbols) = detail else { return Vec::new() };
        symbols
            .iter()
            .map(|&id| {
                let note = self.core.note(id);
                (note.file, note.line as u32, note.column as u32)
            })
            .collect()
    }
    pub(crate) fn issue(&self, f: &q::Issue) -> (FaultKind, q::Site) {
        let (kind, at, _) = self.diagnostic(f);
        (kind, at)
    }
    pub(crate) fn diagnostic(&self, f: &q::Issue) -> Diagnostic {
        match f {
            q::Issue::Rejectable(i) | q::Issue::Fixed(i) | q::Issue::Limit(i) | q::Issue::Cycle(_, i) => {
                self.ids.borrow().faults.get(i.0).0
            }
            q::Issue::ReadOnlyCreationAtRequester => {
                (FaultKind::SchedulerUnsupported, q::Site(0), Detail::Plain)
            }
        }
    }
    pub(crate) fn fault(&self, f: &q::Issue) -> FaultKind {
        self.issue(f).0
    }
    // The concept owns the budget for work requested in its body.
    // Keep the limit hard and preserve the child's diagnostic position.
    pub(crate) fn concept_result<T>(&self, mut result: q::Outcome<T>) -> q::Outcome<T> {
        if let q::Outcome::Failed(f) = &mut result
            && let q::Issue::Limit(_) = f.reported
            && let (kind, at, Detail::Plain) = self.diagnostic(&f.reported)
        {
            let detail = (kind, at, Detail::ConceptLimit);
            let id = self.ids.borrow_mut().faults.intern((detail, false)).0;
            if let [c] = f.reasons.conditions()
                && c.fault == f.reported
                && let garns_kernel::dependence::ConditionKind::AnyOf(dep) = c.kind
            {
                f.reasons = q::Failure::one(q::Issue::Limit(q::FaultId(id)), dep);
            }
            f.reported = q::Issue::Limit(q::FaultId(id));
        }
        result
    }
}
