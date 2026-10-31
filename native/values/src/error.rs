//! Evaluation failures and their causal evidence.

use std::collections::BTreeSet;

use garns_syntax::Span;

/// Where a failure was found: the reference's span dictionary (character offsets, and
/// 1-based lines and columns).
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct Origin {
    pub start: usize,
    pub end: usize,
    pub line: usize,
    pub column: usize,
    pub end_line: usize,
    pub end_column: usize,
}

impl From<Span> for Origin {
    fn from(span: Span) -> Self {
        Self {
            start: span.start.offset,
            end: span.end.offset,
            line: span.start.line,
            column: span.start.column,
            end_line: span.end.line,
            end_column: span.end.column,
        }
    }
}

/// Failure classes. The first five are the reference's `EvaluationErrorCode`; the rest
/// are H6 constant-indexing failures, reported with the codes runtime indexing uses.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub enum ErrorCode {
    InvalidValue,
    OperandType,
    Unsupported,
    /// A still-unbound parameter: the expression is pending, not wrong.
    Dependent,
    /// Nonconstant data.
    Runtime,
    /// H6: a constant index that is not an Integer.
    IndexType,
    /// H6: `xs[]` on a constant list.
    IndexEmpty,
    /// H6: more than one index, `xs[0, 1]`.
    Arity,
    /// H6: an expansion `xs[Args...]` inside a constant index bracket.
    PackExpansionContext,
}

impl ErrorCode {
    /// The reference's code value (`EvaluationErrorCode.X.value`), for the first five.
    pub fn name(self) -> &'static str {
        match self {
            Self::InvalidValue => "invalid_value",
            Self::OperandType => "operand_type",
            Self::Unsupported => "unsupported",
            Self::Dependent => "dependent",
            Self::Runtime => "runtime",
            Self::IndexType => "index_type",
            Self::IndexEmpty => "index_empty",
            Self::Arity => "arity",
            Self::PackExpansionContext => "pack_expansion_context",
        }
    }

    /// The diagnostic code a resolver reports for this failure (the reference adapter
    /// reports `'E_CONSTANT_' + code.value.upper()`).
    pub fn diagnostic(self) -> &'static str {
        match self {
            Self::InvalidValue => "E_CONSTANT_INVALID_VALUE",
            Self::OperandType => "E_CONSTANT_OPERAND_TYPE",
            Self::Unsupported => "E_CONSTANT_UNSUPPORTED",
            Self::Dependent => "E_CONSTANT_DEPENDENT",
            Self::Runtime => "E_CONSTANT_RUNTIME",
            Self::IndexType => "E_INDEX_TYPE",
            Self::IndexEmpty => "E_INDEX_EMPTY",
            Self::Arity => "E_ARITY",
            Self::PackExpansionContext => "E_PACK_EXPANSION_CONTEXT",
        }
    }

    /// The code for a [`ErrorCode::name`].
    pub fn from_name(name: &str) -> Option<Self> {
        Some(match name {
            "invalid_value" => Self::InvalidValue,
            "operand_type" => Self::OperandType,
            "unsupported" => Self::Unsupported,
            "dependent" => Self::Dependent,
            "runtime" => Self::Runtime,
            "index_type" => Self::IndexType,
            "index_empty" => Self::IndexEmpty,
            "arity" => Self::Arity,
            "pack_expansion_context" => Self::PackExpansionContext,
            _ => return None,
        })
    }
}

/// Causal evidence: the host's substitution tokens a result or failure depends on.
/// Sorted, so anything built from it is deterministic (R5).
#[derive(Clone, Debug, Default, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct Dependence(BTreeSet<u32>);

impl Dependence {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn insert(&mut self, token: u32) {
        self.0.insert(token);
    }

    /// Union in place: O(|other| log |self|).
    pub fn extend(&mut self, other: &Dependence) {
        self.0.extend(other.0.iter().copied());
    }

    pub fn contains(&self, token: u32) -> bool {
        self.0.contains(&token)
    }

    pub fn is_empty(&self) -> bool {
        self.0.is_empty()
    }

    pub fn len(&self) -> usize {
        self.0.len()
    }

    pub fn iter(&self) -> impl Iterator<Item = u32> + '_ {
        self.0.iter().copied()
    }
}

impl FromIterator<u32> for Dependence {
    fn from_iter<I: IntoIterator<Item = u32>>(tokens: I) -> Self {
        Self(tokens.into_iter().collect())
    }
}

/// An evaluation failure.
///
/// `origin` and `dependent` are filled by the innermost evaluation frame that sees
/// the failure without them, as in the reference. A failure raised while validating
/// independent subtrees can escape without them; that is the reference's behavior too,
/// and `None` evidence is distinct from empty evidence for [`crate::Host::can_defer`].
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct EvalError {
    pub code: ErrorCode,
    pub message: String,
    pub origin: Option<Origin>,
    pub dependent: Option<Dependence>,
    /// An opaque host token carried unchanged (the reference adapter chains a
    /// substitution failure as the error's `__cause__`). The evaluator never sets it.
    pub cause: Option<u32>,
    /// Optional host proof identity. Joins belong to the host's interned DAG.
    pub proof: Option<u32>,
}

impl EvalError {
    pub fn new(code: ErrorCode, message: impl Into<String>) -> Self {
        Self {
            code,
            message: message.into(),
            origin: None,
            dependent: None,
            cause: None,
            proof: None,
        }
    }

    pub fn with_dependent(mut self, dependent: Dependence) -> Self {
        self.dependent = Some(dependent);
        self
    }

    pub fn with_origin(mut self, origin: Option<Origin>) -> Self {
        self.origin = origin;
        self
    }
    pub fn with_proof(mut self, proof: Option<u32>) -> Self {
        self.proof = proof;
        self
    }

    /// Whether the failure means "pending".
    pub fn is_dependent(&self) -> bool {
        self.code == ErrorCode::Dependent
    }
}

impl std::fmt::Display for EvalError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "{}: {}", self.code.diagnostic(), self.message)
    }
}

impl std::error::Error for EvalError {}
