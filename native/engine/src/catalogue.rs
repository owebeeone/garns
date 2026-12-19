//! Phase 1.3 proposal against c9255ad, §§2.3–2.9. The table fixes the input
//! and result types together. IDs stand for session interners. There is no
//! evaluator, task-local state, scheduling or cache in this model.
//!
//! Each producer records its own inputs. Caller proofs, positions for reanchoring,
//! request order and depth stay out of shared identities. See tests/inventory.rs
//! for the source mapping and the rationale for refinements to §2.9.

use garns_kernel::dependence::{Dep, Facets, Fault};
use std::hash::Hash;
use std::rc::Rc;

macro_rules! ids {
    ($($id:ident),+) => {$(
        #[derive(Clone, Copy, Debug, Eq, Hash, Ord, PartialEq, PartialOrd)]
        pub struct $id(pub u32);
    )+};
}

ids!(Site, Scope, Symbol, Term, Pack, Name);
ids!(SignatureId, TypeId, ValueId, SlotId, DescriptionId);
ids!(Obligations, SccId, FaultId);

/// A binding ID includes any component instance. Registration sees an
/// incomplete declaration set. Its references and applications must never
/// populate linked lookups at the same syntax and bindings. Scope IDs for
/// member access likewise identify the lexical scope in its declaration view.
#[derive(Clone, Copy, Debug, Eq, Hash, PartialEq)]
pub enum Environment {
    Registering(u32),
    Linked(u32),
}

// Site identifies syntax and lexical scope. Application terms include the
// family with its enclosing bindings and the canonical actual pack.
#[derive(Clone, Copy, Debug, Eq, Hash, PartialEq)]
pub struct Family {
    pub symbol: Symbol,
    pub environment: Environment,
}

#[derive(Clone, Copy, Debug, Eq, Hash, PartialEq)]
pub struct AliasInstance {
    pub declaration: Family,
    pub body: Site,
}

#[derive(Clone, Copy, Debug, Eq, Hash, PartialEq)]
pub enum ReferenceMode {
    Condition,
    DefaultArgument(Symbol),
    FieldDefault(Term),
    Entry,
    RegisteredEntry,
    Ordinary,
    Pattern,
    Symbol(Symbol),
    Prefix(u32),
    Replay(Term),
    Probe,
    Form(Option<TypeId>),
}

#[derive(Clone, Copy, Debug, Eq, Hash, PartialEq)]
pub enum ValueMode {
    Expression { expected: Option<TypeId>, probe: bool },
    ConceptCall,
    SupportCall,
    ScalarCall(u32),
}

#[derive(Clone, Copy, Debug, Eq, Hash, PartialEq)]
pub enum CheckIndex {
    Replay(u32),
    Guard,
    SupportGuard,
}

/// Compatibility is requested and looked up with the very same unaliased
/// pair. Its private structural assumptions are never independent roots.
#[derive(Clone, Copy, Debug, Eq, Hash, PartialEq)]
pub struct Unaliased(Term);

impl Compatible {
    pub(crate) fn terms(self) -> (Term, Term) {
        (self.actual.0, self.expected.0)
    }
    pub fn new(actual: Term, expected: Term, unalias: impl Fn(Term) -> Term) -> Self {
        Self { actual: Unaliased(unalias(actual)), expected: Unaliased(unalias(expected)) }
    }
}

/// FaultId represents kind, anchor (site or requester) and detail together.
/// These policy classes stand in for §2.4's full diagnostic vocabulary.
#[derive(Clone, Debug, Eq, Hash, PartialEq)]
pub enum Issue {
    Rejectable(FaultId),
    Fixed(FaultId),
    ReadOnlyCreationAtRequester,
    Limit(FaultId),
    Cycle(SccId, FaultId),
}

impl Fault for Issue {
    fn is_limit(&self) -> bool {
        matches!(self, Self::Limit(_))
    }

    fn permits_rejection(&self) -> bool {
        matches!(self, Self::Rejectable(_))
    }
}

pub type Failure = garns_kernel::dependence::Failure<Issue>;

/// Keep the boundary's chosen issue even when it belongs to a later
/// condition. An outer boundary projects all reasons, then chooses anew.
#[derive(Clone)]
pub struct FailureReport {
    pub reasons: Failure,
    pub reported: Issue,
}

#[derive(Clone)]
pub enum Outcome<T> {
    Known { value: T, deps: Facets<Dep> },
    Pending(Obligations),
    Failed(FailureReport),
}

/// Registration with no family performs the single global traversal.
/// A specific family reads that record. Preserve errors in emission order.
pub struct RegistrationRecord {
    pub families: Rc<[(Family, Rc<[Symbol]>)]>,
    pub diagnostics: Rc<[Failure]>,
}

#[derive(Clone)]
pub struct BoundFrame {
    pub environment: Environment,
    pub obligations: Obligations,
}

#[derive(Clone)]
pub enum CheckStage {
    Skipped,
    Passed(Facets<Dep>),
    Rejected(Failure),
    Pending(Obligations),
    Failed(FailureReport),
}

/// QualityR3 D-20(2b) supersedes §2.5's pending-guard recommendation.
/// Recheck after binding. If an unresolved guard could affect the choice,
/// SelectionRecord.choice is Pending, including for opposing unknown guards.
#[derive(Clone)]
pub enum CandidateOutcome {
    /// R19 cause joins pattern pairs, admission, default validity, replay
    /// and guard value. The choice contributes to the application's Member.
    Selected {
        frame: Rc<BoundFrame>,
        cause: Dep,
    },
    Pending(Obligations),
    Rejected(Failure),
    Hard(FailureReport),
}

impl CandidateOutcome {
    pub fn ranking_input(&self) -> Option<(&BoundFrame, Dep)> {
        match self {
            Self::Selected { frame, cause } => Some((frame, *cause)),
            Self::Pending(_) | Self::Rejected(_) | Self::Hard(_) => None,
        }
    }
}

#[derive(Clone)]
pub struct SelectionRecord {
    pub entry: Option<CheckStage>,
    pub candidates: Rc<[CandidateOutcome]>,
    pub fallback: Option<CheckStage>,
    pub choice: Outcome<(Symbol, Rc<BoundFrame>)>,
}

/// Static part of §2.3. Execution through Cx is outside the model.
pub trait Query: Copy + Eq + Hash + Into<AnyKey> + 'static {
    type Outcome: 'static;
    fn retire_on_cycle(self) -> bool {
        self.into().retire_on_cycle()
    }
}

macro_rules! catalogue {
    ($($key:ident { $($field:ident: $ty:ty),+ } => $result:ty;)+) => {
        #[derive(Clone, Copy, Debug, Eq, Hash, PartialEq)]
        pub enum AnyKey { $($key($key)),+ }
        $(
            #[derive(Clone, Copy, Debug, Eq, Hash, PartialEq)]
            pub struct $key { $(pub $field: $ty),+ }
            impl Query for $key { type Outcome = $result; }
            impl From<$key> for AnyKey {
                fn from(key: $key) -> Self { Self::$key(key) }
            }
        )+
    };
}

catalogue! {
    Signature { family: Family } => Outcome<SignatureId>;
    Registration { family: Option<Family> } => RegistrationRecord;
    Patterns { signature: SignatureId, site: Site, environment: Environment, defaults: bool } => Outcome<Pack>;
    Slot { formal: Symbol, environment: Environment } => Outcome<SlotId>;
    Reference { site: Site, environment: Environment, mode: ReferenceMode, effects: bool } => Outcome<Term>;
    Apply { receiver: Term, site: Site, environment: Environment, formed: Option<Pack>, effects: bool } => Outcome<Term>;
    Member { receiver: Term, name: Name, scope: Scope, requester: Environment, inherited_from: Option<Environment>, probe: bool, effects: bool } => Outcome<Term>;
    Value { site: Site, environment: Environment, mode: ValueMode, effects: bool } => Outcome<ValueId>;
    Description { site: Site, environment: Environment } => Outcome<DescriptionId>;
    Compatible { actual: Unaliased, expected: Unaliased } => Outcome<()>;
    Bound { application: Term, candidate: Symbol } => Outcome<BoundFrame>;
    Check { application: Term, candidate: Symbol, index: CheckIndex } => CheckStage;
    Candidate { application: Term, candidate: Symbol } => CandidateOutcome;
    Selection { application: Term } => SelectionRecord;
    AliasBody { instance: AliasInstance, effects: bool } => Outcome<Term>;
    Concept { application: Term } => Outcome<ValueId>;
    Creation { site: Site, environment: Environment, effects: bool } => Outcome<Term>;
}

impl AnyKey {
    /// Restrict a request *before* memo lookup. Inherit through all descendants.
    pub fn under(mut self, effects: bool) -> Self {
        match &mut self {
            Self::Reference(k) => {
                k.effects &= effects
                    && matches!(k.environment, Environment::Linked(_))
                    && !matches!(k.mode, ReferenceMode::Probe | ReferenceMode::Pattern);
            }
            Self::Member(k) => k.effects &= effects && !k.probe,
            Self::AliasBody(k) => k.effects = false,
            Self::Value(k) => {
                k.effects &= effects
                    && matches!(k.environment, Environment::Linked(_))
                    && !matches!(k.mode, ValueMode::SupportCall | ValueMode::Expression { probe: true, .. });
            }
            Self::Apply(k) => k.effects &= effects && matches!(k.environment, Environment::Linked(_)),
            Self::Creation(k) => k.effects &= effects && matches!(k.environment, Environment::Linked(_)),
            _ => {}
        }
        self
    }

    pub fn effects(self) -> bool {
        match self.under(true) {
            Self::Reference(k) => k.effects,
            Self::Member(k) => k.effects,
            Self::Apply(k) => k.effects,
            Self::Value(k) => k.effects,
            Self::Creation(k) => k.effects,
            _ => false,
        }
    }

    /// Only a support guard or a call can break a projected cycle.
    pub fn retire_on_cycle(self) -> bool {
        match self {
            Self::Check(k) => k.index == CheckIndex::SupportGuard,
            Self::Value(k) => {
                matches!(k.mode, ValueMode::ConceptCall | ValueMode::SupportCall | ValueMode::ScalarCall(_))
            }
            _ => false,
        }
    }

    fn site(&self) -> Option<Site> {
        match self {
            Self::Reference(k) => Some(k.site),
            Self::Apply(k) => Some(k.site),
            Self::AliasBody(k) => Some(k.instance.body),
            Self::Description(k) => Some(k.site),
            Self::Creation(k) => Some(k.site),
            Self::Value(k) => Some(k.site),
            Self::Patterns(k) => Some(k.site),
            _ => None,
        }
    }
}

impl Creation {
    pub fn permission(self) -> Result<(), Issue> {
        AnyKey::from(self).effects().then_some(()).ok_or(Issue::ReadOnlyCreationAtRequester)
    }
}

/// Phase order follows cycle_projection.rs:62–80, including all non-probe
/// member calls before probe calls. Selection uses registration indices.
#[derive(Clone, Copy, Debug, Eq, Hash, Ord, PartialEq, PartialOrd)]
pub enum Phase {
    Entry,
    Candidate(u32),
    Fallback,
    ConceptEntry,
    Concept,
    Member { probe: bool, name: Name },
    Source,
}

impl Phase {
    /// A member probe carries through the member alias body. Other declaration
    /// source (including the root and creation) starts a Source edge.
    pub fn alias_body(self) -> Self {
        match self {
            Self::Member { probe: true, .. } => self,
            _ => Self::Source,
        }
    }
}

#[derive(Clone, Copy, Debug, Eq, Hash, Ord, PartialEq, PartialOrd)]
pub enum SourceRank {
    Application,
    Reference,
    Other,
}

/// Each request, including each element of a batch, has its own label.
/// The authored call position orders projected edges. Its bracket can be
/// the diagnostic anchor. Shared anchors order by rank, file and position.
#[derive(Clone, Copy, Debug, Eq, Hash, PartialEq)]
pub struct EdgeLabel {
    pub phase: Phase,
    pub rank: SourceRank,
    pub file: u32,
    pub line: u32,
    pub column: u32,
    pub call_index: u32,
    pub anchor: Site,
}

impl EdgeLabel {
    pub fn source_order(self) -> (SourceRank, u32, u32, u32) {
        (self.rank, self.file, self.line, self.column)
    }

    pub fn projected_order(self) -> (Phase, u32, u32, u32) {
        (self.phase, self.line, self.column, self.call_index)
    }
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum Cycle {
    Shared,
    ProjectedModule,
    ProjectedConcept,
}

impl Cycle {
    /// Inspect only edges internal to the stalled component.
    pub fn from_edges(edges: &[EdgeLabel], contains_concept: bool) -> Self {
        if edges.iter().any(|edge| edge.phase == Phase::Source) {
            Self::Shared
        } else if contains_concept {
            Self::ProjectedConcept
        } else {
            Self::ProjectedModule
        }
    }

    pub fn retires(self, key: AnyKey) -> bool {
        self == Self::Shared || key.retire_on_cycle()
    }
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum Lifetime {
    Stable,
    Run,
}

/// All families share this rule. Include every read, even ignored failures
/// and completed pending answers. Internal aborts cannot be published.
/// §2.8 narrows §2.4 to concept-containing projected cycles.
pub fn lifetime<'a>(
    failures: impl IntoIterator<Item = &'a Failure>,
    cycle: Option<Cycle>,
    reads: &[Lifetime],
) -> Lifetime {
    let limited = failures.into_iter().any(Failure::has_limit);
    if limited || cycle == Some(Cycle::ProjectedConcept) || reads.contains(&Lifetime::Run) {
        Lifetime::Run
    } else {
        Lifetime::Stable
    }
}

pub enum Request {
    Cold,
    Active,
    Completed,
}

impl Request {
    /// None bypasses depth checking entirely, unlike a zero-cost new key.
    pub fn charge(self, requester: &AnyKey, requested: &AnyKey) -> Option<u32> {
        match self {
            Self::Cold => Some(cost(requester, requested)),
            Self::Active | Self::Completed => None,
        }
    }
}

/// Cold edges only. A completed answer bypasses both charging and the limit
/// check. An active key keeps its first depth. The root starts at zero.
/// Entering a child via its concept or member carries the charge into the
/// body. Its own selection must not charge a second time. A direct source
/// Member already has a selected receiver, so its lookup is Completed.
/// Only the application-call route can enter Member → Selection cold.
///
/// Follow source_task.rs:228–255 for §2.8 syntax children. Probe, prefix,
/// replay and symbol are adapters. Their own requests cost zero. Charge
/// an ordinary or pattern reference, form or description at a new site.
///
/// Phase 0 verdict erratum P3-2 cites cycles_limits/completed_outcome_is_free
/// (oracle basis, depth 64). The cold pass/fail boundary was 59/60 and became
/// 107/108 after Shallow. No source-step conversion is promised. Recheck at
/// 4.18 under the December depth ruling. Declaration counters remain open
/// for Db::metrics() at 3.1 (Phase 0 P3-5).
pub fn cost(requester: &AnyKey, requested: &AnyKey) -> u32 {
    match requested {
        AnyKey::AliasBody(_) | AnyKey::Creation(_) | AnyKey::Concept(_) => 1,
        // A direct source member consumes an already selected receiver
        // (source_task.rs:989). A call enters a new child (member_task.rs:222).
        AnyKey::Member(_) => match requester {
            AnyKey::Value(v) if !matches!(v.mode, ValueMode::Expression { .. }) => 1,
            AnyKey::Check(c) if c.index == CheckIndex::SupportGuard => 1,
            _ => 0,
        },
        AnyKey::Selection(k) => match requester {
            AnyKey::Concept(c) if c.application == k.application => 0,
            AnyKey::Member(m) if m.receiver == k.application => 0,
            _ => 1,
        },
        AnyKey::Reference(k)
            if matches!(
                k.mode,
                ReferenceMode::Ordinary | ReferenceMode::Pattern | ReferenceMode::Form(_)
            ) =>
        {
            u32::from(requester.site() != Some(k.site))
        }
        AnyKey::Description(k) => u32::from(requester.site() != Some(k.site)),
        _ => 0,
    }
}
