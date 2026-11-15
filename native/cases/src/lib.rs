//! Neutral conformance cases (redesign plan §3.2-§3.3): the case model, observations,
//! their JSON form and the replay protocol (`json`), comparison (`compare`), execution
//! orders and order classes (`order`), the term rendering grammar (`render`,
//! specified in `RENDERING.md`) and its summary view (`summary`). Depends on std and `serde_json` only, so the frozen
//! oracle's replay binary and the main workspace's runner share one implementation.

pub mod compare;
pub mod json;
pub mod order;
pub mod render;
pub mod summary;

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Case {
    /// `(path, text)` of every registered document.
    pub documents: Vec<(String, String)>,
    pub session: SessionParams,
    /// Ordered, as recorded.
    pub script: Vec<Step>,
    pub order: OrderClass,
    pub provenance: Provenance,
    /// Required for `Authoritative` and `Reviewed` (checked when decoding).
    pub rule: Option<RuleId>,
    pub status: CaseStatus,
    /// False when the capturing session ended by panic (capture contract, §3.4).
    pub complete: bool,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct SessionParams {
    pub max_depth: u64,
    pub verify_deferred_composition: bool,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum SessionParam {
    MaxDepth(u64),
    VerifyDeferredComposition(bool),
}

/// A query site: file, line and column, plus the alias name when the site follows `=`.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct QueryRef {
    pub file: String,
    pub line: u32,
    pub column: u32,
    pub alias: Option<String>,
}

/// Empty, or a rendered environment (`RENDERING.md`, the `Context` form of `EnvRef`).
pub type EnvRef = Option<String>;

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Step {
    Query { query: QueryRef, environment: EnvRef, expected: Observed },
    /// `receiver` is the earlier script position whose result is the receiver.
    Apply { receiver: usize, query: QueryRef, environment: EnvRef, expected: Observed },
    SetParam(SessionParam),
}

impl Step {
    pub fn expected(&self) -> Option<&Observed> {
        match self {
            Step::Query { expected, .. } | Step::Apply { expected, .. } => Some(expected),
            Step::SetParam(_) => None,
        }
    }
}

/// `Unclassified` is a captured case before the replay computes its class (step 0.3).
/// An `OracleOrderDependent` case keeps the (order, pass) pairs that agreed with its
/// recorded outcome when it was classified; recorded order, cold, is always one.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum OrderClass {
    Unclassified,
    Independent,
    OracleOrderDependent { agreeing: order::Passes },
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Provenance {
    /// Source test file and name; `session` numbers the test's sessions from 0.
    Test { file: String, name: String, session: u32 },
    Authored,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct RuleId(pub String);

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum CaseStatus {
    Captured,
    Authoritative,
    Reviewed,
}

/// One observed result. `class` labels the result's identity within its session;
/// `equivalent_to` lists the classes of other results it is equivalent to
/// (`Store::equivalent` in the oracle). Both are labels only: comparison is invariant
/// under relabelling.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Observed {
    pub result: Rendered,
    pub class: u32,
    pub equivalent_to: Vec<u32>,
    pub dependent: bool,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Rendered {
    Term(String),
    Error(DiagnosticView),
    /// An authoritative expectation in the stated form of `RENDERING.md`: only what its
    /// rule states. Engines never produce it; `compare` matches it against an observation.
    Stated(String),
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct DiagnosticView {
    pub code: String,
    pub file: String,
    pub line: u32,
    pub column: u32,
    pub related: Vec<(String, u32, u32)>,
    /// Recorded, never compared (DR-8).
    pub message: String,
}

impl Case {
    /// The expected observations, one per `Query` or `Apply` step, in script order.
    pub fn expected(&self) -> Vec<Observed> {
        self.script.iter().filter_map(Step::expected).cloned().collect()
    }
}
