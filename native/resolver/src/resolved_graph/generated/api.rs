// GENERATED native Rust types + codec — do not edit.
#![allow(dead_code)]
use crate::cbor::{Cbor, DecodeError};

// The file's bounds, for a decode rooted at a type that is not a message:
// `cbor::try_decode_with(bytes, MAX_DEPTH, MAX_ENCODED_LEN)`.
pub const MAX_DEPTH: usize = 32;
pub const MAX_ENCODED_LEN: Option<usize> = None;

#[derive(Clone, Copy, Debug, PartialEq, Default, serde::Serialize, serde::Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum ResultState {
    #[default] Complete,
    Pending,
    Failed,
}
impl ResultState {
    pub fn wire(self) -> i64 { match self {
        Self::Complete => 0,
        Self::Pending => 1,
        Self::Failed => 2,
    } }
    pub fn from_wire(v: i64) -> Result<Self, DecodeError> { Ok(match v {
        0 => Self::Complete,
        1 => Self::Pending,
        2 => Self::Failed,
        _ => return Err(DecodeError::UnknownEnum { enum_name: "ResultState", value: v }),
    }) }
}

#[derive(Clone, Copy, Debug, PartialEq, Default, serde::Serialize, serde::Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum RootRole {
    #[default] World,
    Library,
}
impl RootRole {
    pub fn wire(self) -> i64 { match self {
        Self::World => 0,
        Self::Library => 1,
    } }
    pub fn from_wire(v: i64) -> Result<Self, DecodeError> { Ok(match v {
        0 => Self::World,
        1 => Self::Library,
        _ => return Err(DecodeError::UnknownEnum { enum_name: "RootRole", value: v }),
    }) }
}

#[derive(Clone, Copy, Debug, PartialEq, Default, serde::Serialize, serde::Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Severity {
    #[default] Error,
    Warning,
    Note,
}
impl Severity {
    pub fn wire(self) -> i64 { match self {
        Self::Error => 0,
        Self::Warning => 1,
        Self::Note => 2,
    } }
    pub fn from_wire(v: i64) -> Result<Self, DecodeError> { Ok(match v {
        0 => Self::Error,
        1 => Self::Warning,
        2 => Self::Note,
        _ => return Err(DecodeError::UnknownEnum { enum_name: "Severity", value: v }),
    }) }
}

#[derive(Clone, Copy, Debug, PartialEq, Default, serde::Serialize, serde::Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum NodeTag {
    #[default] Declaration,
    Binding,
    Sequence,
    TargetAttachment,
    Expression,
    CallArgument,
    Syntax,
    Requirement,
    Value,
    SymbolicInput,
    Pending,
    GenericDependency,
    Cause,
}
impl NodeTag {
    pub fn wire(self) -> i64 { match self {
        Self::Declaration => 0,
        Self::Binding => 1,
        Self::Sequence => 2,
        Self::TargetAttachment => 3,
        Self::Expression => 4,
        Self::CallArgument => 5,
        Self::Syntax => 6,
        Self::Requirement => 7,
        Self::Value => 8,
        Self::SymbolicInput => 9,
        Self::Pending => 10,
        Self::GenericDependency => 11,
        Self::Cause => 12,
    } }
    pub fn from_wire(v: i64) -> Result<Self, DecodeError> { Ok(match v {
        0 => Self::Declaration,
        1 => Self::Binding,
        2 => Self::Sequence,
        3 => Self::TargetAttachment,
        4 => Self::Expression,
        5 => Self::CallArgument,
        6 => Self::Syntax,
        7 => Self::Requirement,
        8 => Self::Value,
        9 => Self::SymbolicInput,
        10 => Self::Pending,
        11 => Self::GenericDependency,
        12 => Self::Cause,
        _ => return Err(DecodeError::UnknownEnum { enum_name: "NodeTag", value: v }),
    }) }
}

#[derive(Clone, Copy, Debug, PartialEq, Default, serde::Serialize, serde::Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum DeclarationView {
    #[default] Declaration,
    World,
    Resource,
    TypeView,
    Field,
    Callable,
    Concept,
}
impl DeclarationView {
    pub fn wire(self) -> i64 { match self {
        Self::Declaration => 0,
        Self::World => 1,
        Self::Resource => 2,
        Self::TypeView => 3,
        Self::Field => 4,
        Self::Callable => 5,
        Self::Concept => 6,
    } }
    pub fn from_wire(v: i64) -> Result<Self, DecodeError> { Ok(match v {
        0 => Self::Declaration,
        1 => Self::World,
        2 => Self::Resource,
        3 => Self::TypeView,
        4 => Self::Field,
        5 => Self::Callable,
        6 => Self::Concept,
        _ => return Err(DecodeError::UnknownEnum { enum_name: "DeclarationView", value: v }),
    }) }
}

#[derive(Clone, Copy, Debug, PartialEq, Default, serde::Serialize, serde::Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum ImplementationKind {
    #[default] Garns,
    Builtin,
    External,
}
impl ImplementationKind {
    pub fn wire(self) -> i64 { match self {
        Self::Garns => 0,
        Self::Builtin => 1,
        Self::External => 2,
    } }
    pub fn from_wire(v: i64) -> Result<Self, DecodeError> { Ok(match v {
        0 => Self::Garns,
        1 => Self::Builtin,
        2 => Self::External,
        _ => return Err(DecodeError::UnknownEnum { enum_name: "ImplementationKind", value: v }),
    }) }
}

#[derive(Clone, Copy, Debug, PartialEq, Default, serde::Serialize, serde::Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum SequenceKind {
    #[default] Items,
    Slice,
    Concat,
}
impl SequenceKind {
    pub fn wire(self) -> i64 { match self {
        Self::Items => 0,
        Self::Slice => 1,
        Self::Concat => 2,
    } }
    pub fn from_wire(v: i64) -> Result<Self, DecodeError> { Ok(match v {
        0 => Self::Items,
        1 => Self::Slice,
        2 => Self::Concat,
        _ => return Err(DecodeError::UnknownEnum { enum_name: "SequenceKind", value: v }),
    }) }
}

#[derive(Clone, Copy, Debug, PartialEq, Default, serde::Serialize, serde::Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum ExpressionView {
    #[default] Structural,
    Name,
    Call,
    ConceptApplication,
    Literal,
    ValidationInput,
}
impl ExpressionView {
    pub fn wire(self) -> i64 { match self {
        Self::Structural => 0,
        Self::Name => 1,
        Self::Call => 2,
        Self::ConceptApplication => 3,
        Self::Literal => 4,
        Self::ValidationInput => 5,
    } }
    pub fn from_wire(v: i64) -> Result<Self, DecodeError> { Ok(match v {
        0 => Self::Structural,
        1 => Self::Name,
        2 => Self::Call,
        3 => Self::ConceptApplication,
        4 => Self::Literal,
        5 => Self::ValidationInput,
        _ => return Err(DecodeError::UnknownEnum { enum_name: "ExpressionView", value: v }),
    }) }
}

#[derive(Clone, Copy, Debug, PartialEq, Default, serde::Serialize, serde::Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum SyntaxForm {
    #[default] Tree,
    Token,
}
impl SyntaxForm {
    pub fn wire(self) -> i64 { match self {
        Self::Tree => 0,
        Self::Token => 1,
    } }
    pub fn from_wire(v: i64) -> Result<Self, DecodeError> { Ok(match v {
        0 => Self::Tree,
        1 => Self::Token,
        _ => return Err(DecodeError::UnknownEnum { enum_name: "SyntaxForm", value: v }),
    }) }
}

#[derive(Clone, Copy, Debug, PartialEq, Default, serde::Serialize, serde::Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum RequirementRole {
    #[default] Family,
    Local,
}
impl RequirementRole {
    pub fn wire(self) -> i64 { match self {
        Self::Family => 0,
        Self::Local => 1,
    } }
    pub fn from_wire(v: i64) -> Result<Self, DecodeError> { Ok(match v {
        0 => Self::Family,
        1 => Self::Local,
        _ => return Err(DecodeError::UnknownEnum { enum_name: "RequirementRole", value: v }),
    }) }
}

#[derive(Clone, Copy, Debug, PartialEq, Default, serde::Serialize, serde::Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum ValueKind {
    #[default] Integer,
    Boolean,
    Text,
    ListValue,
}
impl ValueKind {
    pub fn wire(self) -> i64 { match self {
        Self::Integer => 0,
        Self::Boolean => 1,
        Self::Text => 2,
        Self::ListValue => 3,
    } }
    pub fn from_wire(v: i64) -> Result<Self, DecodeError> { Ok(match v {
        0 => Self::Integer,
        1 => Self::Boolean,
        2 => Self::Text,
        3 => Self::ListValue,
        _ => return Err(DecodeError::UnknownEnum { enum_name: "ValueKind", value: v }),
    }) }
}

#[derive(Clone, Copy, Debug, PartialEq, Default, serde::Serialize, serde::Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum ScalarValueKind {
    #[default] Integer,
    Boolean,
    Text,
}
impl ScalarValueKind {
    pub fn wire(self) -> i64 { match self {
        Self::Integer => 0,
        Self::Boolean => 1,
        Self::Text => 2,
    } }
    pub fn from_wire(v: i64) -> Result<Self, DecodeError> { Ok(match v {
        0 => Self::Integer,
        1 => Self::Boolean,
        2 => Self::Text,
        _ => return Err(DecodeError::UnknownEnum { enum_name: "ScalarValueKind", value: v }),
    }) }
}

#[derive(Clone, Copy, Debug, PartialEq, Default, serde::Serialize, serde::Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum SymbolicRole {
    #[default] Value,
    TypeRole,
    Module,
    Family,
    Pack,
}
impl SymbolicRole {
    pub fn wire(self) -> i64 { match self {
        Self::Value => 0,
        Self::TypeRole => 1,
        Self::Module => 2,
        Self::Family => 3,
        Self::Pack => 4,
    } }
    pub fn from_wire(v: i64) -> Result<Self, DecodeError> { Ok(match v {
        0 => Self::Value,
        1 => Self::TypeRole,
        2 => Self::Module,
        3 => Self::Family,
        4 => Self::Pack,
        _ => return Err(DecodeError::UnknownEnum { enum_name: "SymbolicRole", value: v }),
    }) }
}

#[derive(Clone, Copy, Debug, PartialEq, Default, serde::Serialize, serde::Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum PendingOperation {
    #[default] Application,
    Value,
    Expansion,
    Member,
    Index,
}
impl PendingOperation {
    pub fn wire(self) -> i64 { match self {
        Self::Application => 0,
        Self::Value => 1,
        Self::Expansion => 2,
        Self::Member => 3,
        Self::Index => 4,
    } }
    pub fn from_wire(v: i64) -> Result<Self, DecodeError> { Ok(match v {
        0 => Self::Application,
        1 => Self::Value,
        2 => Self::Expansion,
        3 => Self::Member,
        4 => Self::Index,
        _ => return Err(DecodeError::UnknownEnum { enum_name: "PendingOperation", value: v }),
    }) }
}

#[derive(Clone, Copy, Debug, PartialEq, Default, serde::Serialize, serde::Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum SegmentKind {
    #[default] Known,
    Expansion,
}
impl SegmentKind {
    pub fn wire(self) -> i64 { match self {
        Self::Known => 0,
        Self::Expansion => 1,
    } }
    pub fn from_wire(v: i64) -> Result<Self, DecodeError> { Ok(match v {
        0 => Self::Known,
        1 => Self::Expansion,
        _ => return Err(DecodeError::UnknownEnum { enum_name: "SegmentKind", value: v }),
    }) }
}

#[derive(Clone, Debug, PartialEq, Default, serde::Serialize, serde::Deserialize)]
#[serde(deny_unknown_fields)]
pub struct NodeRef {
    pub node_id: String,
}
impl NodeRef {
    pub const MAX_DEPTH: usize = 32;
    pub const MAX_ENCODED_LEN: Option<usize> = None;
    pub fn to_cbor(&self) -> Cbor {
        Cbor::Map(vec![
            (1, Cbor::Text(self.node_id.clone())),
        ])
    }
    pub fn from_cbor(c: &Cbor) -> Result<Self, DecodeError> {
        Ok(Self {
            node_id: c.try_get(1)?.try_text()?,
        })
    }
    pub fn decode(bytes: &[u8]) -> Result<Self, DecodeError> {
        Self::from_cbor(&crate::cbor::try_decode_with(bytes, Self::MAX_DEPTH, Self::MAX_ENCODED_LEN)?)
    }
}

#[derive(Clone, Debug, PartialEq, Default, serde::Serialize, serde::Deserialize)]
#[serde(deny_unknown_fields)]
pub struct SourceRecord {
    pub source_id: String,
    pub path: String,
}
impl SourceRecord {
    pub const MAX_DEPTH: usize = 32;
    pub const MAX_ENCODED_LEN: Option<usize> = None;
    pub fn to_cbor(&self) -> Cbor {
        Cbor::Map(vec![
            (1, Cbor::Text(self.source_id.clone())),
            (2, Cbor::Text(self.path.clone())),
        ])
    }
    pub fn from_cbor(c: &Cbor) -> Result<Self, DecodeError> {
        Ok(Self {
            source_id: c.try_get(1)?.try_text()?,
            path: c.try_get(2)?.try_text()?,
        })
    }
    pub fn decode(bytes: &[u8]) -> Result<Self, DecodeError> {
        Self::from_cbor(&crate::cbor::try_decode_with(bytes, Self::MAX_DEPTH, Self::MAX_ENCODED_LEN)?)
    }
}

#[derive(Clone, Debug, PartialEq, Default, serde::Serialize, serde::Deserialize)]
#[serde(deny_unknown_fields)]
pub struct OriginRecord {
    pub source_id: String,
    pub line: Option<i64>,
    pub column: Option<i64>,
    pub end_line: Option<i64>,
    pub end_column: Option<i64>,
}
impl OriginRecord {
    pub const MAX_DEPTH: usize = 32;
    pub const MAX_ENCODED_LEN: Option<usize> = None;
    pub fn to_cbor(&self) -> Cbor {
        Cbor::Map(vec![
            (1, Cbor::Text(self.source_id.clone())),
            (2, match &self.line { Some(v) => Cbor::Int(*v), None => Cbor::Null }),
            (3, match &self.column { Some(v) => Cbor::Int(*v), None => Cbor::Null }),
            (4, match &self.end_line { Some(v) => Cbor::Int(*v), None => Cbor::Null }),
            (5, match &self.end_column { Some(v) => Cbor::Int(*v), None => Cbor::Null }),
        ])
    }
    pub fn from_cbor(c: &Cbor) -> Result<Self, DecodeError> {
        Ok(Self {
            source_id: c.try_get(1)?.try_text()?,
            line: { let v = c.try_get(2)?; if v.is_null() { None } else { Some(v.try_int()?) } },
            column: { let v = c.try_get(3)?; if v.is_null() { None } else { Some(v.try_int()?) } },
            end_line: { let v = c.try_get(4)?; if v.is_null() { None } else { Some(v.try_int()?) } },
            end_column: { let v = c.try_get(5)?; if v.is_null() { None } else { Some(v.try_int()?) } },
        })
    }
    pub fn decode(bytes: &[u8]) -> Result<Self, DecodeError> {
        Self::from_cbor(&crate::cbor::try_decode_with(bytes, Self::MAX_DEPTH, Self::MAX_ENCODED_LEN)?)
    }
}

#[derive(Clone, Debug, PartialEq, Default, serde::Serialize, serde::Deserialize)]
#[serde(deny_unknown_fields)]
pub struct NamePath {
    pub components: Vec<String>,
}
impl NamePath {
    pub const MAX_DEPTH: usize = 32;
    pub const MAX_ENCODED_LEN: Option<usize> = None;
    pub fn to_cbor(&self) -> Cbor {
        Cbor::Map(vec![
            (1, Cbor::Array(self.components.iter().map(|x| Cbor::Text(x.clone())).collect())),
        ])
    }
    pub fn from_cbor(c: &Cbor) -> Result<Self, DecodeError> {
        Ok(Self {
            components: c.try_get(1)?.try_array()?.iter().map(|x| Ok(x.try_text()?)).collect::<Result<Vec<_>, DecodeError>>()?,
        })
    }
    pub fn decode(bytes: &[u8]) -> Result<Self, DecodeError> {
        Self::from_cbor(&crate::cbor::try_decode_with(bytes, Self::MAX_DEPTH, Self::MAX_ENCODED_LEN)?)
    }
}

#[derive(Clone, Debug, PartialEq, Default, serde::Serialize, serde::Deserialize)]
#[serde(deny_unknown_fields)]
pub struct RootOutcome {
    pub role: RootRole,
    pub selector: Vec<String>,
    pub state: ResultState,
    pub node: Option<NodeRef>,
    pub diagnostics: Vec<String>,
    pub generic_dependencies: Vec<NodeRef>,
}
impl RootOutcome {
    pub const MAX_DEPTH: usize = 32;
    pub const MAX_ENCODED_LEN: Option<usize> = None;
    pub fn to_cbor(&self) -> Cbor {
        Cbor::Map(vec![
            (1, Cbor::Int(self.role.wire())),
            (2, Cbor::Array(self.selector.iter().map(|x| Cbor::Text(x.clone())).collect())),
            (3, Cbor::Int(self.state.wire())),
            (4, match &self.node { Some(v) => v.to_cbor(), None => Cbor::Null }),
            (5, Cbor::Array(self.diagnostics.iter().map(|x| Cbor::Text(x.clone())).collect())),
            (6, Cbor::Array(self.generic_dependencies.iter().map(|x| x.to_cbor()).collect())),
        ])
    }
    pub fn from_cbor(c: &Cbor) -> Result<Self, DecodeError> {
        Ok(Self {
            role: RootRole::from_wire(c.try_get(1)?.try_int()?)?,
            selector: c.try_get(2)?.try_array()?.iter().map(|x| Ok(x.try_text()?)).collect::<Result<Vec<_>, DecodeError>>()?,
            state: ResultState::from_wire(c.try_get(3)?.try_int()?)?,
            node: { let v = c.try_get(4)?; if v.is_null() { None } else { Some(NodeRef::from_cbor(v)?) } },
            diagnostics: c.try_get(5)?.try_array()?.iter().map(|x| Ok(x.try_text()?)).collect::<Result<Vec<_>, DecodeError>>()?,
            generic_dependencies: c.try_get(6)?.try_array()?.iter().map(|x| NodeRef::from_cbor(x)).collect::<Result<Vec<_>, DecodeError>>()?,
        })
    }
    pub fn decode(bytes: &[u8]) -> Result<Self, DecodeError> {
        Self::from_cbor(&crate::cbor::try_decode_with(bytes, Self::MAX_DEPTH, Self::MAX_ENCODED_LEN)?)
    }
}

#[derive(Clone, Debug, PartialEq, Default, serde::Serialize, serde::Deserialize)]
#[serde(deny_unknown_fields)]
pub struct RelatedDiagnostic {
    pub message: String,
    pub origin: Option<OriginRecord>,
}
impl RelatedDiagnostic {
    pub const MAX_DEPTH: usize = 32;
    pub const MAX_ENCODED_LEN: Option<usize> = None;
    pub fn to_cbor(&self) -> Cbor {
        Cbor::Map(vec![
            (1, Cbor::Text(self.message.clone())),
            (2, match &self.origin { Some(v) => v.to_cbor(), None => Cbor::Null }),
        ])
    }
    pub fn from_cbor(c: &Cbor) -> Result<Self, DecodeError> {
        Ok(Self {
            message: c.try_get(1)?.try_text()?,
            origin: { let v = c.try_get(2)?; if v.is_null() { None } else { Some(OriginRecord::from_cbor(v)?) } },
        })
    }
    pub fn decode(bytes: &[u8]) -> Result<Self, DecodeError> {
        Self::from_cbor(&crate::cbor::try_decode_with(bytes, Self::MAX_DEPTH, Self::MAX_ENCODED_LEN)?)
    }
}

#[derive(Clone, Debug, PartialEq, Default, serde::Serialize, serde::Deserialize)]
#[serde(deny_unknown_fields)]
pub struct CandidateDiagnostic {
    pub label: String,
    pub rejection_kind: String,
    pub substitution_kind: Option<String>,
    pub reason: String,
    pub origin: Option<OriginRecord>,
    pub failure_origin: Option<OriginRecord>,
    pub notes: Vec<RelatedDiagnostic>,
}
impl CandidateDiagnostic {
    pub const MAX_DEPTH: usize = 32;
    pub const MAX_ENCODED_LEN: Option<usize> = None;
    pub fn to_cbor(&self) -> Cbor {
        Cbor::Map(vec![
            (1, Cbor::Text(self.label.clone())),
            (2, Cbor::Text(self.rejection_kind.clone())),
            (3, match &self.substitution_kind { Some(v) => Cbor::Text(v.clone()), None => Cbor::Null }),
            (4, Cbor::Text(self.reason.clone())),
            (5, match &self.origin { Some(v) => v.to_cbor(), None => Cbor::Null }),
            (6, match &self.failure_origin { Some(v) => v.to_cbor(), None => Cbor::Null }),
            (7, Cbor::Array(self.notes.iter().map(|x| x.to_cbor()).collect())),
        ])
    }
    pub fn from_cbor(c: &Cbor) -> Result<Self, DecodeError> {
        Ok(Self {
            label: c.try_get(1)?.try_text()?,
            rejection_kind: c.try_get(2)?.try_text()?,
            substitution_kind: { let v = c.try_get(3)?; if v.is_null() { None } else { Some(v.try_text()?) } },
            reason: c.try_get(4)?.try_text()?,
            origin: { let v = c.try_get(5)?; if v.is_null() { None } else { Some(OriginRecord::from_cbor(v)?) } },
            failure_origin: { let v = c.try_get(6)?; if v.is_null() { None } else { Some(OriginRecord::from_cbor(v)?) } },
            notes: c.try_get(7)?.try_array()?.iter().map(|x| RelatedDiagnostic::from_cbor(x)).collect::<Result<Vec<_>, DecodeError>>()?,
        })
    }
    pub fn decode(bytes: &[u8]) -> Result<Self, DecodeError> {
        Self::from_cbor(&crate::cbor::try_decode_with(bytes, Self::MAX_DEPTH, Self::MAX_ENCODED_LEN)?)
    }
}

#[derive(Clone, Debug, PartialEq, Default, serde::Serialize, serde::Deserialize)]
#[serde(deny_unknown_fields)]
pub struct DiagnosticRecord {
    pub diagnostic_id: String,
    pub severity: Severity,
    pub code: String,
    pub message: String,
    pub origin: Option<OriginRecord>,
    pub related: Vec<RelatedDiagnostic>,
    pub candidates: Vec<CandidateDiagnostic>,
    pub provenance: Option<NodeRef>,
}
impl DiagnosticRecord {
    pub const MAX_DEPTH: usize = 32;
    pub const MAX_ENCODED_LEN: Option<usize> = None;
    pub fn to_cbor(&self) -> Cbor {
        Cbor::Map(vec![
            (1, Cbor::Text(self.diagnostic_id.clone())),
            (2, Cbor::Int(self.severity.wire())),
            (3, Cbor::Text(self.code.clone())),
            (4, Cbor::Text(self.message.clone())),
            (5, match &self.origin { Some(v) => v.to_cbor(), None => Cbor::Null }),
            (6, Cbor::Array(self.related.iter().map(|x| x.to_cbor()).collect())),
            (7, Cbor::Array(self.candidates.iter().map(|x| x.to_cbor()).collect())),
            (8, match &self.provenance { Some(v) => v.to_cbor(), None => Cbor::Null }),
        ])
    }
    pub fn from_cbor(c: &Cbor) -> Result<Self, DecodeError> {
        Ok(Self {
            diagnostic_id: c.try_get(1)?.try_text()?,
            severity: Severity::from_wire(c.try_get(2)?.try_int()?)?,
            code: c.try_get(3)?.try_text()?,
            message: c.try_get(4)?.try_text()?,
            origin: { let v = c.try_get(5)?; if v.is_null() { None } else { Some(OriginRecord::from_cbor(v)?) } },
            related: c.try_get(6)?.try_array()?.iter().map(|x| RelatedDiagnostic::from_cbor(x)).collect::<Result<Vec<_>, DecodeError>>()?,
            candidates: c.try_get(7)?.try_array()?.iter().map(|x| CandidateDiagnostic::from_cbor(x)).collect::<Result<Vec<_>, DecodeError>>()?,
            provenance: { let v = c.try_get(8)?; if v.is_null() { None } else { Some(NodeRef::from_cbor(v)?) } },
        })
    }
    pub fn decode(bytes: &[u8]) -> Result<Self, DecodeError> {
        Self::from_cbor(&crate::cbor::try_decode_with(bytes, Self::MAX_DEPTH, Self::MAX_ENCODED_LEN)?)
    }
}

#[derive(Clone, Debug, PartialEq, Default, serde::Serialize, serde::Deserialize)]
#[serde(deny_unknown_fields)]
pub struct SequenceItems {
    pub items: Vec<NodeRef>,
}
impl SequenceItems {
    pub const MAX_DEPTH: usize = 32;
    pub const MAX_ENCODED_LEN: Option<usize> = None;
    pub fn to_cbor(&self) -> Cbor {
        Cbor::Map(vec![
            (1, Cbor::Array(self.items.iter().map(|x| x.to_cbor()).collect())),
        ])
    }
    pub fn from_cbor(c: &Cbor) -> Result<Self, DecodeError> {
        Ok(Self {
            items: c.try_get(1)?.try_array()?.iter().map(|x| NodeRef::from_cbor(x)).collect::<Result<Vec<_>, DecodeError>>()?,
        })
    }
    pub fn decode(bytes: &[u8]) -> Result<Self, DecodeError> {
        Self::from_cbor(&crate::cbor::try_decode_with(bytes, Self::MAX_DEPTH, Self::MAX_ENCODED_LEN)?)
    }
}

#[derive(Clone, Debug, PartialEq, Default, serde::Serialize, serde::Deserialize)]
#[serde(deny_unknown_fields)]
pub struct SequenceSlice {
    pub source: NodeRef,
    pub start: String,
}
impl SequenceSlice {
    pub const MAX_DEPTH: usize = 32;
    pub const MAX_ENCODED_LEN: Option<usize> = None;
    pub fn to_cbor(&self) -> Cbor {
        Cbor::Map(vec![
            (1, self.source.to_cbor()),
            (2, Cbor::Text(self.start.clone())),
        ])
    }
    pub fn from_cbor(c: &Cbor) -> Result<Self, DecodeError> {
        Ok(Self {
            source: NodeRef::from_cbor(c.try_get(1)?)?,
            start: c.try_get(2)?.try_text()?,
        })
    }
    pub fn decode(bytes: &[u8]) -> Result<Self, DecodeError> {
        Self::from_cbor(&crate::cbor::try_decode_with(bytes, Self::MAX_DEPTH, Self::MAX_ENCODED_LEN)?)
    }
}

#[derive(Clone, Debug, PartialEq, Default, serde::Serialize, serde::Deserialize)]
#[serde(deny_unknown_fields)]
pub struct SequenceConcat {
    pub parts: Vec<NodeRef>,
}
impl SequenceConcat {
    pub const MAX_DEPTH: usize = 32;
    pub const MAX_ENCODED_LEN: Option<usize> = None;
    pub fn to_cbor(&self) -> Cbor {
        Cbor::Map(vec![
            (1, Cbor::Array(self.parts.iter().map(|x| x.to_cbor()).collect())),
        ])
    }
    pub fn from_cbor(c: &Cbor) -> Result<Self, DecodeError> {
        Ok(Self {
            parts: c.try_get(1)?.try_array()?.iter().map(|x| NodeRef::from_cbor(x)).collect::<Result<Vec<_>, DecodeError>>()?,
        })
    }
    pub fn decode(bytes: &[u8]) -> Result<Self, DecodeError> {
        Self::from_cbor(&crate::cbor::try_decode_with(bytes, Self::MAX_DEPTH, Self::MAX_ENCODED_LEN)?)
    }
}

#[derive(Clone, Debug, PartialEq, Default, serde::Serialize, serde::Deserialize)]
#[serde(deny_unknown_fields)]
pub struct SequenceRecord {
    pub length: String,
    pub representation: SequenceKind,
    pub items: Option<SequenceItems>,
    pub slice: Option<SequenceSlice>,
    pub concat: Option<SequenceConcat>,
}
impl SequenceRecord {
    pub const MAX_DEPTH: usize = 32;
    pub const MAX_ENCODED_LEN: Option<usize> = None;
    pub fn to_cbor(&self) -> Cbor {
        Cbor::Map(vec![
            (1, Cbor::Text(self.length.clone())),
            (2, Cbor::Int(self.representation.wire())),
            (3, match &self.items { Some(v) => v.to_cbor(), None => Cbor::Null }),
            (4, match &self.slice { Some(v) => v.to_cbor(), None => Cbor::Null }),
            (5, match &self.concat { Some(v) => v.to_cbor(), None => Cbor::Null }),
        ])
    }
    pub fn from_cbor(c: &Cbor) -> Result<Self, DecodeError> {
        Ok(Self {
            length: c.try_get(1)?.try_text()?,
            representation: SequenceKind::from_wire(c.try_get(2)?.try_int()?)?,
            items: { let v = c.try_get(3)?; if v.is_null() { None } else { Some(SequenceItems::from_cbor(v)?) } },
            slice: { let v = c.try_get(4)?; if v.is_null() { None } else { Some(SequenceSlice::from_cbor(v)?) } },
            concat: { let v = c.try_get(5)?; if v.is_null() { None } else { Some(SequenceConcat::from_cbor(v)?) } },
        })
    }
    pub fn decode(bytes: &[u8]) -> Result<Self, DecodeError> {
        Self::from_cbor(&crate::cbor::try_decode_with(bytes, Self::MAX_DEPTH, Self::MAX_ENCODED_LEN)?)
    }
}

#[derive(Clone, Debug, PartialEq, Default, serde::Serialize, serde::Deserialize)]
#[serde(deny_unknown_fields)]
pub struct WorldDetails {
    pub declarations: NodeRef,
}
impl WorldDetails {
    pub const MAX_DEPTH: usize = 32;
    pub const MAX_ENCODED_LEN: Option<usize> = None;
    pub fn to_cbor(&self) -> Cbor {
        Cbor::Map(vec![
            (1, self.declarations.to_cbor()),
        ])
    }
    pub fn from_cbor(c: &Cbor) -> Result<Self, DecodeError> {
        Ok(Self {
            declarations: NodeRef::from_cbor(c.try_get(1)?)?,
        })
    }
    pub fn decode(bytes: &[u8]) -> Result<Self, DecodeError> {
        Self::from_cbor(&crate::cbor::try_decode_with(bytes, Self::MAX_DEPTH, Self::MAX_ENCODED_LEN)?)
    }
}

#[derive(Clone, Debug, PartialEq, Default, serde::Serialize, serde::Deserialize)]
#[serde(deny_unknown_fields)]
pub struct ResourceDetails {
    pub row_type: Option<NodeRef>,
    pub fields: NodeRef,
    pub identity_paths: Option<Vec<NamePath>>,
    pub constraints: NodeRef,
    pub target_name: Option<NodeRef>,
}
impl ResourceDetails {
    pub const MAX_DEPTH: usize = 32;
    pub const MAX_ENCODED_LEN: Option<usize> = None;
    pub fn to_cbor(&self) -> Cbor {
        Cbor::Map(vec![
            (1, match &self.row_type { Some(v) => v.to_cbor(), None => Cbor::Null }),
            (2, self.fields.to_cbor()),
            (3, match &self.identity_paths { Some(v) => Cbor::Array(v.iter().map(|x| x.to_cbor()).collect()), None => Cbor::Null }),
            (4, self.constraints.to_cbor()),
            (5, match &self.target_name { Some(v) => v.to_cbor(), None => Cbor::Null }),
        ])
    }
    pub fn from_cbor(c: &Cbor) -> Result<Self, DecodeError> {
        Ok(Self {
            row_type: { let v = c.try_get(1)?; if v.is_null() { None } else { Some(NodeRef::from_cbor(v)?) } },
            fields: NodeRef::from_cbor(c.try_get(2)?)?,
            identity_paths: { let v = c.try_get(3)?; if v.is_null() { None } else { Some(v.try_array()?.iter().map(|x| NamePath::from_cbor(x)).collect::<Result<Vec<_>, DecodeError>>()?) } },
            constraints: NodeRef::from_cbor(c.try_get(4)?)?,
            target_name: { let v = c.try_get(5)?; if v.is_null() { None } else { Some(NodeRef::from_cbor(v)?) } },
        })
    }
    pub fn decode(bytes: &[u8]) -> Result<Self, DecodeError> {
        Self::from_cbor(&crate::cbor::try_decode_with(bytes, Self::MAX_DEPTH, Self::MAX_ENCODED_LEN)?)
    }
}

#[derive(Clone, Debug, PartialEq, Default, serde::Serialize, serde::Deserialize)]
#[serde(deny_unknown_fields)]
pub struct TypeDetails {
    pub base_type: Option<NodeRef>,
    pub requires: NodeRef,
    pub fields: NodeRef,
}
impl TypeDetails {
    pub const MAX_DEPTH: usize = 32;
    pub const MAX_ENCODED_LEN: Option<usize> = None;
    pub fn to_cbor(&self) -> Cbor {
        Cbor::Map(vec![
            (1, match &self.base_type { Some(v) => v.to_cbor(), None => Cbor::Null }),
            (2, self.requires.to_cbor()),
            (3, self.fields.to_cbor()),
        ])
    }
    pub fn from_cbor(c: &Cbor) -> Result<Self, DecodeError> {
        Ok(Self {
            base_type: { let v = c.try_get(1)?; if v.is_null() { None } else { Some(NodeRef::from_cbor(v)?) } },
            requires: NodeRef::from_cbor(c.try_get(2)?)?,
            fields: NodeRef::from_cbor(c.try_get(3)?)?,
        })
    }
    pub fn decode(bytes: &[u8]) -> Result<Self, DecodeError> {
        Self::from_cbor(&crate::cbor::try_decode_with(bytes, Self::MAX_DEPTH, Self::MAX_ENCODED_LEN)?)
    }
}

#[derive(Clone, Debug, PartialEq, Default, serde::Serialize, serde::Deserialize)]
#[serde(deny_unknown_fields)]
pub struct FieldDetails {
    pub declared_type: NodeRef,
}
impl FieldDetails {
    pub const MAX_DEPTH: usize = 32;
    pub const MAX_ENCODED_LEN: Option<usize> = None;
    pub fn to_cbor(&self) -> Cbor {
        Cbor::Map(vec![
            (1, self.declared_type.to_cbor()),
        ])
    }
    pub fn from_cbor(c: &Cbor) -> Result<Self, DecodeError> {
        Ok(Self {
            declared_type: NodeRef::from_cbor(c.try_get(1)?)?,
        })
    }
    pub fn decode(bytes: &[u8]) -> Result<Self, DecodeError> {
        Self::from_cbor(&crate::cbor::try_decode_with(bytes, Self::MAX_DEPTH, Self::MAX_ENCODED_LEN)?)
    }
}

#[derive(Clone, Debug, PartialEq, Default, serde::Serialize, serde::Deserialize)]
#[serde(deny_unknown_fields)]
pub struct CallableDetails {
    pub parameters: NodeRef,
    pub body: Option<NodeRef>,
    pub implementation_kind: ImplementationKind,
}
impl CallableDetails {
    pub const MAX_DEPTH: usize = 32;
    pub const MAX_ENCODED_LEN: Option<usize> = None;
    pub fn to_cbor(&self) -> Cbor {
        Cbor::Map(vec![
            (1, self.parameters.to_cbor()),
            (2, match &self.body { Some(v) => v.to_cbor(), None => Cbor::Null }),
            (3, Cbor::Int(self.implementation_kind.wire())),
        ])
    }
    pub fn from_cbor(c: &Cbor) -> Result<Self, DecodeError> {
        Ok(Self {
            parameters: NodeRef::from_cbor(c.try_get(1)?)?,
            body: { let v = c.try_get(2)?; if v.is_null() { None } else { Some(NodeRef::from_cbor(v)?) } },
            implementation_kind: ImplementationKind::from_wire(c.try_get(3)?.try_int()?)?,
        })
    }
    pub fn decode(bytes: &[u8]) -> Result<Self, DecodeError> {
        Self::from_cbor(&crate::cbor::try_decode_with(bytes, Self::MAX_DEPTH, Self::MAX_ENCODED_LEN)?)
    }
}

#[derive(Clone, Debug, PartialEq, Default, serde::Serialize, serde::Deserialize)]
#[serde(deny_unknown_fields)]
pub struct ConceptDetails {
    pub condition: NodeRef,
}
impl ConceptDetails {
    pub const MAX_DEPTH: usize = 32;
    pub const MAX_ENCODED_LEN: Option<usize> = None;
    pub fn to_cbor(&self) -> Cbor {
        Cbor::Map(vec![
            (1, self.condition.to_cbor()),
        ])
    }
    pub fn from_cbor(c: &Cbor) -> Result<Self, DecodeError> {
        Ok(Self {
            condition: NodeRef::from_cbor(c.try_get(1)?)?,
        })
    }
    pub fn decode(bytes: &[u8]) -> Result<Self, DecodeError> {
        Self::from_cbor(&crate::cbor::try_decode_with(bytes, Self::MAX_DEPTH, Self::MAX_ENCODED_LEN)?)
    }
}

#[derive(Clone, Debug, PartialEq, Default, serde::Serialize, serde::Deserialize)]
#[serde(deny_unknown_fields)]
pub struct DeclarationRecord {
    pub view: DeclarationView,
    pub kind: String,
    pub name: String,
    pub path: Vec<String>,
    pub origin: Option<OriginRecord>,
    pub bindings: NodeRef,
    pub arguments: NodeRef,
    pub template_requirements: NodeRef,
    pub target_scopes: NodeRef,
    pub alias_target: Option<NodeRef>,
    pub constant_value: Option<NodeRef>,
    pub world: Option<WorldDetails>,
    pub resource: Option<ResourceDetails>,
    pub type_details: Option<TypeDetails>,
    pub field: Option<FieldDetails>,
    pub callable: Option<CallableDetails>,
    pub concept: Option<ConceptDetails>,
}
impl DeclarationRecord {
    pub const MAX_DEPTH: usize = 32;
    pub const MAX_ENCODED_LEN: Option<usize> = None;
    pub fn to_cbor(&self) -> Cbor {
        Cbor::Map(vec![
            (1, Cbor::Int(self.view.wire())),
            (2, Cbor::Text(self.kind.clone())),
            (3, Cbor::Text(self.name.clone())),
            (4, Cbor::Array(self.path.iter().map(|x| Cbor::Text(x.clone())).collect())),
            (5, match &self.origin { Some(v) => v.to_cbor(), None => Cbor::Null }),
            (6, self.bindings.to_cbor()),
            (7, self.arguments.to_cbor()),
            (8, self.template_requirements.to_cbor()),
            (9, self.target_scopes.to_cbor()),
            (10, match &self.alias_target { Some(v) => v.to_cbor(), None => Cbor::Null }),
            (11, match &self.constant_value { Some(v) => v.to_cbor(), None => Cbor::Null }),
            (12, match &self.world { Some(v) => v.to_cbor(), None => Cbor::Null }),
            (13, match &self.resource { Some(v) => v.to_cbor(), None => Cbor::Null }),
            (14, match &self.type_details { Some(v) => v.to_cbor(), None => Cbor::Null }),
            (15, match &self.field { Some(v) => v.to_cbor(), None => Cbor::Null }),
            (16, match &self.callable { Some(v) => v.to_cbor(), None => Cbor::Null }),
            (17, match &self.concept { Some(v) => v.to_cbor(), None => Cbor::Null }),
        ])
    }
    pub fn from_cbor(c: &Cbor) -> Result<Self, DecodeError> {
        Ok(Self {
            view: DeclarationView::from_wire(c.try_get(1)?.try_int()?)?,
            kind: c.try_get(2)?.try_text()?,
            name: c.try_get(3)?.try_text()?,
            path: c.try_get(4)?.try_array()?.iter().map(|x| Ok(x.try_text()?)).collect::<Result<Vec<_>, DecodeError>>()?,
            origin: { let v = c.try_get(5)?; if v.is_null() { None } else { Some(OriginRecord::from_cbor(v)?) } },
            bindings: NodeRef::from_cbor(c.try_get(6)?)?,
            arguments: NodeRef::from_cbor(c.try_get(7)?)?,
            template_requirements: NodeRef::from_cbor(c.try_get(8)?)?,
            target_scopes: NodeRef::from_cbor(c.try_get(9)?)?,
            alias_target: { let v = c.try_get(10)?; if v.is_null() { None } else { Some(NodeRef::from_cbor(v)?) } },
            constant_value: { let v = c.try_get(11)?; if v.is_null() { None } else { Some(NodeRef::from_cbor(v)?) } },
            world: { let v = c.try_get(12)?; if v.is_null() { None } else { Some(WorldDetails::from_cbor(v)?) } },
            resource: { let v = c.try_get(13)?; if v.is_null() { None } else { Some(ResourceDetails::from_cbor(v)?) } },
            type_details: { let v = c.try_get(14)?; if v.is_null() { None } else { Some(TypeDetails::from_cbor(v)?) } },
            field: { let v = c.try_get(15)?; if v.is_null() { None } else { Some(FieldDetails::from_cbor(v)?) } },
            callable: { let v = c.try_get(16)?; if v.is_null() { None } else { Some(CallableDetails::from_cbor(v)?) } },
            concept: { let v = c.try_get(17)?; if v.is_null() { None } else { Some(ConceptDetails::from_cbor(v)?) } },
        })
    }
    pub fn decode(bytes: &[u8]) -> Result<Self, DecodeError> {
        Self::from_cbor(&crate::cbor::try_decode_with(bytes, Self::MAX_DEPTH, Self::MAX_ENCODED_LEN)?)
    }
}

#[derive(Clone, Debug, PartialEq, Default, serde::Serialize, serde::Deserialize)]
#[serde(deny_unknown_fields)]
pub struct BindingRecord {
    pub formal: NodeRef,
    pub actual: NodeRef,
}
impl BindingRecord {
    pub const MAX_DEPTH: usize = 32;
    pub const MAX_ENCODED_LEN: Option<usize> = None;
    pub fn to_cbor(&self) -> Cbor {
        Cbor::Map(vec![
            (1, self.formal.to_cbor()),
            (2, self.actual.to_cbor()),
        ])
    }
    pub fn from_cbor(c: &Cbor) -> Result<Self, DecodeError> {
        Ok(Self {
            formal: NodeRef::from_cbor(c.try_get(1)?)?,
            actual: NodeRef::from_cbor(c.try_get(2)?)?,
        })
    }
    pub fn decode(bytes: &[u8]) -> Result<Self, DecodeError> {
        Self::from_cbor(&crate::cbor::try_decode_with(bytes, Self::MAX_DEPTH, Self::MAX_ENCODED_LEN)?)
    }
}

#[derive(Clone, Debug, PartialEq, Default, serde::Serialize, serde::Deserialize)]
#[serde(deny_unknown_fields)]
pub struct TargetAttachmentRecord {
    pub module: NodeRef,
    pub owner_path: Vec<String>,
    pub origin: Option<OriginRecord>,
}
impl TargetAttachmentRecord {
    pub const MAX_DEPTH: usize = 32;
    pub const MAX_ENCODED_LEN: Option<usize> = None;
    pub fn to_cbor(&self) -> Cbor {
        Cbor::Map(vec![
            (1, self.module.to_cbor()),
            (2, Cbor::Array(self.owner_path.iter().map(|x| Cbor::Text(x.clone())).collect())),
            (3, match &self.origin { Some(v) => v.to_cbor(), None => Cbor::Null }),
        ])
    }
    pub fn from_cbor(c: &Cbor) -> Result<Self, DecodeError> {
        Ok(Self {
            module: NodeRef::from_cbor(c.try_get(1)?)?,
            owner_path: c.try_get(2)?.try_array()?.iter().map(|x| Ok(x.try_text()?)).collect::<Result<Vec<_>, DecodeError>>()?,
            origin: { let v = c.try_get(3)?; if v.is_null() { None } else { Some(OriginRecord::from_cbor(v)?) } },
        })
    }
    pub fn decode(bytes: &[u8]) -> Result<Self, DecodeError> {
        Self::from_cbor(&crate::cbor::try_decode_with(bytes, Self::MAX_DEPTH, Self::MAX_ENCODED_LEN)?)
    }
}

#[derive(Clone, Debug, PartialEq, Default, serde::Serialize, serde::Deserialize)]
#[serde(deny_unknown_fields)]
pub struct NameExpressionDetails {
    pub referenced_declaration: NodeRef,
}
impl NameExpressionDetails {
    pub const MAX_DEPTH: usize = 32;
    pub const MAX_ENCODED_LEN: Option<usize> = None;
    pub fn to_cbor(&self) -> Cbor {
        Cbor::Map(vec![
            (1, self.referenced_declaration.to_cbor()),
        ])
    }
    pub fn from_cbor(c: &Cbor) -> Result<Self, DecodeError> {
        Ok(Self {
            referenced_declaration: NodeRef::from_cbor(c.try_get(1)?)?,
        })
    }
    pub fn decode(bytes: &[u8]) -> Result<Self, DecodeError> {
        Self::from_cbor(&crate::cbor::try_decode_with(bytes, Self::MAX_DEPTH, Self::MAX_ENCODED_LEN)?)
    }
}

#[derive(Clone, Debug, PartialEq, Default, serde::Serialize, serde::Deserialize)]
#[serde(deny_unknown_fields)]
pub struct CallExpressionDetails {
    pub callee: NodeRef,
    pub arguments: NodeRef,
}
impl CallExpressionDetails {
    pub const MAX_DEPTH: usize = 32;
    pub const MAX_ENCODED_LEN: Option<usize> = None;
    pub fn to_cbor(&self) -> Cbor {
        Cbor::Map(vec![
            (1, self.callee.to_cbor()),
            (2, self.arguments.to_cbor()),
        ])
    }
    pub fn from_cbor(c: &Cbor) -> Result<Self, DecodeError> {
        Ok(Self {
            callee: NodeRef::from_cbor(c.try_get(1)?)?,
            arguments: NodeRef::from_cbor(c.try_get(2)?)?,
        })
    }
    pub fn decode(bytes: &[u8]) -> Result<Self, DecodeError> {
        Self::from_cbor(&crate::cbor::try_decode_with(bytes, Self::MAX_DEPTH, Self::MAX_ENCODED_LEN)?)
    }
}

#[derive(Clone, Debug, PartialEq, Default, serde::Serialize, serde::Deserialize)]
#[serde(deny_unknown_fields)]
pub struct ConceptExpressionDetails {
    pub concept: NodeRef,
    pub arguments: NodeRef,
}
impl ConceptExpressionDetails {
    pub const MAX_DEPTH: usize = 32;
    pub const MAX_ENCODED_LEN: Option<usize> = None;
    pub fn to_cbor(&self) -> Cbor {
        Cbor::Map(vec![
            (1, self.concept.to_cbor()),
            (2, self.arguments.to_cbor()),
        ])
    }
    pub fn from_cbor(c: &Cbor) -> Result<Self, DecodeError> {
        Ok(Self {
            concept: NodeRef::from_cbor(c.try_get(1)?)?,
            arguments: NodeRef::from_cbor(c.try_get(2)?)?,
        })
    }
    pub fn decode(bytes: &[u8]) -> Result<Self, DecodeError> {
        Self::from_cbor(&crate::cbor::try_decode_with(bytes, Self::MAX_DEPTH, Self::MAX_ENCODED_LEN)?)
    }
}

#[derive(Clone, Debug, PartialEq, Default, serde::Serialize, serde::Deserialize)]
#[serde(deny_unknown_fields)]
pub struct LiteralExpressionDetails {
    pub value: NodeRef,
}
impl LiteralExpressionDetails {
    pub const MAX_DEPTH: usize = 32;
    pub const MAX_ENCODED_LEN: Option<usize> = None;
    pub fn to_cbor(&self) -> Cbor {
        Cbor::Map(vec![
            (1, self.value.to_cbor()),
        ])
    }
    pub fn from_cbor(c: &Cbor) -> Result<Self, DecodeError> {
        Ok(Self {
            value: NodeRef::from_cbor(c.try_get(1)?)?,
        })
    }
    pub fn decode(bytes: &[u8]) -> Result<Self, DecodeError> {
        Self::from_cbor(&crate::cbor::try_decode_with(bytes, Self::MAX_DEPTH, Self::MAX_ENCODED_LEN)?)
    }
}

#[derive(Clone, Debug, PartialEq, Default, serde::Serialize, serde::Deserialize)]
#[serde(deny_unknown_fields)]
pub struct ValidationExpressionDetails {
    pub validation_owner: NodeRef,
}
impl ValidationExpressionDetails {
    pub const MAX_DEPTH: usize = 32;
    pub const MAX_ENCODED_LEN: Option<usize> = None;
    pub fn to_cbor(&self) -> Cbor {
        Cbor::Map(vec![
            (1, self.validation_owner.to_cbor()),
        ])
    }
    pub fn from_cbor(c: &Cbor) -> Result<Self, DecodeError> {
        Ok(Self {
            validation_owner: NodeRef::from_cbor(c.try_get(1)?)?,
        })
    }
    pub fn decode(bytes: &[u8]) -> Result<Self, DecodeError> {
        Self::from_cbor(&crate::cbor::try_decode_with(bytes, Self::MAX_DEPTH, Self::MAX_ENCODED_LEN)?)
    }
}

#[derive(Clone, Debug, PartialEq, Default, serde::Serialize, serde::Deserialize)]
#[serde(deny_unknown_fields)]
pub struct ExpressionRecord {
    pub view: ExpressionView,
    pub syntax_kind: String,
    pub children: NodeRef,
    pub result_type: Option<NodeRef>,
    pub syntax: NodeRef,
    pub name_details: Option<NameExpressionDetails>,
    pub call: Option<CallExpressionDetails>,
    pub concept_application: Option<ConceptExpressionDetails>,
    pub literal: Option<LiteralExpressionDetails>,
    pub validation_input: Option<ValidationExpressionDetails>,
}
impl ExpressionRecord {
    pub const MAX_DEPTH: usize = 32;
    pub const MAX_ENCODED_LEN: Option<usize> = None;
    pub fn to_cbor(&self) -> Cbor {
        Cbor::Map(vec![
            (1, Cbor::Int(self.view.wire())),
            (2, Cbor::Text(self.syntax_kind.clone())),
            (3, self.children.to_cbor()),
            (4, match &self.result_type { Some(v) => v.to_cbor(), None => Cbor::Null }),
            (5, self.syntax.to_cbor()),
            (6, match &self.name_details { Some(v) => v.to_cbor(), None => Cbor::Null }),
            (7, match &self.call { Some(v) => v.to_cbor(), None => Cbor::Null }),
            (8, match &self.concept_application { Some(v) => v.to_cbor(), None => Cbor::Null }),
            (9, match &self.literal { Some(v) => v.to_cbor(), None => Cbor::Null }),
            (10, match &self.validation_input { Some(v) => v.to_cbor(), None => Cbor::Null }),
        ])
    }
    pub fn from_cbor(c: &Cbor) -> Result<Self, DecodeError> {
        Ok(Self {
            view: ExpressionView::from_wire(c.try_get(1)?.try_int()?)?,
            syntax_kind: c.try_get(2)?.try_text()?,
            children: NodeRef::from_cbor(c.try_get(3)?)?,
            result_type: { let v = c.try_get(4)?; if v.is_null() { None } else { Some(NodeRef::from_cbor(v)?) } },
            syntax: NodeRef::from_cbor(c.try_get(5)?)?,
            name_details: { let v = c.try_get(6)?; if v.is_null() { None } else { Some(NameExpressionDetails::from_cbor(v)?) } },
            call: { let v = c.try_get(7)?; if v.is_null() { None } else { Some(CallExpressionDetails::from_cbor(v)?) } },
            concept_application: { let v = c.try_get(8)?; if v.is_null() { None } else { Some(ConceptExpressionDetails::from_cbor(v)?) } },
            literal: { let v = c.try_get(9)?; if v.is_null() { None } else { Some(LiteralExpressionDetails::from_cbor(v)?) } },
            validation_input: { let v = c.try_get(10)?; if v.is_null() { None } else { Some(ValidationExpressionDetails::from_cbor(v)?) } },
        })
    }
    pub fn decode(bytes: &[u8]) -> Result<Self, DecodeError> {
        Self::from_cbor(&crate::cbor::try_decode_with(bytes, Self::MAX_DEPTH, Self::MAX_ENCODED_LEN)?)
    }
}

#[derive(Clone, Debug, PartialEq, Default, serde::Serialize, serde::Deserialize)]
#[serde(deny_unknown_fields)]
pub struct CallArgumentRecord {
    pub label: Option<String>,
    pub expression: NodeRef,
}
impl CallArgumentRecord {
    pub const MAX_DEPTH: usize = 32;
    pub const MAX_ENCODED_LEN: Option<usize> = None;
    pub fn to_cbor(&self) -> Cbor {
        Cbor::Map(vec![
            (1, match &self.label { Some(v) => Cbor::Text(v.clone()), None => Cbor::Null }),
            (2, self.expression.to_cbor()),
        ])
    }
    pub fn from_cbor(c: &Cbor) -> Result<Self, DecodeError> {
        Ok(Self {
            label: { let v = c.try_get(1)?; if v.is_null() { None } else { Some(v.try_text()?) } },
            expression: NodeRef::from_cbor(c.try_get(2)?)?,
        })
    }
    pub fn decode(bytes: &[u8]) -> Result<Self, DecodeError> {
        Self::from_cbor(&crate::cbor::try_decode_with(bytes, Self::MAX_DEPTH, Self::MAX_ENCODED_LEN)?)
    }
}

#[derive(Clone, Debug, PartialEq, Default, serde::Serialize, serde::Deserialize)]
#[serde(deny_unknown_fields)]
pub struct SyntaxRecord {
    pub form: SyntaxForm,
    pub kind: String,
    pub text: Option<String>,
    pub children: NodeRef,
    pub origin: Option<OriginRecord>,
}
impl SyntaxRecord {
    pub const MAX_DEPTH: usize = 32;
    pub const MAX_ENCODED_LEN: Option<usize> = None;
    pub fn to_cbor(&self) -> Cbor {
        Cbor::Map(vec![
            (1, Cbor::Int(self.form.wire())),
            (2, Cbor::Text(self.kind.clone())),
            (3, match &self.text { Some(v) => Cbor::Text(v.clone()), None => Cbor::Null }),
            (4, self.children.to_cbor()),
            (5, match &self.origin { Some(v) => v.to_cbor(), None => Cbor::Null }),
        ])
    }
    pub fn from_cbor(c: &Cbor) -> Result<Self, DecodeError> {
        Ok(Self {
            form: SyntaxForm::from_wire(c.try_get(1)?.try_int()?)?,
            kind: c.try_get(2)?.try_text()?,
            text: { let v = c.try_get(3)?; if v.is_null() { None } else { Some(v.try_text()?) } },
            children: NodeRef::from_cbor(c.try_get(4)?)?,
            origin: { let v = c.try_get(5)?; if v.is_null() { None } else { Some(OriginRecord::from_cbor(v)?) } },
        })
    }
    pub fn decode(bytes: &[u8]) -> Result<Self, DecodeError> {
        Self::from_cbor(&crate::cbor::try_decode_with(bytes, Self::MAX_DEPTH, Self::MAX_ENCODED_LEN)?)
    }
}

#[derive(Clone, Debug, PartialEq, Default, serde::Serialize, serde::Deserialize)]
#[serde(deny_unknown_fields)]
pub struct RequirementRecord {
    pub role: RequirementRole,
    pub expression: NodeRef,
    pub origin: Option<OriginRecord>,
}
impl RequirementRecord {
    pub const MAX_DEPTH: usize = 32;
    pub const MAX_ENCODED_LEN: Option<usize> = None;
    pub fn to_cbor(&self) -> Cbor {
        Cbor::Map(vec![
            (1, Cbor::Int(self.role.wire())),
            (2, self.expression.to_cbor()),
            (3, match &self.origin { Some(v) => v.to_cbor(), None => Cbor::Null }),
        ])
    }
    pub fn from_cbor(c: &Cbor) -> Result<Self, DecodeError> {
        Ok(Self {
            role: RequirementRole::from_wire(c.try_get(1)?.try_int()?)?,
            expression: NodeRef::from_cbor(c.try_get(2)?)?,
            origin: { let v = c.try_get(3)?; if v.is_null() { None } else { Some(OriginRecord::from_cbor(v)?) } },
        })
    }
    pub fn decode(bytes: &[u8]) -> Result<Self, DecodeError> {
        Self::from_cbor(&crate::cbor::try_decode_with(bytes, Self::MAX_DEPTH, Self::MAX_ENCODED_LEN)?)
    }
}

#[derive(Clone, Debug, PartialEq, Default, serde::Serialize, serde::Deserialize)]
#[serde(deny_unknown_fields)]
pub struct ValueTypeRecord {
    pub scalar_kind: ScalarValueKind,
    pub list_depth: String,
}
impl ValueTypeRecord {
    pub const MAX_DEPTH: usize = 32;
    pub const MAX_ENCODED_LEN: Option<usize> = None;
    pub fn to_cbor(&self) -> Cbor {
        Cbor::Map(vec![
            (1, Cbor::Int(self.scalar_kind.wire())),
            (2, Cbor::Text(self.list_depth.clone())),
        ])
    }
    pub fn from_cbor(c: &Cbor) -> Result<Self, DecodeError> {
        Ok(Self {
            scalar_kind: ScalarValueKind::from_wire(c.try_get(1)?.try_int()?)?,
            list_depth: c.try_get(2)?.try_text()?,
        })
    }
    pub fn decode(bytes: &[u8]) -> Result<Self, DecodeError> {
        Self::from_cbor(&crate::cbor::try_decode_with(bytes, Self::MAX_DEPTH, Self::MAX_ENCODED_LEN)?)
    }
}

#[derive(Clone, Debug, PartialEq, Default, serde::Serialize, serde::Deserialize)]
#[serde(deny_unknown_fields)]
pub struct ListValueDetails {
    pub element_type: ValueTypeRecord,
    pub items: NodeRef,
}
impl ListValueDetails {
    pub const MAX_DEPTH: usize = 32;
    pub const MAX_ENCODED_LEN: Option<usize> = None;
    pub fn to_cbor(&self) -> Cbor {
        Cbor::Map(vec![
            (1, self.element_type.to_cbor()),
            (2, self.items.to_cbor()),
        ])
    }
    pub fn from_cbor(c: &Cbor) -> Result<Self, DecodeError> {
        Ok(Self {
            element_type: ValueTypeRecord::from_cbor(c.try_get(1)?)?,
            items: NodeRef::from_cbor(c.try_get(2)?)?,
        })
    }
    pub fn decode(bytes: &[u8]) -> Result<Self, DecodeError> {
        Self::from_cbor(&crate::cbor::try_decode_with(bytes, Self::MAX_DEPTH, Self::MAX_ENCODED_LEN)?)
    }
}

#[derive(Clone, Debug, PartialEq, Default, serde::Serialize, serde::Deserialize)]
#[serde(deny_unknown_fields)]
pub struct ValueRecord {
    pub kind: ValueKind,
    pub integer_value: Option<String>,
    pub boolean_value: Option<bool>,
    pub text_value: Option<String>,
    pub list_value: Option<ListValueDetails>,
}
impl ValueRecord {
    pub const MAX_DEPTH: usize = 32;
    pub const MAX_ENCODED_LEN: Option<usize> = None;
    pub fn to_cbor(&self) -> Cbor {
        Cbor::Map(vec![
            (1, Cbor::Int(self.kind.wire())),
            (2, match &self.integer_value { Some(v) => Cbor::Text(v.clone()), None => Cbor::Null }),
            (3, match &self.boolean_value { Some(v) => Cbor::Bool(*v), None => Cbor::Null }),
            (4, match &self.text_value { Some(v) => Cbor::Text(v.clone()), None => Cbor::Null }),
            (5, match &self.list_value { Some(v) => v.to_cbor(), None => Cbor::Null }),
        ])
    }
    pub fn from_cbor(c: &Cbor) -> Result<Self, DecodeError> {
        Ok(Self {
            kind: ValueKind::from_wire(c.try_get(1)?.try_int()?)?,
            integer_value: { let v = c.try_get(2)?; if v.is_null() { None } else { Some(v.try_text()?) } },
            boolean_value: { let v = c.try_get(3)?; if v.is_null() { None } else { Some(v.try_bool()?) } },
            text_value: { let v = c.try_get(4)?; if v.is_null() { None } else { Some(v.try_text()?) } },
            list_value: { let v = c.try_get(5)?; if v.is_null() { None } else { Some(ListValueDetails::from_cbor(v)?) } },
        })
    }
    pub fn decode(bytes: &[u8]) -> Result<Self, DecodeError> {
        Self::from_cbor(&crate::cbor::try_decode_with(bytes, Self::MAX_DEPTH, Self::MAX_ENCODED_LEN)?)
    }
}

#[derive(Clone, Debug, PartialEq, Default, serde::Serialize, serde::Deserialize)]
#[serde(deny_unknown_fields)]
pub struct SymbolicInputRecord {
    pub formal: NodeRef,
    pub role: SymbolicRole,
    pub constraint: Option<NodeRef>,
    pub origin: Option<OriginRecord>,
}
impl SymbolicInputRecord {
    pub const MAX_DEPTH: usize = 32;
    pub const MAX_ENCODED_LEN: Option<usize> = None;
    pub fn to_cbor(&self) -> Cbor {
        Cbor::Map(vec![
            (1, self.formal.to_cbor()),
            (2, Cbor::Int(self.role.wire())),
            (3, match &self.constraint { Some(v) => v.to_cbor(), None => Cbor::Null }),
            (4, match &self.origin { Some(v) => v.to_cbor(), None => Cbor::Null }),
        ])
    }
    pub fn from_cbor(c: &Cbor) -> Result<Self, DecodeError> {
        Ok(Self {
            formal: NodeRef::from_cbor(c.try_get(1)?)?,
            role: SymbolicRole::from_wire(c.try_get(2)?.try_int()?)?,
            constraint: { let v = c.try_get(3)?; if v.is_null() { None } else { Some(NodeRef::from_cbor(v)?) } },
            origin: { let v = c.try_get(4)?; if v.is_null() { None } else { Some(OriginRecord::from_cbor(v)?) } },
        })
    }
    pub fn decode(bytes: &[u8]) -> Result<Self, DecodeError> {
        Self::from_cbor(&crate::cbor::try_decode_with(bytes, Self::MAX_DEPTH, Self::MAX_ENCODED_LEN)?)
    }
}

#[derive(Clone, Debug, PartialEq, Default, serde::Serialize, serde::Deserialize)]
#[serde(deny_unknown_fields)]
pub struct PendingSegment {
    pub kind: SegmentKind,
    pub items: Option<NodeRef>,
    pub expansion: Option<NodeRef>,
}
impl PendingSegment {
    pub const MAX_DEPTH: usize = 32;
    pub const MAX_ENCODED_LEN: Option<usize> = None;
    pub fn to_cbor(&self) -> Cbor {
        Cbor::Map(vec![
            (1, Cbor::Int(self.kind.wire())),
            (2, match &self.items { Some(v) => v.to_cbor(), None => Cbor::Null }),
            (3, match &self.expansion { Some(v) => v.to_cbor(), None => Cbor::Null }),
        ])
    }
    pub fn from_cbor(c: &Cbor) -> Result<Self, DecodeError> {
        Ok(Self {
            kind: SegmentKind::from_wire(c.try_get(1)?.try_int()?)?,
            items: { let v = c.try_get(2)?; if v.is_null() { None } else { Some(NodeRef::from_cbor(v)?) } },
            expansion: { let v = c.try_get(3)?; if v.is_null() { None } else { Some(NodeRef::from_cbor(v)?) } },
        })
    }
    pub fn decode(bytes: &[u8]) -> Result<Self, DecodeError> {
        Self::from_cbor(&crate::cbor::try_decode_with(bytes, Self::MAX_DEPTH, Self::MAX_ENCODED_LEN)?)
    }
}

#[derive(Clone, Debug, PartialEq, Default, serde::Serialize, serde::Deserialize)]
#[serde(deny_unknown_fields)]
pub struct PendingApplicationDetails {
    pub family: NodeRef,
    pub segments: Vec<PendingSegment>,
}
impl PendingApplicationDetails {
    pub const MAX_DEPTH: usize = 32;
    pub const MAX_ENCODED_LEN: Option<usize> = None;
    pub fn to_cbor(&self) -> Cbor {
        Cbor::Map(vec![
            (1, self.family.to_cbor()),
            (2, Cbor::Array(self.segments.iter().map(|x| x.to_cbor()).collect())),
        ])
    }
    pub fn from_cbor(c: &Cbor) -> Result<Self, DecodeError> {
        Ok(Self {
            family: NodeRef::from_cbor(c.try_get(1)?)?,
            segments: c.try_get(2)?.try_array()?.iter().map(|x| PendingSegment::from_cbor(x)).collect::<Result<Vec<_>, DecodeError>>()?,
        })
    }
    pub fn decode(bytes: &[u8]) -> Result<Self, DecodeError> {
        Self::from_cbor(&crate::cbor::try_decode_with(bytes, Self::MAX_DEPTH, Self::MAX_ENCODED_LEN)?)
    }
}

#[derive(Clone, Debug, PartialEq, Default, serde::Serialize, serde::Deserialize)]
#[serde(deny_unknown_fields)]
pub struct PendingEvaluationDetails {
    pub syntax: NodeRef,
    pub bindings: NodeRef,
}
impl PendingEvaluationDetails {
    pub const MAX_DEPTH: usize = 32;
    pub const MAX_ENCODED_LEN: Option<usize> = None;
    pub fn to_cbor(&self) -> Cbor {
        Cbor::Map(vec![
            (1, self.syntax.to_cbor()),
            (2, self.bindings.to_cbor()),
        ])
    }
    pub fn from_cbor(c: &Cbor) -> Result<Self, DecodeError> {
        Ok(Self {
            syntax: NodeRef::from_cbor(c.try_get(1)?)?,
            bindings: NodeRef::from_cbor(c.try_get(2)?)?,
        })
    }
    pub fn decode(bytes: &[u8]) -> Result<Self, DecodeError> {
        Self::from_cbor(&crate::cbor::try_decode_with(bytes, Self::MAX_DEPTH, Self::MAX_ENCODED_LEN)?)
    }
}

#[derive(Clone, Debug, PartialEq, Default, serde::Serialize, serde::Deserialize)]
#[serde(deny_unknown_fields)]
pub struct PendingMemberDetails {
    pub receiver: NodeRef,
    pub name: String,
}
impl PendingMemberDetails {
    pub const MAX_DEPTH: usize = 32;
    pub const MAX_ENCODED_LEN: Option<usize> = None;
    pub fn to_cbor(&self) -> Cbor {
        Cbor::Map(vec![
            (1, self.receiver.to_cbor()),
            (2, Cbor::Text(self.name.clone())),
        ])
    }
    pub fn from_cbor(c: &Cbor) -> Result<Self, DecodeError> {
        Ok(Self {
            receiver: NodeRef::from_cbor(c.try_get(1)?)?,
            name: c.try_get(2)?.try_text()?,
        })
    }
    pub fn decode(bytes: &[u8]) -> Result<Self, DecodeError> {
        Self::from_cbor(&crate::cbor::try_decode_with(bytes, Self::MAX_DEPTH, Self::MAX_ENCODED_LEN)?)
    }
}

#[derive(Clone, Debug, PartialEq, Default, serde::Serialize, serde::Deserialize)]
#[serde(deny_unknown_fields)]
pub struct PendingIndexDetails {
    pub receiver: NodeRef,
    pub index: NodeRef,
}
impl PendingIndexDetails {
    pub const MAX_DEPTH: usize = 32;
    pub const MAX_ENCODED_LEN: Option<usize> = None;
    pub fn to_cbor(&self) -> Cbor {
        Cbor::Map(vec![
            (1, self.receiver.to_cbor()),
            (2, self.index.to_cbor()),
        ])
    }
    pub fn from_cbor(c: &Cbor) -> Result<Self, DecodeError> {
        Ok(Self {
            receiver: NodeRef::from_cbor(c.try_get(1)?)?,
            index: NodeRef::from_cbor(c.try_get(2)?)?,
        })
    }
    pub fn decode(bytes: &[u8]) -> Result<Self, DecodeError> {
        Self::from_cbor(&crate::cbor::try_decode_with(bytes, Self::MAX_DEPTH, Self::MAX_ENCODED_LEN)?)
    }
}

#[derive(Clone, Debug, PartialEq, Default, serde::Serialize, serde::Deserialize)]
#[serde(deny_unknown_fields)]
pub struct PendingRecord {
    pub operation: PendingOperation,
    pub symbolic_inputs: NodeRef,
    pub origin: Option<OriginRecord>,
    pub application: Option<PendingApplicationDetails>,
    pub evaluation: Option<PendingEvaluationDetails>,
    pub member: Option<PendingMemberDetails>,
    pub index: Option<PendingIndexDetails>,
}
impl PendingRecord {
    pub const MAX_DEPTH: usize = 32;
    pub const MAX_ENCODED_LEN: Option<usize> = None;
    pub fn to_cbor(&self) -> Cbor {
        Cbor::Map(vec![
            (1, Cbor::Int(self.operation.wire())),
            (2, self.symbolic_inputs.to_cbor()),
            (3, match &self.origin { Some(v) => v.to_cbor(), None => Cbor::Null }),
            (4, match &self.application { Some(v) => v.to_cbor(), None => Cbor::Null }),
            (5, match &self.evaluation { Some(v) => v.to_cbor(), None => Cbor::Null }),
            (6, match &self.member { Some(v) => v.to_cbor(), None => Cbor::Null }),
            (7, match &self.index { Some(v) => v.to_cbor(), None => Cbor::Null }),
        ])
    }
    pub fn from_cbor(c: &Cbor) -> Result<Self, DecodeError> {
        Ok(Self {
            operation: PendingOperation::from_wire(c.try_get(1)?.try_int()?)?,
            symbolic_inputs: NodeRef::from_cbor(c.try_get(2)?)?,
            origin: { let v = c.try_get(3)?; if v.is_null() { None } else { Some(OriginRecord::from_cbor(v)?) } },
            application: { let v = c.try_get(4)?; if v.is_null() { None } else { Some(PendingApplicationDetails::from_cbor(v)?) } },
            evaluation: { let v = c.try_get(5)?; if v.is_null() { None } else { Some(PendingEvaluationDetails::from_cbor(v)?) } },
            member: { let v = c.try_get(6)?; if v.is_null() { None } else { Some(PendingMemberDetails::from_cbor(v)?) } },
            index: { let v = c.try_get(7)?; if v.is_null() { None } else { Some(PendingIndexDetails::from_cbor(v)?) } },
        })
    }
    pub fn decode(bytes: &[u8]) -> Result<Self, DecodeError> {
        Self::from_cbor(&crate::cbor::try_decode_with(bytes, Self::MAX_DEPTH, Self::MAX_ENCODED_LEN)?)
    }
}

#[derive(Clone, Debug, PartialEq, Default, serde::Serialize, serde::Deserialize)]
#[serde(deny_unknown_fields)]
pub struct GenericDependencyRecord {
    pub pending: NodeRef,
    pub symbolic_inputs: NodeRef,
    pub dependents: NodeRef,
    pub origin: Option<OriginRecord>,
    pub causes: NodeRef,
}
impl GenericDependencyRecord {
    pub const MAX_DEPTH: usize = 32;
    pub const MAX_ENCODED_LEN: Option<usize> = None;
    pub fn to_cbor(&self) -> Cbor {
        Cbor::Map(vec![
            (1, self.pending.to_cbor()),
            (2, self.symbolic_inputs.to_cbor()),
            (3, self.dependents.to_cbor()),
            (4, match &self.origin { Some(v) => v.to_cbor(), None => Cbor::Null }),
            (5, self.causes.to_cbor()),
        ])
    }
    pub fn from_cbor(c: &Cbor) -> Result<Self, DecodeError> {
        Ok(Self {
            pending: NodeRef::from_cbor(c.try_get(1)?)?,
            symbolic_inputs: NodeRef::from_cbor(c.try_get(2)?)?,
            dependents: NodeRef::from_cbor(c.try_get(3)?)?,
            origin: { let v = c.try_get(4)?; if v.is_null() { None } else { Some(OriginRecord::from_cbor(v)?) } },
            causes: NodeRef::from_cbor(c.try_get(5)?)?,
        })
    }
    pub fn decode(bytes: &[u8]) -> Result<Self, DecodeError> {
        Self::from_cbor(&crate::cbor::try_decode_with(bytes, Self::MAX_DEPTH, Self::MAX_ENCODED_LEN)?)
    }
}

#[derive(Clone, Debug, PartialEq, Default, serde::Serialize, serde::Deserialize)]
#[serde(deny_unknown_fields)]
pub struct CauseRecord {
    pub kind: String,
    pub label: String,
    pub origin: Option<OriginRecord>,
    pub causes: NodeRef,
}
impl CauseRecord {
    pub const MAX_DEPTH: usize = 32;
    pub const MAX_ENCODED_LEN: Option<usize> = None;
    pub fn to_cbor(&self) -> Cbor {
        Cbor::Map(vec![
            (1, Cbor::Text(self.kind.clone())),
            (2, Cbor::Text(self.label.clone())),
            (3, match &self.origin { Some(v) => v.to_cbor(), None => Cbor::Null }),
            (4, self.causes.to_cbor()),
        ])
    }
    pub fn from_cbor(c: &Cbor) -> Result<Self, DecodeError> {
        Ok(Self {
            kind: c.try_get(1)?.try_text()?,
            label: c.try_get(2)?.try_text()?,
            origin: { let v = c.try_get(3)?; if v.is_null() { None } else { Some(OriginRecord::from_cbor(v)?) } },
            causes: NodeRef::from_cbor(c.try_get(4)?)?,
        })
    }
    pub fn decode(bytes: &[u8]) -> Result<Self, DecodeError> {
        Self::from_cbor(&crate::cbor::try_decode_with(bytes, Self::MAX_DEPTH, Self::MAX_ENCODED_LEN)?)
    }
}

#[derive(Clone, Debug, PartialEq, Default, serde::Serialize, serde::Deserialize)]
#[serde(deny_unknown_fields)]
pub struct NodeRecord {
    pub tag: NodeTag,
    pub declaration: Option<DeclarationRecord>,
    pub binding: Option<BindingRecord>,
    pub sequence: Option<SequenceRecord>,
    pub target_attachment: Option<TargetAttachmentRecord>,
    pub expression: Option<ExpressionRecord>,
    pub call_argument: Option<CallArgumentRecord>,
    pub syntax: Option<SyntaxRecord>,
    pub requirement: Option<RequirementRecord>,
    pub value: Option<ValueRecord>,
    pub symbolic_input: Option<SymbolicInputRecord>,
    pub pending: Option<PendingRecord>,
    pub generic_dependency: Option<GenericDependencyRecord>,
    pub cause: Option<CauseRecord>,
}
impl NodeRecord {
    pub const MAX_DEPTH: usize = 32;
    pub const MAX_ENCODED_LEN: Option<usize> = None;
    pub fn to_cbor(&self) -> Cbor {
        Cbor::Map(vec![
            (1, Cbor::Int(self.tag.wire())),
            (2, match &self.declaration { Some(v) => v.to_cbor(), None => Cbor::Null }),
            (3, match &self.binding { Some(v) => v.to_cbor(), None => Cbor::Null }),
            (4, match &self.sequence { Some(v) => v.to_cbor(), None => Cbor::Null }),
            (5, match &self.target_attachment { Some(v) => v.to_cbor(), None => Cbor::Null }),
            (6, match &self.expression { Some(v) => v.to_cbor(), None => Cbor::Null }),
            (7, match &self.call_argument { Some(v) => v.to_cbor(), None => Cbor::Null }),
            (8, match &self.syntax { Some(v) => v.to_cbor(), None => Cbor::Null }),
            (9, match &self.requirement { Some(v) => v.to_cbor(), None => Cbor::Null }),
            (10, match &self.value { Some(v) => v.to_cbor(), None => Cbor::Null }),
            (11, match &self.symbolic_input { Some(v) => v.to_cbor(), None => Cbor::Null }),
            (12, match &self.pending { Some(v) => v.to_cbor(), None => Cbor::Null }),
            (13, match &self.generic_dependency { Some(v) => v.to_cbor(), None => Cbor::Null }),
            (14, match &self.cause { Some(v) => v.to_cbor(), None => Cbor::Null }),
        ])
    }
    pub fn from_cbor(c: &Cbor) -> Result<Self, DecodeError> {
        Ok(Self {
            tag: NodeTag::from_wire(c.try_get(1)?.try_int()?)?,
            declaration: { let v = c.try_get(2)?; if v.is_null() { None } else { Some(DeclarationRecord::from_cbor(v)?) } },
            binding: { let v = c.try_get(3)?; if v.is_null() { None } else { Some(BindingRecord::from_cbor(v)?) } },
            sequence: { let v = c.try_get(4)?; if v.is_null() { None } else { Some(SequenceRecord::from_cbor(v)?) } },
            target_attachment: { let v = c.try_get(5)?; if v.is_null() { None } else { Some(TargetAttachmentRecord::from_cbor(v)?) } },
            expression: { let v = c.try_get(6)?; if v.is_null() { None } else { Some(ExpressionRecord::from_cbor(v)?) } },
            call_argument: { let v = c.try_get(7)?; if v.is_null() { None } else { Some(CallArgumentRecord::from_cbor(v)?) } },
            syntax: { let v = c.try_get(8)?; if v.is_null() { None } else { Some(SyntaxRecord::from_cbor(v)?) } },
            requirement: { let v = c.try_get(9)?; if v.is_null() { None } else { Some(RequirementRecord::from_cbor(v)?) } },
            value: { let v = c.try_get(10)?; if v.is_null() { None } else { Some(ValueRecord::from_cbor(v)?) } },
            symbolic_input: { let v = c.try_get(11)?; if v.is_null() { None } else { Some(SymbolicInputRecord::from_cbor(v)?) } },
            pending: { let v = c.try_get(12)?; if v.is_null() { None } else { Some(PendingRecord::from_cbor(v)?) } },
            generic_dependency: { let v = c.try_get(13)?; if v.is_null() { None } else { Some(GenericDependencyRecord::from_cbor(v)?) } },
            cause: { let v = c.try_get(14)?; if v.is_null() { None } else { Some(CauseRecord::from_cbor(v)?) } },
        })
    }
    pub fn decode(bytes: &[u8]) -> Result<Self, DecodeError> {
        Self::from_cbor(&crate::cbor::try_decode_with(bytes, Self::MAX_DEPTH, Self::MAX_ENCODED_LEN)?)
    }
}

#[derive(Clone, Debug, PartialEq, Default, serde::Serialize, serde::Deserialize)]
#[serde(deny_unknown_fields)]
pub struct GraphDocument {
    pub format: String,
    pub version: i64,
    pub state: ResultState,
    pub sources: Vec<SourceRecord>,
    pub roots: Vec<RootOutcome>,
    pub nodes: std::collections::BTreeMap<String, NodeRecord>,
    pub diagnostics: Vec<DiagnosticRecord>,
    pub generic_dependencies: Vec<NodeRef>,
}
impl GraphDocument {
    pub const MAX_DEPTH: usize = 32;
    pub const MAX_ENCODED_LEN: Option<usize> = None;
    pub fn to_cbor(&self) -> Cbor {
        Cbor::Map(vec![
            (1, Cbor::Text(self.format.clone())),
            (2, Cbor::Int(self.version)),
            (3, Cbor::Int(self.state.wire())),
            (4, Cbor::Array(self.sources.iter().map(|x| x.to_cbor()).collect())),
            (5, Cbor::Array(self.roots.iter().map(|x| x.to_cbor()).collect())),
            (6, Cbor::Array(self.nodes.iter().map(|(k, v)| Cbor::Map(vec![(1, Cbor::Text(k.clone())), (2, v.to_cbor())])).collect())),
            (7, Cbor::Array(self.diagnostics.iter().map(|x| x.to_cbor()).collect())),
            (8, Cbor::Array(self.generic_dependencies.iter().map(|x| x.to_cbor()).collect())),
        ])
    }
    pub fn from_cbor(c: &Cbor) -> Result<Self, DecodeError> {
        Ok(Self {
            format: c.try_get(1)?.try_text()?,
            version: c.try_get(2)?.try_int()?,
            state: ResultState::from_wire(c.try_get(3)?.try_int()?)?,
            sources: c.try_get(4)?.try_array()?.iter().map(|x| SourceRecord::from_cbor(x)).collect::<Result<Vec<_>, DecodeError>>()?,
            roots: c.try_get(5)?.try_array()?.iter().map(|x| RootOutcome::from_cbor(x)).collect::<Result<Vec<_>, DecodeError>>()?,
            nodes: { let mut m = std::collections::BTreeMap::new(); for e in c.try_get(6)?.try_array()? { let ek = e.try_get(1)?; let ev = e.try_get(2)?; let k = ek.try_text()?; if m.contains_key(&k) { return Err(DecodeError::DuplicateMapKey(k.into())); } m.insert(k, NodeRecord::from_cbor(ev)?); } m },
            diagnostics: c.try_get(7)?.try_array()?.iter().map(|x| DiagnosticRecord::from_cbor(x)).collect::<Result<Vec<_>, DecodeError>>()?,
            generic_dependencies: c.try_get(8)?.try_array()?.iter().map(|x| NodeRef::from_cbor(x)).collect::<Result<Vec<_>, DecodeError>>()?,
        })
    }
    pub fn decode(bytes: &[u8]) -> Result<Self, DecodeError> {
        Self::from_cbor(&crate::cbor::try_decode_with(bytes, Self::MAX_DEPTH, Self::MAX_ENCODED_LEN)?)
    }
}
