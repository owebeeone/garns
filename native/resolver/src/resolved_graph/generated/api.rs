// GENERATED native Rust types + codec — do not edit.
#![allow(dead_code, clippy::redundant_closure, clippy::needless_question_mark, clippy::collapsible_if)]
extern crate alloc;
#[allow(unused_imports)]
use alloc::{string::String, vec, vec::Vec};
use crate::resolved_graph::generated::cbor::{Cbor, DecodeError};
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
    ComponentView,
    ComponentEdge,
    Lookup,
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
        Self::ComponentView => 13,
        Self::ComponentEdge => 14,
        Self::Lookup => 15,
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
        13 => Self::ComponentView,
        14 => Self::ComponentEdge,
        15 => Self::Lookup,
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
    Relation,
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
        Self::Relation => 7,
    } }
    pub fn from_wire(v: i64) -> Result<Self, DecodeError> { Ok(match v {
        0 => Self::Declaration,
        1 => Self::World,
        2 => Self::Resource,
        3 => Self::TypeView,
        4 => Self::Field,
        5 => Self::Callable,
        6 => Self::Concept,
        7 => Self::Relation,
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
    DecimalLiteral,
    NullLiteral,
}
impl ValueKind {
    pub fn wire(self) -> i64 { match self {
        Self::Integer => 0,
        Self::Boolean => 1,
        Self::Text => 2,
        Self::ListValue => 3,
        Self::DecimalLiteral => 4,
        Self::NullLiteral => 5,
    } }
    pub fn from_wire(v: i64) -> Result<Self, DecodeError> { Ok(match v {
        0 => Self::Integer,
        1 => Self::Boolean,
        2 => Self::Text,
        3 => Self::ListValue,
        4 => Self::DecimalLiteral,
        5 => Self::NullLiteral,
        _ => return Err(DecodeError::UnknownEnum { enum_name: "ValueKind", value: v }),
    }) }
}
#[derive(Clone, Copy, Debug, PartialEq, Default, serde::Serialize, serde::Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum DecimalSign {
    #[default] Positive,
    Negative,
}
impl DecimalSign {
    pub fn wire(self) -> i64 { match self {
        Self::Positive => 0,
        Self::Negative => 1,
    } }
    pub fn from_wire(v: i64) -> Result<Self, DecodeError> { Ok(match v {
        0 => Self::Positive,
        1 => Self::Negative,
        _ => return Err(DecodeError::UnknownEnum { enum_name: "DecimalSign", value: v }),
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
#[derive(Clone, Copy, Debug, PartialEq, Default, serde::Serialize, serde::Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum ComponentViewRole {
    #[default] CreatedPrimary,
    OwnedBase,
    Definition,
    SurfaceProjection,
}
impl ComponentViewRole {
    pub fn wire(self) -> i64 { match self {
        Self::CreatedPrimary => 0,
        Self::OwnedBase => 1,
        Self::Definition => 2,
        Self::SurfaceProjection => 3,
    } }
    pub fn from_wire(v: i64) -> Result<Self, DecodeError> { Ok(match v {
        0 => Self::CreatedPrimary,
        1 => Self::OwnedBase,
        2 => Self::Definition,
        3 => Self::SurfaceProjection,
        _ => return Err(DecodeError::UnknownEnum { enum_name: "ComponentViewRole", value: v }),
    }) }
}
#[derive(Clone, Copy, Debug, PartialEq, Default, serde::Serialize, serde::Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum MemberLookupStatus {
    #[default] Complete,
    Pending,
}
impl MemberLookupStatus {
    pub fn wire(self) -> i64 { match self {
        Self::Complete => 0,
        Self::Pending => 1,
    } }
    pub fn from_wire(v: i64) -> Result<Self, DecodeError> { Ok(match v {
        0 => Self::Complete,
        1 => Self::Pending,
        _ => return Err(DecodeError::UnknownEnum { enum_name: "MemberLookupStatus", value: v }),
    }) }
}
#[derive(Clone, Copy, Debug, PartialEq, Default, serde::Serialize, serde::Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum ComponentEdgeRole {
    #[default] OwnedBase,
    SharedBase,
    OwnedCreation,
    SuppliedComponent,
}
impl ComponentEdgeRole {
    pub fn wire(self) -> i64 { match self {
        Self::OwnedBase => 0,
        Self::SharedBase => 1,
        Self::OwnedCreation => 2,
        Self::SuppliedComponent => 3,
    } }
    pub fn from_wire(v: i64) -> Result<Self, DecodeError> { Ok(match v {
        0 => Self::OwnedBase,
        1 => Self::SharedBase,
        2 => Self::OwnedCreation,
        3 => Self::SuppliedComponent,
        _ => return Err(DecodeError::UnknownEnum { enum_name: "ComponentEdgeRole", value: v }),
    }) }
}
#[derive(Clone, Copy, Debug, PartialEq, Default, serde::Serialize, serde::Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Visibility {
    #[default] Public,
    Protected,
    Private,
}
impl Visibility {
    pub fn wire(self) -> i64 { match self {
        Self::Public => 0,
        Self::Protected => 1,
        Self::Private => 2,
    } }
    pub fn from_wire(v: i64) -> Result<Self, DecodeError> { Ok(match v {
        0 => Self::Public,
        1 => Self::Protected,
        2 => Self::Private,
        _ => return Err(DecodeError::UnknownEnum { enum_name: "Visibility", value: v }),
    }) }
}
#[derive(Clone, Copy, Debug, PartialEq, Default, serde::Serialize, serde::Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum LookupMode {
    #[default] Initial,
    Member,
}
impl LookupMode {
    pub fn wire(self) -> i64 { match self {
        Self::Initial => 0,
        Self::Member => 1,
    } }
    pub fn from_wire(v: i64) -> Result<Self, DecodeError> { Ok(match v {
        0 => Self::Initial,
        1 => Self::Member,
        _ => return Err(DecodeError::UnknownEnum { enum_name: "LookupMode", value: v }),
    }) }
}
#[derive(Clone, Copy, Debug, PartialEq, Default, serde::Serialize, serde::Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum LookupOutcome {
    #[default] Found,
    Inaccessible,
    Ambiguous,
    Unavailable,
    Absent,
}
impl LookupOutcome {
    pub fn wire(self) -> i64 { match self {
        Self::Found => 0,
        Self::Inaccessible => 1,
        Self::Ambiguous => 2,
        Self::Unavailable => 3,
        Self::Absent => 4,
    } }
    pub fn from_wire(v: i64) -> Result<Self, DecodeError> { Ok(match v {
        0 => Self::Found,
        1 => Self::Inaccessible,
        2 => Self::Ambiguous,
        3 => Self::Unavailable,
        4 => Self::Absent,
        _ => return Err(DecodeError::UnknownEnum { enum_name: "LookupOutcome", value: v }),
    }) }
}
#[derive(Clone, Copy, Debug, PartialEq, Default, serde::Serialize, serde::Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum LookupUnavailableReason {
    #[default] Pending,
    Unsupported,
}
impl LookupUnavailableReason {
    pub fn wire(self) -> i64 { match self {
        Self::Pending => 0,
        Self::Unsupported => 1,
    } }
    pub fn from_wire(v: i64) -> Result<Self, DecodeError> { Ok(match v {
        0 => Self::Pending,
        1 => Self::Unsupported,
        _ => return Err(DecodeError::UnknownEnum { enum_name: "LookupUnavailableReason", value: v }),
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
        Self::from_cbor(&crate::resolved_graph::generated::cbor::try_decode_with(bytes, Self::MAX_DEPTH, Self::MAX_ENCODED_LEN)?)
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
        Self::from_cbor(&crate::resolved_graph::generated::cbor::try_decode_with(bytes, Self::MAX_DEPTH, Self::MAX_ENCODED_LEN)?)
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
        Self::from_cbor(&crate::resolved_graph::generated::cbor::try_decode_with(bytes, Self::MAX_DEPTH, Self::MAX_ENCODED_LEN)?)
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
        Self::from_cbor(&crate::resolved_graph::generated::cbor::try_decode_with(bytes, Self::MAX_DEPTH, Self::MAX_ENCODED_LEN)?)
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
    pub source_id: Option<String>,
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
            (7, match &self.source_id { Some(v) => Cbor::Text(v.clone()), None => Cbor::Null }),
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
            source_id: { let v = c.try_get(7)?; if v.is_null() { None } else { Some(v.try_text()?) } },
        })
    }
    pub fn decode(bytes: &[u8]) -> Result<Self, DecodeError> {
        Self::from_cbor(&crate::resolved_graph::generated::cbor::try_decode_with(bytes, Self::MAX_DEPTH, Self::MAX_ENCODED_LEN)?)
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
        Self::from_cbor(&crate::resolved_graph::generated::cbor::try_decode_with(bytes, Self::MAX_DEPTH, Self::MAX_ENCODED_LEN)?)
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
        Self::from_cbor(&crate::resolved_graph::generated::cbor::try_decode_with(bytes, Self::MAX_DEPTH, Self::MAX_ENCODED_LEN)?)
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
        Self::from_cbor(&crate::resolved_graph::generated::cbor::try_decode_with(bytes, Self::MAX_DEPTH, Self::MAX_ENCODED_LEN)?)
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
        Self::from_cbor(&crate::resolved_graph::generated::cbor::try_decode_with(bytes, Self::MAX_DEPTH, Self::MAX_ENCODED_LEN)?)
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
        Self::from_cbor(&crate::resolved_graph::generated::cbor::try_decode_with(bytes, Self::MAX_DEPTH, Self::MAX_ENCODED_LEN)?)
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
        Self::from_cbor(&crate::resolved_graph::generated::cbor::try_decode_with(bytes, Self::MAX_DEPTH, Self::MAX_ENCODED_LEN)?)
    }
}
#[derive(Clone, Debug, PartialEq, Default, serde::Serialize, serde::Deserialize)]
#[serde(deny_unknown_fields)]
pub struct SequenceRecord {
    pub length: String,
    pub representation: SequenceKind,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub items: Option<SequenceItems>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub slice: Option<SequenceSlice>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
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
        Self::from_cbor(&crate::resolved_graph::generated::cbor::try_decode_with(bytes, Self::MAX_DEPTH, Self::MAX_ENCODED_LEN)?)
    }
}
#[derive(Clone, Debug, PartialEq, Default, serde::Serialize, serde::Deserialize)]
#[serde(deny_unknown_fields)]
pub struct WorldDetails {
    pub declarations: NodeRef,
    pub primary_view: Option<NodeRef>,
    pub lookups: Option<NodeRef>,
}
impl WorldDetails {
    pub const MAX_DEPTH: usize = 32;
    pub const MAX_ENCODED_LEN: Option<usize> = None;
    pub fn to_cbor(&self) -> Cbor {
        Cbor::Map(vec![
            (1, self.declarations.to_cbor()),
            (2, match &self.primary_view { Some(v) => v.to_cbor(), None => Cbor::Null }),
            (3, match &self.lookups { Some(v) => v.to_cbor(), None => Cbor::Null }),
        ])
    }
    pub fn from_cbor(c: &Cbor) -> Result<Self, DecodeError> {
        Ok(Self {
            declarations: NodeRef::from_cbor(c.try_get(1)?)?,
            primary_view: { let v = c.try_get(2)?; if v.is_null() { None } else { Some(NodeRef::from_cbor(v)?) } },
            lookups: { let v = c.try_get(3)?; if v.is_null() { None } else { Some(NodeRef::from_cbor(v)?) } },
        })
    }
    pub fn decode(bytes: &[u8]) -> Result<Self, DecodeError> {
        Self::from_cbor(&crate::resolved_graph::generated::cbor::try_decode_with(bytes, Self::MAX_DEPTH, Self::MAX_ENCODED_LEN)?)
    }
}
#[derive(Clone, Debug, PartialEq, Default, serde::Serialize, serde::Deserialize)]
#[serde(deny_unknown_fields)]
pub struct CapturedLexicalScope {
    pub members: NodeRef,
    pub bindings: NodeRef,
}
impl CapturedLexicalScope {
    pub const MAX_DEPTH: usize = 32;
    pub const MAX_ENCODED_LEN: Option<usize> = None;
    pub fn to_cbor(&self) -> Cbor {
        Cbor::Map(vec![
            (1, self.members.to_cbor()),
            (2, self.bindings.to_cbor()),
        ])
    }
    pub fn from_cbor(c: &Cbor) -> Result<Self, DecodeError> {
        Ok(Self {
            members: NodeRef::from_cbor(c.try_get(1)?)?,
            bindings: NodeRef::from_cbor(c.try_get(2)?)?,
        })
    }
    pub fn decode(bytes: &[u8]) -> Result<Self, DecodeError> {
        Self::from_cbor(&crate::resolved_graph::generated::cbor::try_decode_with(bytes, Self::MAX_DEPTH, Self::MAX_ENCODED_LEN)?)
    }
}
#[derive(Clone, Debug, PartialEq, Default, serde::Serialize, serde::Deserialize)]
#[serde(deny_unknown_fields)]
pub struct ProjectionMember {
    pub name: String,
    pub public_sources: Vec<NodeRef>,
}
impl ProjectionMember {
    pub const MAX_DEPTH: usize = 32;
    pub const MAX_ENCODED_LEN: Option<usize> = None;
    pub fn to_cbor(&self) -> Cbor {
        Cbor::Map(vec![
            (1, Cbor::Text(self.name.clone())),
            (2, Cbor::Array(self.public_sources.iter().map(|x| x.to_cbor()).collect())),
        ])
    }
    pub fn from_cbor(c: &Cbor) -> Result<Self, DecodeError> {
        Ok(Self {
            name: c.try_get(1)?.try_text()?,
            public_sources: c.try_get(2)?.try_array()?.iter().map(|x| NodeRef::from_cbor(x)).collect::<Result<Vec<_>, DecodeError>>()?,
        })
    }
    pub fn decode(bytes: &[u8]) -> Result<Self, DecodeError> {
        Self::from_cbor(&crate::resolved_graph::generated::cbor::try_decode_with(bytes, Self::MAX_DEPTH, Self::MAX_ENCODED_LEN)?)
    }
}
#[derive(Clone, Debug, PartialEq, Default, serde::Serialize, serde::Deserialize)]
#[serde(deny_unknown_fields)]
pub struct ComponentViewRecord {
    pub role: ComponentViewRole,
    pub component: Option<NodeRef>,
    pub facade: NodeRef,
    pub definition: NodeRef,
    pub bindings: NodeRef,
    pub members: NodeRef,
    pub edges: NodeRef,
    pub lexical_scopes: Vec<CapturedLexicalScope>,
    pub projection_of: Option<NodeRef>,
    pub projection_members: Vec<ProjectionMember>,
    pub member_lookup_status: MemberLookupStatus,
}
impl ComponentViewRecord {
    pub const MAX_DEPTH: usize = 32;
    pub const MAX_ENCODED_LEN: Option<usize> = None;
    pub fn to_cbor(&self) -> Cbor {
        Cbor::Map(vec![
            (1, Cbor::Int(self.role.wire())),
            (2, match &self.component { Some(v) => v.to_cbor(), None => Cbor::Null }),
            (3, self.facade.to_cbor()),
            (4, self.definition.to_cbor()),
            (5, self.bindings.to_cbor()),
            (6, self.members.to_cbor()),
            (7, self.edges.to_cbor()),
            (8, Cbor::Array(self.lexical_scopes.iter().map(|x| x.to_cbor()).collect())),
            (9, match &self.projection_of { Some(v) => v.to_cbor(), None => Cbor::Null }),
            (10, Cbor::Array(self.projection_members.iter().map(|x| x.to_cbor()).collect())),
            (11, Cbor::Int(self.member_lookup_status.wire())),
        ])
    }
    pub fn from_cbor(c: &Cbor) -> Result<Self, DecodeError> {
        Ok(Self {
            role: ComponentViewRole::from_wire(c.try_get(1)?.try_int()?)?,
            component: { let v = c.try_get(2)?; if v.is_null() { None } else { Some(NodeRef::from_cbor(v)?) } },
            facade: NodeRef::from_cbor(c.try_get(3)?)?,
            definition: NodeRef::from_cbor(c.try_get(4)?)?,
            bindings: NodeRef::from_cbor(c.try_get(5)?)?,
            members: NodeRef::from_cbor(c.try_get(6)?)?,
            edges: NodeRef::from_cbor(c.try_get(7)?)?,
            lexical_scopes: c.try_get(8)?.try_array()?.iter().map(|x| CapturedLexicalScope::from_cbor(x)).collect::<Result<Vec<_>, DecodeError>>()?,
            projection_of: { let v = c.try_get(9)?; if v.is_null() { None } else { Some(NodeRef::from_cbor(v)?) } },
            projection_members: c.try_get(10)?.try_array()?.iter().map(|x| ProjectionMember::from_cbor(x)).collect::<Result<Vec<_>, DecodeError>>()?,
            member_lookup_status: MemberLookupStatus::from_wire(c.try_get(11)?.try_int()?)?,
        })
    }
    pub fn decode(bytes: &[u8]) -> Result<Self, DecodeError> {
        Self::from_cbor(&crate::resolved_graph::generated::cbor::try_decode_with(bytes, Self::MAX_DEPTH, Self::MAX_ENCODED_LEN)?)
    }
}
#[derive(Clone, Debug, PartialEq, Default, serde::Serialize, serde::Deserialize)]
#[serde(deny_unknown_fields)]
pub struct ComponentEdgeRecord {
    pub source_view: NodeRef,
    pub target_view: NodeRef,
    pub role: ComponentEdgeRole,
    pub alias: Option<String>,
    pub visibility: Visibility,
    pub origin: Option<OriginRecord>,
    pub binding_formal: Option<NodeRef>,
}
impl ComponentEdgeRecord {
    pub const MAX_DEPTH: usize = 32;
    pub const MAX_ENCODED_LEN: Option<usize> = None;
    pub fn to_cbor(&self) -> Cbor {
        Cbor::Map(vec![
            (1, self.source_view.to_cbor()),
            (2, self.target_view.to_cbor()),
            (3, Cbor::Int(self.role.wire())),
            (4, match &self.alias { Some(v) => Cbor::Text(v.clone()), None => Cbor::Null }),
            (5, Cbor::Int(self.visibility.wire())),
            (6, match &self.origin { Some(v) => v.to_cbor(), None => Cbor::Null }),
            (7, match &self.binding_formal { Some(v) => v.to_cbor(), None => Cbor::Null }),
        ])
    }
    pub fn from_cbor(c: &Cbor) -> Result<Self, DecodeError> {
        Ok(Self {
            source_view: NodeRef::from_cbor(c.try_get(1)?)?,
            target_view: NodeRef::from_cbor(c.try_get(2)?)?,
            role: ComponentEdgeRole::from_wire(c.try_get(3)?.try_int()?)?,
            alias: { let v = c.try_get(4)?; if v.is_null() { None } else { Some(v.try_text()?) } },
            visibility: Visibility::from_wire(c.try_get(5)?.try_int()?)?,
            origin: { let v = c.try_get(6)?; if v.is_null() { None } else { Some(OriginRecord::from_cbor(v)?) } },
            binding_formal: { let v = c.try_get(7)?; if v.is_null() { None } else { Some(NodeRef::from_cbor(v)?) } },
        })
    }
    pub fn decode(bytes: &[u8]) -> Result<Self, DecodeError> {
        Self::from_cbor(&crate::resolved_graph::generated::cbor::try_decode_with(bytes, Self::MAX_DEPTH, Self::MAX_ENCODED_LEN)?)
    }
}
#[derive(Clone, Debug, PartialEq, Default, serde::Serialize, serde::Deserialize)]
#[serde(deny_unknown_fields)]
pub struct LookupRecord {
    pub root_world: NodeRef,
    pub context_view: NodeRef,
    pub mode: LookupMode,
    pub path: Vec<String>,
    pub outcome: LookupOutcome,
    pub selected_source: Option<NodeRef>,
    pub target: Option<NodeRef>,
    pub continuation_view: Option<NodeRef>,
    pub candidates: NodeRef,
    pub unavailable_reason: Option<LookupUnavailableReason>,
}
impl LookupRecord {
    pub const MAX_DEPTH: usize = 32;
    pub const MAX_ENCODED_LEN: Option<usize> = None;
    pub fn to_cbor(&self) -> Cbor {
        Cbor::Map(vec![
            (1, self.root_world.to_cbor()),
            (2, self.context_view.to_cbor()),
            (3, Cbor::Int(self.mode.wire())),
            (4, Cbor::Array(self.path.iter().map(|x| Cbor::Text(x.clone())).collect())),
            (5, Cbor::Int(self.outcome.wire())),
            (6, match &self.selected_source { Some(v) => v.to_cbor(), None => Cbor::Null }),
            (7, match &self.target { Some(v) => v.to_cbor(), None => Cbor::Null }),
            (8, match &self.continuation_view { Some(v) => v.to_cbor(), None => Cbor::Null }),
            (9, self.candidates.to_cbor()),
            (10, match &self.unavailable_reason { Some(v) => Cbor::Int(v.wire()), None => Cbor::Null }),
        ])
    }
    pub fn from_cbor(c: &Cbor) -> Result<Self, DecodeError> {
        Ok(Self {
            root_world: NodeRef::from_cbor(c.try_get(1)?)?,
            context_view: NodeRef::from_cbor(c.try_get(2)?)?,
            mode: LookupMode::from_wire(c.try_get(3)?.try_int()?)?,
            path: c.try_get(4)?.try_array()?.iter().map(|x| Ok(x.try_text()?)).collect::<Result<Vec<_>, DecodeError>>()?,
            outcome: LookupOutcome::from_wire(c.try_get(5)?.try_int()?)?,
            selected_source: { let v = c.try_get(6)?; if v.is_null() { None } else { Some(NodeRef::from_cbor(v)?) } },
            target: { let v = c.try_get(7)?; if v.is_null() { None } else { Some(NodeRef::from_cbor(v)?) } },
            continuation_view: { let v = c.try_get(8)?; if v.is_null() { None } else { Some(NodeRef::from_cbor(v)?) } },
            candidates: NodeRef::from_cbor(c.try_get(9)?)?,
            unavailable_reason: { let v = c.try_get(10)?; if v.is_null() { None } else { Some(LookupUnavailableReason::from_wire(v.try_int()?)?) } },
        })
    }
    pub fn decode(bytes: &[u8]) -> Result<Self, DecodeError> {
        Self::from_cbor(&crate::resolved_graph::generated::cbor::try_decode_with(bytes, Self::MAX_DEPTH, Self::MAX_ENCODED_LEN)?)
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
        Self::from_cbor(&crate::resolved_graph::generated::cbor::try_decode_with(bytes, Self::MAX_DEPTH, Self::MAX_ENCODED_LEN)?)
    }
}
#[derive(Clone, Debug, PartialEq, Default, serde::Serialize, serde::Deserialize)]
#[serde(deny_unknown_fields)]
pub struct RelationDetails {
    pub declared_row: NodeRef,
    pub key_paths: Vec<NamePath>,
    pub query: Option<NodeRef>,
    pub forwarded_fields: NodeRef,
}
impl RelationDetails {
    pub const MAX_DEPTH: usize = 32;
    pub const MAX_ENCODED_LEN: Option<usize> = None;
    pub fn to_cbor(&self) -> Cbor {
        Cbor::Map(vec![
            (1, self.declared_row.to_cbor()),
            (2, Cbor::Array(self.key_paths.iter().map(|x| x.to_cbor()).collect())),
            (3, match &self.query { Some(v) => v.to_cbor(), None => Cbor::Null }),
            (4, self.forwarded_fields.to_cbor()),
        ])
    }
    pub fn from_cbor(c: &Cbor) -> Result<Self, DecodeError> {
        Ok(Self {
            declared_row: NodeRef::from_cbor(c.try_get(1)?)?,
            key_paths: c.try_get(2)?.try_array()?.iter().map(|x| NamePath::from_cbor(x)).collect::<Result<Vec<_>, DecodeError>>()?,
            query: { let v = c.try_get(3)?; if v.is_null() { None } else { Some(NodeRef::from_cbor(v)?) } },
            forwarded_fields: NodeRef::from_cbor(c.try_get(4)?)?,
        })
    }
    pub fn decode(bytes: &[u8]) -> Result<Self, DecodeError> {
        Self::from_cbor(&crate::resolved_graph::generated::cbor::try_decode_with(bytes, Self::MAX_DEPTH, Self::MAX_ENCODED_LEN)?)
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
        Self::from_cbor(&crate::resolved_graph::generated::cbor::try_decode_with(bytes, Self::MAX_DEPTH, Self::MAX_ENCODED_LEN)?)
    }
}
#[derive(Clone, Debug, PartialEq, Default, serde::Serialize, serde::Deserialize)]
#[serde(deny_unknown_fields)]
pub struct FieldDetails {
    pub declared_type: NodeRef,
    pub default_expressions: Option<NodeRef>,
    pub policy_expressions: Option<NodeRef>,
}
impl FieldDetails {
    pub const MAX_DEPTH: usize = 32;
    pub const MAX_ENCODED_LEN: Option<usize> = None;
    pub fn to_cbor(&self) -> Cbor {
        Cbor::Map(vec![
            (1, self.declared_type.to_cbor()),
            (2, match &self.default_expressions { Some(v) => v.to_cbor(), None => Cbor::Null }),
            (3, match &self.policy_expressions { Some(v) => v.to_cbor(), None => Cbor::Null }),
        ])
    }
    pub fn from_cbor(c: &Cbor) -> Result<Self, DecodeError> {
        Ok(Self {
            declared_type: NodeRef::from_cbor(c.try_get(1)?)?,
            default_expressions: { let v = c.try_get(2)?; if v.is_null() { None } else { Some(NodeRef::from_cbor(v)?) } },
            policy_expressions: { let v = c.try_get(3)?; if v.is_null() { None } else { Some(NodeRef::from_cbor(v)?) } },
        })
    }
    pub fn decode(bytes: &[u8]) -> Result<Self, DecodeError> {
        Self::from_cbor(&crate::resolved_graph::generated::cbor::try_decode_with(bytes, Self::MAX_DEPTH, Self::MAX_ENCODED_LEN)?)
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
        Self::from_cbor(&crate::resolved_graph::generated::cbor::try_decode_with(bytes, Self::MAX_DEPTH, Self::MAX_ENCODED_LEN)?)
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
        Self::from_cbor(&crate::resolved_graph::generated::cbor::try_decode_with(bytes, Self::MAX_DEPTH, Self::MAX_ENCODED_LEN)?)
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
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub world: Option<WorldDetails>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub resource: Option<ResourceDetails>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub type_details: Option<TypeDetails>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub field: Option<FieldDetails>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub callable: Option<CallableDetails>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub concept: Option<ConceptDetails>,
    pub owner: Option<NodeRef>,
    pub component_view: Option<NodeRef>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub relation: Option<RelationDetails>,
    pub referent: Option<NodeRef>,
    pub role_owner: Option<NodeRef>,
    pub semantic_reference: Option<NodeRef>,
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
            (18, match &self.owner { Some(v) => v.to_cbor(), None => Cbor::Null }),
            (19, match &self.component_view { Some(v) => v.to_cbor(), None => Cbor::Null }),
            (20, match &self.relation { Some(v) => v.to_cbor(), None => Cbor::Null }),
            (21, match &self.referent { Some(v) => v.to_cbor(), None => Cbor::Null }),
            (22, match &self.role_owner { Some(v) => v.to_cbor(), None => Cbor::Null }),
            (23, match &self.semantic_reference { Some(v) => v.to_cbor(), None => Cbor::Null }),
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
            owner: { let v = c.try_get(18)?; if v.is_null() { None } else { Some(NodeRef::from_cbor(v)?) } },
            component_view: { let v = c.try_get(19)?; if v.is_null() { None } else { Some(NodeRef::from_cbor(v)?) } },
            relation: { let v = c.try_get(20)?; if v.is_null() { None } else { Some(RelationDetails::from_cbor(v)?) } },
            referent: { let v = c.try_get(21)?; if v.is_null() { None } else { Some(NodeRef::from_cbor(v)?) } },
            role_owner: { let v = c.try_get(22)?; if v.is_null() { None } else { Some(NodeRef::from_cbor(v)?) } },
            semantic_reference: { let v = c.try_get(23)?; if v.is_null() { None } else { Some(NodeRef::from_cbor(v)?) } },
        })
    }
    pub fn decode(bytes: &[u8]) -> Result<Self, DecodeError> {
        Self::from_cbor(&crate::resolved_graph::generated::cbor::try_decode_with(bytes, Self::MAX_DEPTH, Self::MAX_ENCODED_LEN)?)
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
        Self::from_cbor(&crate::resolved_graph::generated::cbor::try_decode_with(bytes, Self::MAX_DEPTH, Self::MAX_ENCODED_LEN)?)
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
        Self::from_cbor(&crate::resolved_graph::generated::cbor::try_decode_with(bytes, Self::MAX_DEPTH, Self::MAX_ENCODED_LEN)?)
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
        Self::from_cbor(&crate::resolved_graph::generated::cbor::try_decode_with(bytes, Self::MAX_DEPTH, Self::MAX_ENCODED_LEN)?)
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
        Self::from_cbor(&crate::resolved_graph::generated::cbor::try_decode_with(bytes, Self::MAX_DEPTH, Self::MAX_ENCODED_LEN)?)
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
        Self::from_cbor(&crate::resolved_graph::generated::cbor::try_decode_with(bytes, Self::MAX_DEPTH, Self::MAX_ENCODED_LEN)?)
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
        Self::from_cbor(&crate::resolved_graph::generated::cbor::try_decode_with(bytes, Self::MAX_DEPTH, Self::MAX_ENCODED_LEN)?)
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
        Self::from_cbor(&crate::resolved_graph::generated::cbor::try_decode_with(bytes, Self::MAX_DEPTH, Self::MAX_ENCODED_LEN)?)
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
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub name_details: Option<NameExpressionDetails>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub call: Option<CallExpressionDetails>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub concept_application: Option<ConceptExpressionDetails>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub literal: Option<LiteralExpressionDetails>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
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
        Self::from_cbor(&crate::resolved_graph::generated::cbor::try_decode_with(bytes, Self::MAX_DEPTH, Self::MAX_ENCODED_LEN)?)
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
        Self::from_cbor(&crate::resolved_graph::generated::cbor::try_decode_with(bytes, Self::MAX_DEPTH, Self::MAX_ENCODED_LEN)?)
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
        Self::from_cbor(&crate::resolved_graph::generated::cbor::try_decode_with(bytes, Self::MAX_DEPTH, Self::MAX_ENCODED_LEN)?)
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
        Self::from_cbor(&crate::resolved_graph::generated::cbor::try_decode_with(bytes, Self::MAX_DEPTH, Self::MAX_ENCODED_LEN)?)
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
        Self::from_cbor(&crate::resolved_graph::generated::cbor::try_decode_with(bytes, Self::MAX_DEPTH, Self::MAX_ENCODED_LEN)?)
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
        Self::from_cbor(&crate::resolved_graph::generated::cbor::try_decode_with(bytes, Self::MAX_DEPTH, Self::MAX_ENCODED_LEN)?)
    }
}
#[derive(Clone, Debug, PartialEq, Default, serde::Serialize, serde::Deserialize)]
#[serde(deny_unknown_fields)]
pub struct DecimalLiteralDetails {
    pub sign: DecimalSign,
    pub coefficient: String,
    pub exponent: String,
}
impl DecimalLiteralDetails {
    pub const MAX_DEPTH: usize = 32;
    pub const MAX_ENCODED_LEN: Option<usize> = None;
    pub fn to_cbor(&self) -> Cbor {
        Cbor::Map(vec![
            (1, Cbor::Int(self.sign.wire())),
            (2, Cbor::Text(self.coefficient.clone())),
            (3, Cbor::Text(self.exponent.clone())),
        ])
    }
    pub fn from_cbor(c: &Cbor) -> Result<Self, DecodeError> {
        Ok(Self {
            sign: DecimalSign::from_wire(c.try_get(1)?.try_int()?)?,
            coefficient: c.try_get(2)?.try_text()?,
            exponent: c.try_get(3)?.try_text()?,
        })
    }
    pub fn decode(bytes: &[u8]) -> Result<Self, DecodeError> {
        Self::from_cbor(&crate::resolved_graph::generated::cbor::try_decode_with(bytes, Self::MAX_DEPTH, Self::MAX_ENCODED_LEN)?)
    }
}
#[derive(Clone, Debug, PartialEq, Default, serde::Serialize, serde::Deserialize)]
#[serde(deny_unknown_fields)]
pub struct NullLiteralDetails {
}
impl NullLiteralDetails {
    pub const MAX_DEPTH: usize = 32;
    pub const MAX_ENCODED_LEN: Option<usize> = None;
    pub fn to_cbor(&self) -> Cbor {
        Cbor::Map(vec![
        ])
    }
    pub fn from_cbor(c: &Cbor) -> Result<Self, DecodeError> {
        if !c.is_map() { return Err(DecodeError::WrongType { expected: "map" }); }
        Ok(Self {
        })
    }
    pub fn decode(bytes: &[u8]) -> Result<Self, DecodeError> {
        Self::from_cbor(&crate::resolved_graph::generated::cbor::try_decode_with(bytes, Self::MAX_DEPTH, Self::MAX_ENCODED_LEN)?)
    }
}
#[derive(Clone, Debug, PartialEq, Default, serde::Serialize, serde::Deserialize)]
#[serde(deny_unknown_fields)]
pub struct ValueRecord {
    pub kind: ValueKind,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub integer_value: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub boolean_value: Option<bool>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub text_value: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub list_value: Option<ListValueDetails>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub decimal_literal: Option<DecimalLiteralDetails>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub null_literal: Option<NullLiteralDetails>,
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
            (6, match &self.decimal_literal { Some(v) => v.to_cbor(), None => Cbor::Null }),
            (7, match &self.null_literal { Some(v) => v.to_cbor(), None => Cbor::Null }),
        ])
    }
    pub fn from_cbor(c: &Cbor) -> Result<Self, DecodeError> {
        Ok(Self {
            kind: ValueKind::from_wire(c.try_get(1)?.try_int()?)?,
            integer_value: { let v = c.try_get(2)?; if v.is_null() { None } else { Some(v.try_text()?) } },
            boolean_value: { let v = c.try_get(3)?; if v.is_null() { None } else { Some(v.try_bool()?) } },
            text_value: { let v = c.try_get(4)?; if v.is_null() { None } else { Some(v.try_text()?) } },
            list_value: { let v = c.try_get(5)?; if v.is_null() { None } else { Some(ListValueDetails::from_cbor(v)?) } },
            decimal_literal: { let v = c.try_get(6)?; if v.is_null() { None } else { Some(DecimalLiteralDetails::from_cbor(v)?) } },
            null_literal: { let v = c.try_get(7)?; if v.is_null() { None } else { Some(NullLiteralDetails::from_cbor(v)?) } },
        })
    }
    pub fn decode(bytes: &[u8]) -> Result<Self, DecodeError> {
        Self::from_cbor(&crate::resolved_graph::generated::cbor::try_decode_with(bytes, Self::MAX_DEPTH, Self::MAX_ENCODED_LEN)?)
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
        Self::from_cbor(&crate::resolved_graph::generated::cbor::try_decode_with(bytes, Self::MAX_DEPTH, Self::MAX_ENCODED_LEN)?)
    }
}
#[derive(Clone, Debug, PartialEq, Default, serde::Serialize, serde::Deserialize)]
#[serde(deny_unknown_fields)]
pub struct PendingSegment {
    pub kind: SegmentKind,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub items: Option<NodeRef>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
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
        Self::from_cbor(&crate::resolved_graph::generated::cbor::try_decode_with(bytes, Self::MAX_DEPTH, Self::MAX_ENCODED_LEN)?)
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
        Self::from_cbor(&crate::resolved_graph::generated::cbor::try_decode_with(bytes, Self::MAX_DEPTH, Self::MAX_ENCODED_LEN)?)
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
        Self::from_cbor(&crate::resolved_graph::generated::cbor::try_decode_with(bytes, Self::MAX_DEPTH, Self::MAX_ENCODED_LEN)?)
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
        Self::from_cbor(&crate::resolved_graph::generated::cbor::try_decode_with(bytes, Self::MAX_DEPTH, Self::MAX_ENCODED_LEN)?)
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
        Self::from_cbor(&crate::resolved_graph::generated::cbor::try_decode_with(bytes, Self::MAX_DEPTH, Self::MAX_ENCODED_LEN)?)
    }
}
#[derive(Clone, Debug, PartialEq, Default, serde::Serialize, serde::Deserialize)]
#[serde(deny_unknown_fields)]
pub struct PendingRecord {
    pub operation: PendingOperation,
    pub symbolic_inputs: NodeRef,
    pub origin: Option<OriginRecord>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub application: Option<PendingApplicationDetails>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub evaluation: Option<PendingEvaluationDetails>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub member: Option<PendingMemberDetails>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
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
        Self::from_cbor(&crate::resolved_graph::generated::cbor::try_decode_with(bytes, Self::MAX_DEPTH, Self::MAX_ENCODED_LEN)?)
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
        Self::from_cbor(&crate::resolved_graph::generated::cbor::try_decode_with(bytes, Self::MAX_DEPTH, Self::MAX_ENCODED_LEN)?)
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
        Self::from_cbor(&crate::resolved_graph::generated::cbor::try_decode_with(bytes, Self::MAX_DEPTH, Self::MAX_ENCODED_LEN)?)
    }
}
#[derive(Clone, Debug, PartialEq, Default, serde::Serialize, serde::Deserialize)]
#[serde(deny_unknown_fields)]
pub struct NodeRecord {
    pub tag: NodeTag,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub declaration: Option<DeclarationRecord>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub binding: Option<BindingRecord>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub sequence: Option<SequenceRecord>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub target_attachment: Option<TargetAttachmentRecord>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub expression: Option<ExpressionRecord>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub call_argument: Option<CallArgumentRecord>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub syntax: Option<SyntaxRecord>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub requirement: Option<RequirementRecord>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub value: Option<ValueRecord>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub symbolic_input: Option<SymbolicInputRecord>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub pending: Option<PendingRecord>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub generic_dependency: Option<GenericDependencyRecord>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub cause: Option<CauseRecord>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub component_view: Option<ComponentViewRecord>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub component_edge: Option<ComponentEdgeRecord>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub lookup: Option<LookupRecord>,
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
            (15, match &self.component_view { Some(v) => v.to_cbor(), None => Cbor::Null }),
            (16, match &self.component_edge { Some(v) => v.to_cbor(), None => Cbor::Null }),
            (17, match &self.lookup { Some(v) => v.to_cbor(), None => Cbor::Null }),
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
            component_view: { let v = c.try_get(15)?; if v.is_null() { None } else { Some(ComponentViewRecord::from_cbor(v)?) } },
            component_edge: { let v = c.try_get(16)?; if v.is_null() { None } else { Some(ComponentEdgeRecord::from_cbor(v)?) } },
            lookup: { let v = c.try_get(17)?; if v.is_null() { None } else { Some(LookupRecord::from_cbor(v)?) } },
        })
    }
    pub fn decode(bytes: &[u8]) -> Result<Self, DecodeError> {
        Self::from_cbor(&crate::resolved_graph::generated::cbor::try_decode_with(bytes, Self::MAX_DEPTH, Self::MAX_ENCODED_LEN)?)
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
    pub nodes: alloc::collections::BTreeMap<String, NodeRecord>,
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
            nodes: { let mut m = alloc::collections::BTreeMap::new(); for e in c.try_get(6)?.try_array()? { let ek = e.try_get(1)?; let ev = e.try_get(2)?; let k = ek.try_text()?; if m.contains_key(&k) { return Err(DecodeError::DuplicateMapKey(k.into())); } m.insert(k, NodeRecord::from_cbor(ev)?); } m },
            diagnostics: c.try_get(7)?.try_array()?.iter().map(|x| DiagnosticRecord::from_cbor(x)).collect::<Result<Vec<_>, DecodeError>>()?,
            generic_dependencies: c.try_get(8)?.try_array()?.iter().map(|x| NodeRef::from_cbor(x)).collect::<Result<Vec<_>, DecodeError>>()?,
        })
    }
    pub fn decode(bytes: &[u8]) -> Result<Self, DecodeError> {
        Self::from_cbor(&crate::resolved_graph::generated::cbor::try_decode_with(bytes, Self::MAX_DEPTH, Self::MAX_ENCODED_LEN)?)
    }
}
// Generator build rust-oneof-reference.1; descriptor=1; codec=1; owner=taut.rust.foundation
const _: () = assert!(crate::resolved_graph::generated::cbor::descriptors::DESCRIPTOR_CONTRACT == 1, "Taut descriptor contract mismatch: rebind runtime");
const _: () = assert!(crate::resolved_graph::generated::cbor::descriptors::CODEC_CONTRACT == 1, "Taut codec contract mismatch: rebind runtime");
const _: () = assert!(crate::resolved_graph::generated::validation::VALIDATION_CONTRACT == 1, "Taut validation engine contract mismatch: rebind runtime");
impl ResultState {
pub const TAUT_DESCRIPTOR_CONTRACT: u32 = 1;
pub const TAUT_CODEC_CONTRACT: u32 = 1;
pub const TAUT_FACTS_FINGERPRINT: &'static str = "d5bf3f46eca8b7af64c7e8b88a29397a0ee0bc0d31f711aabaa6a8751accafe8";
pub fn descriptor() -> &'static crate::resolved_graph::generated::cbor::descriptors::EnumDescriptor { let descriptor = _taut_metadata::ENUM_ResultState; descriptor.check(); descriptor }
}
impl RootRole {
pub const TAUT_DESCRIPTOR_CONTRACT: u32 = 1;
pub const TAUT_CODEC_CONTRACT: u32 = 1;
pub const TAUT_FACTS_FINGERPRINT: &'static str = "701906af39acd1c69947f7f9126da84de990fe6a9e9e72c7268caa17af3effda";
pub fn descriptor() -> &'static crate::resolved_graph::generated::cbor::descriptors::EnumDescriptor { let descriptor = _taut_metadata::ENUM_RootRole; descriptor.check(); descriptor }
}
impl Severity {
pub const TAUT_DESCRIPTOR_CONTRACT: u32 = 1;
pub const TAUT_CODEC_CONTRACT: u32 = 1;
pub const TAUT_FACTS_FINGERPRINT: &'static str = "d18ea76151321753cdb07796d9951d6f6056b869ae65c0a3baeedb474f214b82";
pub fn descriptor() -> &'static crate::resolved_graph::generated::cbor::descriptors::EnumDescriptor { let descriptor = _taut_metadata::ENUM_Severity; descriptor.check(); descriptor }
}
impl NodeTag {
pub const TAUT_DESCRIPTOR_CONTRACT: u32 = 1;
pub const TAUT_CODEC_CONTRACT: u32 = 1;
pub const TAUT_FACTS_FINGERPRINT: &'static str = "51b3d15e5df8d10aace583056bcf7a66d7e7649a05260980aebd2ced8f21591c";
pub fn descriptor() -> &'static crate::resolved_graph::generated::cbor::descriptors::EnumDescriptor { let descriptor = _taut_metadata::ENUM_NodeTag; descriptor.check(); descriptor }
}
impl DeclarationView {
pub const TAUT_DESCRIPTOR_CONTRACT: u32 = 1;
pub const TAUT_CODEC_CONTRACT: u32 = 1;
pub const TAUT_FACTS_FINGERPRINT: &'static str = "0d3f799d90fc6ee21809cabb3fa3ac2fb921f0bbb198f57eb944a29da34f5a75";
pub fn descriptor() -> &'static crate::resolved_graph::generated::cbor::descriptors::EnumDescriptor { let descriptor = _taut_metadata::ENUM_DeclarationView; descriptor.check(); descriptor }
}
impl ImplementationKind {
pub const TAUT_DESCRIPTOR_CONTRACT: u32 = 1;
pub const TAUT_CODEC_CONTRACT: u32 = 1;
pub const TAUT_FACTS_FINGERPRINT: &'static str = "30a4292a7fd3bb5c0f4b19d86ea98f149fd9a111e6c54e8a0c446873faa7d967";
pub fn descriptor() -> &'static crate::resolved_graph::generated::cbor::descriptors::EnumDescriptor { let descriptor = _taut_metadata::ENUM_ImplementationKind; descriptor.check(); descriptor }
}
impl SequenceKind {
pub const TAUT_DESCRIPTOR_CONTRACT: u32 = 1;
pub const TAUT_CODEC_CONTRACT: u32 = 1;
pub const TAUT_FACTS_FINGERPRINT: &'static str = "731b08ce265eefc82bd97d3bc9aded8499717f2249ec4effd2366a980cad68f8";
pub fn descriptor() -> &'static crate::resolved_graph::generated::cbor::descriptors::EnumDescriptor { let descriptor = _taut_metadata::ENUM_SequenceKind; descriptor.check(); descriptor }
}
impl ExpressionView {
pub const TAUT_DESCRIPTOR_CONTRACT: u32 = 1;
pub const TAUT_CODEC_CONTRACT: u32 = 1;
pub const TAUT_FACTS_FINGERPRINT: &'static str = "0eda65c2544404448249774b69b48dac7211cda0b69df8e886133d7c48452e3a";
pub fn descriptor() -> &'static crate::resolved_graph::generated::cbor::descriptors::EnumDescriptor { let descriptor = _taut_metadata::ENUM_ExpressionView; descriptor.check(); descriptor }
}
impl SyntaxForm {
pub const TAUT_DESCRIPTOR_CONTRACT: u32 = 1;
pub const TAUT_CODEC_CONTRACT: u32 = 1;
pub const TAUT_FACTS_FINGERPRINT: &'static str = "ff971d7a3bb5beffe6f322629595702e808ed5de0210625003f65dc31b06af6f";
pub fn descriptor() -> &'static crate::resolved_graph::generated::cbor::descriptors::EnumDescriptor { let descriptor = _taut_metadata::ENUM_SyntaxForm; descriptor.check(); descriptor }
}
impl RequirementRole {
pub const TAUT_DESCRIPTOR_CONTRACT: u32 = 1;
pub const TAUT_CODEC_CONTRACT: u32 = 1;
pub const TAUT_FACTS_FINGERPRINT: &'static str = "e37a90c0f39a5ef5b11f6385b6b16b069692894a1e023a7e3fc761580f3a2758";
pub fn descriptor() -> &'static crate::resolved_graph::generated::cbor::descriptors::EnumDescriptor { let descriptor = _taut_metadata::ENUM_RequirementRole; descriptor.check(); descriptor }
}
impl ValueKind {
pub const TAUT_DESCRIPTOR_CONTRACT: u32 = 1;
pub const TAUT_CODEC_CONTRACT: u32 = 1;
pub const TAUT_FACTS_FINGERPRINT: &'static str = "a6647b0d8324e787e1e1c89a59b42a82697cb8899537e5005929de6942ab012f";
pub fn descriptor() -> &'static crate::resolved_graph::generated::cbor::descriptors::EnumDescriptor { let descriptor = _taut_metadata::ENUM_ValueKind; descriptor.check(); descriptor }
}
impl DecimalSign {
pub const TAUT_DESCRIPTOR_CONTRACT: u32 = 1;
pub const TAUT_CODEC_CONTRACT: u32 = 1;
pub const TAUT_FACTS_FINGERPRINT: &'static str = "4741d448dfcfd1d3e4ebaea9ad6d0528a14626ad5292e66357a6698e738e5e8f";
pub fn descriptor() -> &'static crate::resolved_graph::generated::cbor::descriptors::EnumDescriptor { let descriptor = _taut_metadata::ENUM_DecimalSign; descriptor.check(); descriptor }
}
impl ScalarValueKind {
pub const TAUT_DESCRIPTOR_CONTRACT: u32 = 1;
pub const TAUT_CODEC_CONTRACT: u32 = 1;
pub const TAUT_FACTS_FINGERPRINT: &'static str = "27ece81e9bdeec38fa0e02207ecf0e23a8a22e4af9a4cf00ae9ec64d63f85086";
pub fn descriptor() -> &'static crate::resolved_graph::generated::cbor::descriptors::EnumDescriptor { let descriptor = _taut_metadata::ENUM_ScalarValueKind; descriptor.check(); descriptor }
}
impl SymbolicRole {
pub const TAUT_DESCRIPTOR_CONTRACT: u32 = 1;
pub const TAUT_CODEC_CONTRACT: u32 = 1;
pub const TAUT_FACTS_FINGERPRINT: &'static str = "772439f70cfd9b5f9dc4c78a7713d5f2a89cb84345d95b18507fec73040d84b6";
pub fn descriptor() -> &'static crate::resolved_graph::generated::cbor::descriptors::EnumDescriptor { let descriptor = _taut_metadata::ENUM_SymbolicRole; descriptor.check(); descriptor }
}
impl PendingOperation {
pub const TAUT_DESCRIPTOR_CONTRACT: u32 = 1;
pub const TAUT_CODEC_CONTRACT: u32 = 1;
pub const TAUT_FACTS_FINGERPRINT: &'static str = "5a08a7e05ad88cf18c88fdb137333b5fd58a3357f91d87ea8010c8cd2cfa4a7a";
pub fn descriptor() -> &'static crate::resolved_graph::generated::cbor::descriptors::EnumDescriptor { let descriptor = _taut_metadata::ENUM_PendingOperation; descriptor.check(); descriptor }
}
impl SegmentKind {
pub const TAUT_DESCRIPTOR_CONTRACT: u32 = 1;
pub const TAUT_CODEC_CONTRACT: u32 = 1;
pub const TAUT_FACTS_FINGERPRINT: &'static str = "f22cbcbd06ff666e3de81dfb0e87b592ccc0395085753ed39c4f72628f608417";
pub fn descriptor() -> &'static crate::resolved_graph::generated::cbor::descriptors::EnumDescriptor { let descriptor = _taut_metadata::ENUM_SegmentKind; descriptor.check(); descriptor }
}
impl ComponentViewRole {
pub const TAUT_DESCRIPTOR_CONTRACT: u32 = 1;
pub const TAUT_CODEC_CONTRACT: u32 = 1;
pub const TAUT_FACTS_FINGERPRINT: &'static str = "a57cbef92518d6583bd383e38a46187160c0d9700db6fc3a60832c0b5aba3fc2";
pub fn descriptor() -> &'static crate::resolved_graph::generated::cbor::descriptors::EnumDescriptor { let descriptor = _taut_metadata::ENUM_ComponentViewRole; descriptor.check(); descriptor }
}
impl MemberLookupStatus {
pub const TAUT_DESCRIPTOR_CONTRACT: u32 = 1;
pub const TAUT_CODEC_CONTRACT: u32 = 1;
pub const TAUT_FACTS_FINGERPRINT: &'static str = "85b40dfda890d04e3facb08ffe7739552037f63d045d6fdd13cde407453b4d29";
pub fn descriptor() -> &'static crate::resolved_graph::generated::cbor::descriptors::EnumDescriptor { let descriptor = _taut_metadata::ENUM_MemberLookupStatus; descriptor.check(); descriptor }
}
impl ComponentEdgeRole {
pub const TAUT_DESCRIPTOR_CONTRACT: u32 = 1;
pub const TAUT_CODEC_CONTRACT: u32 = 1;
pub const TAUT_FACTS_FINGERPRINT: &'static str = "a7a5273097cfc778ed12590b2006b058f125d37e21fd604d527ca73f766d9f62";
pub fn descriptor() -> &'static crate::resolved_graph::generated::cbor::descriptors::EnumDescriptor { let descriptor = _taut_metadata::ENUM_ComponentEdgeRole; descriptor.check(); descriptor }
}
impl Visibility {
pub const TAUT_DESCRIPTOR_CONTRACT: u32 = 1;
pub const TAUT_CODEC_CONTRACT: u32 = 1;
pub const TAUT_FACTS_FINGERPRINT: &'static str = "1a57b90e4c61bde76f31a99650937f25759708ab5b4154d940c0539cd0546d77";
pub fn descriptor() -> &'static crate::resolved_graph::generated::cbor::descriptors::EnumDescriptor { let descriptor = _taut_metadata::ENUM_Visibility; descriptor.check(); descriptor }
}
impl LookupMode {
pub const TAUT_DESCRIPTOR_CONTRACT: u32 = 1;
pub const TAUT_CODEC_CONTRACT: u32 = 1;
pub const TAUT_FACTS_FINGERPRINT: &'static str = "cebbeecc8a4045467a68ee2bbd9526efddd0081daea4e62e98adffb0db45ed39";
pub fn descriptor() -> &'static crate::resolved_graph::generated::cbor::descriptors::EnumDescriptor { let descriptor = _taut_metadata::ENUM_LookupMode; descriptor.check(); descriptor }
}
impl LookupOutcome {
pub const TAUT_DESCRIPTOR_CONTRACT: u32 = 1;
pub const TAUT_CODEC_CONTRACT: u32 = 1;
pub const TAUT_FACTS_FINGERPRINT: &'static str = "d89052c4861140bc998f06d124c0e012e7675102998ea984ccdfcd22434a3ace";
pub fn descriptor() -> &'static crate::resolved_graph::generated::cbor::descriptors::EnumDescriptor { let descriptor = _taut_metadata::ENUM_LookupOutcome; descriptor.check(); descriptor }
}
impl LookupUnavailableReason {
pub const TAUT_DESCRIPTOR_CONTRACT: u32 = 1;
pub const TAUT_CODEC_CONTRACT: u32 = 1;
pub const TAUT_FACTS_FINGERPRINT: &'static str = "86d7b2678a3092b756cb06eb23ae6aab286f34bcfd7d97439ae4ccc1d30ca0d8";
pub fn descriptor() -> &'static crate::resolved_graph::generated::cbor::descriptors::EnumDescriptor { let descriptor = _taut_metadata::ENUM_LookupUnavailableReason; descriptor.check(); descriptor }
}
impl NodeRef {
pub const TAUT_DESCRIPTOR_CONTRACT: u32 = 1;
pub const TAUT_CODEC_CONTRACT: u32 = 1;
pub const TAUT_FACTS_FINGERPRINT: &'static str = "be482e187ae75da69fca294483c491fad1c8f9e7bc8ab238732828530ce82333";
pub fn descriptor() -> &'static crate::resolved_graph::generated::cbor::descriptors::MessageDescriptor {
_taut_metadata::BINDING_NodeRef.descriptor()
}
pub fn taut_binding() -> &'static crate::resolved_graph::generated::cbor::descriptors::SchemaBinding<Self> { _taut_metadata::BINDING_NodeRef }
pub fn validate(&self) -> crate::resolved_graph::generated::validation::ValidationReport { self.validate_with_options(Default::default()) }
pub fn validate_with_options(&self, options: crate::resolved_graph::generated::validation::ValidationOptions) -> crate::resolved_graph::generated::validation::ValidationReport { crate::resolved_graph::generated::validation::validate_record(&Self::taut_binding().bind(self), options) }
pub fn is_valid(&self) -> bool { self.is_valid_with_options(Default::default()) }
pub fn is_valid_with_options(&self, options: crate::resolved_graph::generated::validation::ValidationOptions) -> bool { crate::resolved_graph::generated::validation::is_record_valid(&Self::taut_binding().bind(self), options) }
}
impl SourceRecord {
pub const TAUT_DESCRIPTOR_CONTRACT: u32 = 1;
pub const TAUT_CODEC_CONTRACT: u32 = 1;
pub const TAUT_FACTS_FINGERPRINT: &'static str = "9009b4074cffb62e7ed98ab3dd9dd312dad5b064ad49ef004c99114e0ca92010";
pub fn descriptor() -> &'static crate::resolved_graph::generated::cbor::descriptors::MessageDescriptor {
_taut_metadata::BINDING_SourceRecord.descriptor()
}
pub fn taut_binding() -> &'static crate::resolved_graph::generated::cbor::descriptors::SchemaBinding<Self> { _taut_metadata::BINDING_SourceRecord }
pub fn validate(&self) -> crate::resolved_graph::generated::validation::ValidationReport { self.validate_with_options(Default::default()) }
pub fn validate_with_options(&self, options: crate::resolved_graph::generated::validation::ValidationOptions) -> crate::resolved_graph::generated::validation::ValidationReport { crate::resolved_graph::generated::validation::validate_record(&Self::taut_binding().bind(self), options) }
pub fn is_valid(&self) -> bool { self.is_valid_with_options(Default::default()) }
pub fn is_valid_with_options(&self, options: crate::resolved_graph::generated::validation::ValidationOptions) -> bool { crate::resolved_graph::generated::validation::is_record_valid(&Self::taut_binding().bind(self), options) }
}
impl OriginRecord {
pub const TAUT_DESCRIPTOR_CONTRACT: u32 = 1;
pub const TAUT_CODEC_CONTRACT: u32 = 1;
pub const TAUT_FACTS_FINGERPRINT: &'static str = "8374cb8c3a744192c7977259983c242037012f2e7f0fb4157370692c06e46b0e";
pub fn descriptor() -> &'static crate::resolved_graph::generated::cbor::descriptors::MessageDescriptor {
_taut_metadata::BINDING_OriginRecord.descriptor()
}
pub fn taut_binding() -> &'static crate::resolved_graph::generated::cbor::descriptors::SchemaBinding<Self> { _taut_metadata::BINDING_OriginRecord }
pub fn validate(&self) -> crate::resolved_graph::generated::validation::ValidationReport { self.validate_with_options(Default::default()) }
pub fn validate_with_options(&self, options: crate::resolved_graph::generated::validation::ValidationOptions) -> crate::resolved_graph::generated::validation::ValidationReport { crate::resolved_graph::generated::validation::validate_record(&Self::taut_binding().bind(self), options) }
pub fn is_valid(&self) -> bool { self.is_valid_with_options(Default::default()) }
pub fn is_valid_with_options(&self, options: crate::resolved_graph::generated::validation::ValidationOptions) -> bool { crate::resolved_graph::generated::validation::is_record_valid(&Self::taut_binding().bind(self), options) }
}
impl NamePath {
pub const TAUT_DESCRIPTOR_CONTRACT: u32 = 1;
pub const TAUT_CODEC_CONTRACT: u32 = 1;
pub const TAUT_FACTS_FINGERPRINT: &'static str = "eda820baf16c4b93a23e3b2ce6cc88077e20594316ee315e2a10ccd009ed8359";
pub fn descriptor() -> &'static crate::resolved_graph::generated::cbor::descriptors::MessageDescriptor {
_taut_metadata::BINDING_NamePath.descriptor()
}
pub fn taut_binding() -> &'static crate::resolved_graph::generated::cbor::descriptors::SchemaBinding<Self> { _taut_metadata::BINDING_NamePath }
pub fn validate(&self) -> crate::resolved_graph::generated::validation::ValidationReport { self.validate_with_options(Default::default()) }
pub fn validate_with_options(&self, options: crate::resolved_graph::generated::validation::ValidationOptions) -> crate::resolved_graph::generated::validation::ValidationReport { crate::resolved_graph::generated::validation::validate_record(&Self::taut_binding().bind(self), options) }
pub fn is_valid(&self) -> bool { self.is_valid_with_options(Default::default()) }
pub fn is_valid_with_options(&self, options: crate::resolved_graph::generated::validation::ValidationOptions) -> bool { crate::resolved_graph::generated::validation::is_record_valid(&Self::taut_binding().bind(self), options) }
}
impl RootOutcome {
pub const TAUT_DESCRIPTOR_CONTRACT: u32 = 1;
pub const TAUT_CODEC_CONTRACT: u32 = 1;
pub const TAUT_FACTS_FINGERPRINT: &'static str = "459b96b175dce91d322dee143616b14fda5fc9de0b916e705461d136fe26d05d";
pub fn descriptor() -> &'static crate::resolved_graph::generated::cbor::descriptors::MessageDescriptor {
_taut_metadata::BINDING_RootOutcome.descriptor()
}
pub fn taut_binding() -> &'static crate::resolved_graph::generated::cbor::descriptors::SchemaBinding<Self> { _taut_metadata::BINDING_RootOutcome }
pub fn validate(&self) -> crate::resolved_graph::generated::validation::ValidationReport { self.validate_with_options(Default::default()) }
pub fn validate_with_options(&self, options: crate::resolved_graph::generated::validation::ValidationOptions) -> crate::resolved_graph::generated::validation::ValidationReport { crate::resolved_graph::generated::validation::validate_record(&Self::taut_binding().bind(self), options) }
pub fn is_valid(&self) -> bool { self.is_valid_with_options(Default::default()) }
pub fn is_valid_with_options(&self, options: crate::resolved_graph::generated::validation::ValidationOptions) -> bool { crate::resolved_graph::generated::validation::is_record_valid(&Self::taut_binding().bind(self), options) }
}
impl RelatedDiagnostic {
pub const TAUT_DESCRIPTOR_CONTRACT: u32 = 1;
pub const TAUT_CODEC_CONTRACT: u32 = 1;
pub const TAUT_FACTS_FINGERPRINT: &'static str = "f615c0f01d59a3094466045bc7c746e596cfcb39137525ad8a28a0f7c23b824f";
pub fn descriptor() -> &'static crate::resolved_graph::generated::cbor::descriptors::MessageDescriptor {
_taut_metadata::BINDING_RelatedDiagnostic.descriptor()
}
pub fn taut_binding() -> &'static crate::resolved_graph::generated::cbor::descriptors::SchemaBinding<Self> { _taut_metadata::BINDING_RelatedDiagnostic }
pub fn validate(&self) -> crate::resolved_graph::generated::validation::ValidationReport { self.validate_with_options(Default::default()) }
pub fn validate_with_options(&self, options: crate::resolved_graph::generated::validation::ValidationOptions) -> crate::resolved_graph::generated::validation::ValidationReport { crate::resolved_graph::generated::validation::validate_record(&Self::taut_binding().bind(self), options) }
pub fn is_valid(&self) -> bool { self.is_valid_with_options(Default::default()) }
pub fn is_valid_with_options(&self, options: crate::resolved_graph::generated::validation::ValidationOptions) -> bool { crate::resolved_graph::generated::validation::is_record_valid(&Self::taut_binding().bind(self), options) }
}
impl CandidateDiagnostic {
pub const TAUT_DESCRIPTOR_CONTRACT: u32 = 1;
pub const TAUT_CODEC_CONTRACT: u32 = 1;
pub const TAUT_FACTS_FINGERPRINT: &'static str = "8ce48da59350e1cc5100e328a32c29679a52cc0571d1c8c048efbbff4f966554";
pub fn descriptor() -> &'static crate::resolved_graph::generated::cbor::descriptors::MessageDescriptor {
_taut_metadata::BINDING_CandidateDiagnostic.descriptor()
}
pub fn taut_binding() -> &'static crate::resolved_graph::generated::cbor::descriptors::SchemaBinding<Self> { _taut_metadata::BINDING_CandidateDiagnostic }
pub fn validate(&self) -> crate::resolved_graph::generated::validation::ValidationReport { self.validate_with_options(Default::default()) }
pub fn validate_with_options(&self, options: crate::resolved_graph::generated::validation::ValidationOptions) -> crate::resolved_graph::generated::validation::ValidationReport { crate::resolved_graph::generated::validation::validate_record(&Self::taut_binding().bind(self), options) }
pub fn is_valid(&self) -> bool { self.is_valid_with_options(Default::default()) }
pub fn is_valid_with_options(&self, options: crate::resolved_graph::generated::validation::ValidationOptions) -> bool { crate::resolved_graph::generated::validation::is_record_valid(&Self::taut_binding().bind(self), options) }
}
impl DiagnosticRecord {
pub const TAUT_DESCRIPTOR_CONTRACT: u32 = 1;
pub const TAUT_CODEC_CONTRACT: u32 = 1;
pub const TAUT_FACTS_FINGERPRINT: &'static str = "156f30b81a22fcd22e083bc963078eb0e49870b023f865c3487a1be037f67fc0";
pub fn descriptor() -> &'static crate::resolved_graph::generated::cbor::descriptors::MessageDescriptor {
_taut_metadata::BINDING_DiagnosticRecord.descriptor()
}
pub fn taut_binding() -> &'static crate::resolved_graph::generated::cbor::descriptors::SchemaBinding<Self> { _taut_metadata::BINDING_DiagnosticRecord }
pub fn validate(&self) -> crate::resolved_graph::generated::validation::ValidationReport { self.validate_with_options(Default::default()) }
pub fn validate_with_options(&self, options: crate::resolved_graph::generated::validation::ValidationOptions) -> crate::resolved_graph::generated::validation::ValidationReport { crate::resolved_graph::generated::validation::validate_record(&Self::taut_binding().bind(self), options) }
pub fn is_valid(&self) -> bool { self.is_valid_with_options(Default::default()) }
pub fn is_valid_with_options(&self, options: crate::resolved_graph::generated::validation::ValidationOptions) -> bool { crate::resolved_graph::generated::validation::is_record_valid(&Self::taut_binding().bind(self), options) }
}
impl SequenceItems {
pub const TAUT_DESCRIPTOR_CONTRACT: u32 = 1;
pub const TAUT_CODEC_CONTRACT: u32 = 1;
pub const TAUT_FACTS_FINGERPRINT: &'static str = "a88e2dd2888bea8607f263f582a4e164b93b91d302789680a428baa5c91b74e0";
pub fn descriptor() -> &'static crate::resolved_graph::generated::cbor::descriptors::MessageDescriptor {
_taut_metadata::BINDING_SequenceItems.descriptor()
}
pub fn taut_binding() -> &'static crate::resolved_graph::generated::cbor::descriptors::SchemaBinding<Self> { _taut_metadata::BINDING_SequenceItems }
pub fn validate(&self) -> crate::resolved_graph::generated::validation::ValidationReport { self.validate_with_options(Default::default()) }
pub fn validate_with_options(&self, options: crate::resolved_graph::generated::validation::ValidationOptions) -> crate::resolved_graph::generated::validation::ValidationReport { crate::resolved_graph::generated::validation::validate_record(&Self::taut_binding().bind(self), options) }
pub fn is_valid(&self) -> bool { self.is_valid_with_options(Default::default()) }
pub fn is_valid_with_options(&self, options: crate::resolved_graph::generated::validation::ValidationOptions) -> bool { crate::resolved_graph::generated::validation::is_record_valid(&Self::taut_binding().bind(self), options) }
}
impl SequenceSlice {
pub const TAUT_DESCRIPTOR_CONTRACT: u32 = 1;
pub const TAUT_CODEC_CONTRACT: u32 = 1;
pub const TAUT_FACTS_FINGERPRINT: &'static str = "c1fb2ce82423b51f2fab45f2d565476802e58721b4da76e778941cc495a2a361";
pub fn descriptor() -> &'static crate::resolved_graph::generated::cbor::descriptors::MessageDescriptor {
_taut_metadata::BINDING_SequenceSlice.descriptor()
}
pub fn taut_binding() -> &'static crate::resolved_graph::generated::cbor::descriptors::SchemaBinding<Self> { _taut_metadata::BINDING_SequenceSlice }
pub fn validate(&self) -> crate::resolved_graph::generated::validation::ValidationReport { self.validate_with_options(Default::default()) }
pub fn validate_with_options(&self, options: crate::resolved_graph::generated::validation::ValidationOptions) -> crate::resolved_graph::generated::validation::ValidationReport { crate::resolved_graph::generated::validation::validate_record(&Self::taut_binding().bind(self), options) }
pub fn is_valid(&self) -> bool { self.is_valid_with_options(Default::default()) }
pub fn is_valid_with_options(&self, options: crate::resolved_graph::generated::validation::ValidationOptions) -> bool { crate::resolved_graph::generated::validation::is_record_valid(&Self::taut_binding().bind(self), options) }
}
impl SequenceConcat {
pub const TAUT_DESCRIPTOR_CONTRACT: u32 = 1;
pub const TAUT_CODEC_CONTRACT: u32 = 1;
pub const TAUT_FACTS_FINGERPRINT: &'static str = "9c54e35fec3bc49364e77d69148bce38d06b180d7b148cc4432b63e7d2769d6e";
pub fn descriptor() -> &'static crate::resolved_graph::generated::cbor::descriptors::MessageDescriptor {
_taut_metadata::BINDING_SequenceConcat.descriptor()
}
pub fn taut_binding() -> &'static crate::resolved_graph::generated::cbor::descriptors::SchemaBinding<Self> { _taut_metadata::BINDING_SequenceConcat }
pub fn validate(&self) -> crate::resolved_graph::generated::validation::ValidationReport { self.validate_with_options(Default::default()) }
pub fn validate_with_options(&self, options: crate::resolved_graph::generated::validation::ValidationOptions) -> crate::resolved_graph::generated::validation::ValidationReport { crate::resolved_graph::generated::validation::validate_record(&Self::taut_binding().bind(self), options) }
pub fn is_valid(&self) -> bool { self.is_valid_with_options(Default::default()) }
pub fn is_valid_with_options(&self, options: crate::resolved_graph::generated::validation::ValidationOptions) -> bool { crate::resolved_graph::generated::validation::is_record_valid(&Self::taut_binding().bind(self), options) }
}
impl SequenceRecord {
pub const TAUT_DESCRIPTOR_CONTRACT: u32 = 1;
pub const TAUT_CODEC_CONTRACT: u32 = 1;
pub const TAUT_FACTS_FINGERPRINT: &'static str = "6aaf2eb3f8593f48e835188b2470b6d435ceeb98b0fbdc2568ad396b548dc174";
pub fn descriptor() -> &'static crate::resolved_graph::generated::cbor::descriptors::MessageDescriptor {
_taut_metadata::BINDING_SequenceRecord.descriptor()
}
pub fn taut_binding() -> &'static crate::resolved_graph::generated::cbor::descriptors::SchemaBinding<Self> { _taut_metadata::BINDING_SequenceRecord }
pub fn validate(&self) -> crate::resolved_graph::generated::validation::ValidationReport { self.validate_with_options(Default::default()) }
pub fn validate_with_options(&self, options: crate::resolved_graph::generated::validation::ValidationOptions) -> crate::resolved_graph::generated::validation::ValidationReport { crate::resolved_graph::generated::validation::validate_record(&Self::taut_binding().bind(self), options) }
pub fn is_valid(&self) -> bool { self.is_valid_with_options(Default::default()) }
pub fn is_valid_with_options(&self, options: crate::resolved_graph::generated::validation::ValidationOptions) -> bool { crate::resolved_graph::generated::validation::is_record_valid(&Self::taut_binding().bind(self), options) }
}
impl WorldDetails {
pub const TAUT_DESCRIPTOR_CONTRACT: u32 = 1;
pub const TAUT_CODEC_CONTRACT: u32 = 1;
pub const TAUT_FACTS_FINGERPRINT: &'static str = "915be5ebf6bc66f3dfa7ce6103b8379cb5413ea6dcf262d2759dd34fe3d674f8";
pub fn descriptor() -> &'static crate::resolved_graph::generated::cbor::descriptors::MessageDescriptor {
_taut_metadata::BINDING_WorldDetails.descriptor()
}
pub fn taut_binding() -> &'static crate::resolved_graph::generated::cbor::descriptors::SchemaBinding<Self> { _taut_metadata::BINDING_WorldDetails }
pub fn validate(&self) -> crate::resolved_graph::generated::validation::ValidationReport { self.validate_with_options(Default::default()) }
pub fn validate_with_options(&self, options: crate::resolved_graph::generated::validation::ValidationOptions) -> crate::resolved_graph::generated::validation::ValidationReport { crate::resolved_graph::generated::validation::validate_record(&Self::taut_binding().bind(self), options) }
pub fn is_valid(&self) -> bool { self.is_valid_with_options(Default::default()) }
pub fn is_valid_with_options(&self, options: crate::resolved_graph::generated::validation::ValidationOptions) -> bool { crate::resolved_graph::generated::validation::is_record_valid(&Self::taut_binding().bind(self), options) }
}
impl CapturedLexicalScope {
pub const TAUT_DESCRIPTOR_CONTRACT: u32 = 1;
pub const TAUT_CODEC_CONTRACT: u32 = 1;
pub const TAUT_FACTS_FINGERPRINT: &'static str = "ba5fd035dbd647213967c16b7999705e1f9f890b043868d9f67f38a98edc7ce1";
pub fn descriptor() -> &'static crate::resolved_graph::generated::cbor::descriptors::MessageDescriptor {
_taut_metadata::BINDING_CapturedLexicalScope.descriptor()
}
pub fn taut_binding() -> &'static crate::resolved_graph::generated::cbor::descriptors::SchemaBinding<Self> { _taut_metadata::BINDING_CapturedLexicalScope }
pub fn validate(&self) -> crate::resolved_graph::generated::validation::ValidationReport { self.validate_with_options(Default::default()) }
pub fn validate_with_options(&self, options: crate::resolved_graph::generated::validation::ValidationOptions) -> crate::resolved_graph::generated::validation::ValidationReport { crate::resolved_graph::generated::validation::validate_record(&Self::taut_binding().bind(self), options) }
pub fn is_valid(&self) -> bool { self.is_valid_with_options(Default::default()) }
pub fn is_valid_with_options(&self, options: crate::resolved_graph::generated::validation::ValidationOptions) -> bool { crate::resolved_graph::generated::validation::is_record_valid(&Self::taut_binding().bind(self), options) }
}
impl ProjectionMember {
pub const TAUT_DESCRIPTOR_CONTRACT: u32 = 1;
pub const TAUT_CODEC_CONTRACT: u32 = 1;
pub const TAUT_FACTS_FINGERPRINT: &'static str = "7d5aa3cce433982853c31b53078218ff673a65a1a1667bbcb67da3c1bc524519";
pub fn descriptor() -> &'static crate::resolved_graph::generated::cbor::descriptors::MessageDescriptor {
_taut_metadata::BINDING_ProjectionMember.descriptor()
}
pub fn taut_binding() -> &'static crate::resolved_graph::generated::cbor::descriptors::SchemaBinding<Self> { _taut_metadata::BINDING_ProjectionMember }
pub fn validate(&self) -> crate::resolved_graph::generated::validation::ValidationReport { self.validate_with_options(Default::default()) }
pub fn validate_with_options(&self, options: crate::resolved_graph::generated::validation::ValidationOptions) -> crate::resolved_graph::generated::validation::ValidationReport { crate::resolved_graph::generated::validation::validate_record(&Self::taut_binding().bind(self), options) }
pub fn is_valid(&self) -> bool { self.is_valid_with_options(Default::default()) }
pub fn is_valid_with_options(&self, options: crate::resolved_graph::generated::validation::ValidationOptions) -> bool { crate::resolved_graph::generated::validation::is_record_valid(&Self::taut_binding().bind(self), options) }
}
impl ComponentViewRecord {
pub const TAUT_DESCRIPTOR_CONTRACT: u32 = 1;
pub const TAUT_CODEC_CONTRACT: u32 = 1;
pub const TAUT_FACTS_FINGERPRINT: &'static str = "2eb33377ce1a5e051dd5db20d827975da9d4b0c9580046553760ec4b95cda168";
pub fn descriptor() -> &'static crate::resolved_graph::generated::cbor::descriptors::MessageDescriptor {
_taut_metadata::BINDING_ComponentViewRecord.descriptor()
}
pub fn taut_binding() -> &'static crate::resolved_graph::generated::cbor::descriptors::SchemaBinding<Self> { _taut_metadata::BINDING_ComponentViewRecord }
pub fn validate(&self) -> crate::resolved_graph::generated::validation::ValidationReport { self.validate_with_options(Default::default()) }
pub fn validate_with_options(&self, options: crate::resolved_graph::generated::validation::ValidationOptions) -> crate::resolved_graph::generated::validation::ValidationReport { crate::resolved_graph::generated::validation::validate_record(&Self::taut_binding().bind(self), options) }
pub fn is_valid(&self) -> bool { self.is_valid_with_options(Default::default()) }
pub fn is_valid_with_options(&self, options: crate::resolved_graph::generated::validation::ValidationOptions) -> bool { crate::resolved_graph::generated::validation::is_record_valid(&Self::taut_binding().bind(self), options) }
}
impl ComponentEdgeRecord {
pub const TAUT_DESCRIPTOR_CONTRACT: u32 = 1;
pub const TAUT_CODEC_CONTRACT: u32 = 1;
pub const TAUT_FACTS_FINGERPRINT: &'static str = "8c3bb839a26a33f99a055a5179319b1112717395cd9c068ae5b334f97d26a3ce";
pub fn descriptor() -> &'static crate::resolved_graph::generated::cbor::descriptors::MessageDescriptor {
_taut_metadata::BINDING_ComponentEdgeRecord.descriptor()
}
pub fn taut_binding() -> &'static crate::resolved_graph::generated::cbor::descriptors::SchemaBinding<Self> { _taut_metadata::BINDING_ComponentEdgeRecord }
pub fn validate(&self) -> crate::resolved_graph::generated::validation::ValidationReport { self.validate_with_options(Default::default()) }
pub fn validate_with_options(&self, options: crate::resolved_graph::generated::validation::ValidationOptions) -> crate::resolved_graph::generated::validation::ValidationReport { crate::resolved_graph::generated::validation::validate_record(&Self::taut_binding().bind(self), options) }
pub fn is_valid(&self) -> bool { self.is_valid_with_options(Default::default()) }
pub fn is_valid_with_options(&self, options: crate::resolved_graph::generated::validation::ValidationOptions) -> bool { crate::resolved_graph::generated::validation::is_record_valid(&Self::taut_binding().bind(self), options) }
}
impl LookupRecord {
pub const TAUT_DESCRIPTOR_CONTRACT: u32 = 1;
pub const TAUT_CODEC_CONTRACT: u32 = 1;
pub const TAUT_FACTS_FINGERPRINT: &'static str = "07d3818d69544d4c60a509c8f8e030318f4257950115554ded14128fe7b2f339";
pub fn descriptor() -> &'static crate::resolved_graph::generated::cbor::descriptors::MessageDescriptor {
_taut_metadata::BINDING_LookupRecord.descriptor()
}
pub fn taut_binding() -> &'static crate::resolved_graph::generated::cbor::descriptors::SchemaBinding<Self> { _taut_metadata::BINDING_LookupRecord }
pub fn validate(&self) -> crate::resolved_graph::generated::validation::ValidationReport { self.validate_with_options(Default::default()) }
pub fn validate_with_options(&self, options: crate::resolved_graph::generated::validation::ValidationOptions) -> crate::resolved_graph::generated::validation::ValidationReport { crate::resolved_graph::generated::validation::validate_record(&Self::taut_binding().bind(self), options) }
pub fn is_valid(&self) -> bool { self.is_valid_with_options(Default::default()) }
pub fn is_valid_with_options(&self, options: crate::resolved_graph::generated::validation::ValidationOptions) -> bool { crate::resolved_graph::generated::validation::is_record_valid(&Self::taut_binding().bind(self), options) }
}
impl ResourceDetails {
pub const TAUT_DESCRIPTOR_CONTRACT: u32 = 1;
pub const TAUT_CODEC_CONTRACT: u32 = 1;
pub const TAUT_FACTS_FINGERPRINT: &'static str = "d92386bc97875d8cbf63b435203db967cfcec08c06efdb1a3f03db198a27ca8b";
pub fn descriptor() -> &'static crate::resolved_graph::generated::cbor::descriptors::MessageDescriptor {
_taut_metadata::BINDING_ResourceDetails.descriptor()
}
pub fn taut_binding() -> &'static crate::resolved_graph::generated::cbor::descriptors::SchemaBinding<Self> { _taut_metadata::BINDING_ResourceDetails }
pub fn validate(&self) -> crate::resolved_graph::generated::validation::ValidationReport { self.validate_with_options(Default::default()) }
pub fn validate_with_options(&self, options: crate::resolved_graph::generated::validation::ValidationOptions) -> crate::resolved_graph::generated::validation::ValidationReport { crate::resolved_graph::generated::validation::validate_record(&Self::taut_binding().bind(self), options) }
pub fn is_valid(&self) -> bool { self.is_valid_with_options(Default::default()) }
pub fn is_valid_with_options(&self, options: crate::resolved_graph::generated::validation::ValidationOptions) -> bool { crate::resolved_graph::generated::validation::is_record_valid(&Self::taut_binding().bind(self), options) }
}
impl RelationDetails {
pub const TAUT_DESCRIPTOR_CONTRACT: u32 = 1;
pub const TAUT_CODEC_CONTRACT: u32 = 1;
pub const TAUT_FACTS_FINGERPRINT: &'static str = "5e15c3f895c783e2e12490e7343e4aa89592508dac745cb2484de768285ebcfe";
pub fn descriptor() -> &'static crate::resolved_graph::generated::cbor::descriptors::MessageDescriptor {
_taut_metadata::BINDING_RelationDetails.descriptor()
}
pub fn taut_binding() -> &'static crate::resolved_graph::generated::cbor::descriptors::SchemaBinding<Self> { _taut_metadata::BINDING_RelationDetails }
pub fn validate(&self) -> crate::resolved_graph::generated::validation::ValidationReport { self.validate_with_options(Default::default()) }
pub fn validate_with_options(&self, options: crate::resolved_graph::generated::validation::ValidationOptions) -> crate::resolved_graph::generated::validation::ValidationReport { crate::resolved_graph::generated::validation::validate_record(&Self::taut_binding().bind(self), options) }
pub fn is_valid(&self) -> bool { self.is_valid_with_options(Default::default()) }
pub fn is_valid_with_options(&self, options: crate::resolved_graph::generated::validation::ValidationOptions) -> bool { crate::resolved_graph::generated::validation::is_record_valid(&Self::taut_binding().bind(self), options) }
}
impl TypeDetails {
pub const TAUT_DESCRIPTOR_CONTRACT: u32 = 1;
pub const TAUT_CODEC_CONTRACT: u32 = 1;
pub const TAUT_FACTS_FINGERPRINT: &'static str = "b2997f2e42bde3732a4a8ff16cf84710d023550e4ff1da3d5c15d67c3a0c33b4";
pub fn descriptor() -> &'static crate::resolved_graph::generated::cbor::descriptors::MessageDescriptor {
_taut_metadata::BINDING_TypeDetails.descriptor()
}
pub fn taut_binding() -> &'static crate::resolved_graph::generated::cbor::descriptors::SchemaBinding<Self> { _taut_metadata::BINDING_TypeDetails }
pub fn validate(&self) -> crate::resolved_graph::generated::validation::ValidationReport { self.validate_with_options(Default::default()) }
pub fn validate_with_options(&self, options: crate::resolved_graph::generated::validation::ValidationOptions) -> crate::resolved_graph::generated::validation::ValidationReport { crate::resolved_graph::generated::validation::validate_record(&Self::taut_binding().bind(self), options) }
pub fn is_valid(&self) -> bool { self.is_valid_with_options(Default::default()) }
pub fn is_valid_with_options(&self, options: crate::resolved_graph::generated::validation::ValidationOptions) -> bool { crate::resolved_graph::generated::validation::is_record_valid(&Self::taut_binding().bind(self), options) }
}
impl FieldDetails {
pub const TAUT_DESCRIPTOR_CONTRACT: u32 = 1;
pub const TAUT_CODEC_CONTRACT: u32 = 1;
pub const TAUT_FACTS_FINGERPRINT: &'static str = "0857ab6f942bcc783ea015971514f352b467ef17c0f7e27d227e08cf2a4b9e14";
pub fn descriptor() -> &'static crate::resolved_graph::generated::cbor::descriptors::MessageDescriptor {
_taut_metadata::BINDING_FieldDetails.descriptor()
}
pub fn taut_binding() -> &'static crate::resolved_graph::generated::cbor::descriptors::SchemaBinding<Self> { _taut_metadata::BINDING_FieldDetails }
pub fn validate(&self) -> crate::resolved_graph::generated::validation::ValidationReport { self.validate_with_options(Default::default()) }
pub fn validate_with_options(&self, options: crate::resolved_graph::generated::validation::ValidationOptions) -> crate::resolved_graph::generated::validation::ValidationReport { crate::resolved_graph::generated::validation::validate_record(&Self::taut_binding().bind(self), options) }
pub fn is_valid(&self) -> bool { self.is_valid_with_options(Default::default()) }
pub fn is_valid_with_options(&self, options: crate::resolved_graph::generated::validation::ValidationOptions) -> bool { crate::resolved_graph::generated::validation::is_record_valid(&Self::taut_binding().bind(self), options) }
}
impl CallableDetails {
pub const TAUT_DESCRIPTOR_CONTRACT: u32 = 1;
pub const TAUT_CODEC_CONTRACT: u32 = 1;
pub const TAUT_FACTS_FINGERPRINT: &'static str = "bb179cf5578c5a33b8d2611ab0de813ff86078fc979847568bc3b9af3958c6fd";
pub fn descriptor() -> &'static crate::resolved_graph::generated::cbor::descriptors::MessageDescriptor {
_taut_metadata::BINDING_CallableDetails.descriptor()
}
pub fn taut_binding() -> &'static crate::resolved_graph::generated::cbor::descriptors::SchemaBinding<Self> { _taut_metadata::BINDING_CallableDetails }
pub fn validate(&self) -> crate::resolved_graph::generated::validation::ValidationReport { self.validate_with_options(Default::default()) }
pub fn validate_with_options(&self, options: crate::resolved_graph::generated::validation::ValidationOptions) -> crate::resolved_graph::generated::validation::ValidationReport { crate::resolved_graph::generated::validation::validate_record(&Self::taut_binding().bind(self), options) }
pub fn is_valid(&self) -> bool { self.is_valid_with_options(Default::default()) }
pub fn is_valid_with_options(&self, options: crate::resolved_graph::generated::validation::ValidationOptions) -> bool { crate::resolved_graph::generated::validation::is_record_valid(&Self::taut_binding().bind(self), options) }
}
impl ConceptDetails {
pub const TAUT_DESCRIPTOR_CONTRACT: u32 = 1;
pub const TAUT_CODEC_CONTRACT: u32 = 1;
pub const TAUT_FACTS_FINGERPRINT: &'static str = "d56b3154b8f0cbe215de1a2b58332816b8d88ef86794484d801d37ac3e071b59";
pub fn descriptor() -> &'static crate::resolved_graph::generated::cbor::descriptors::MessageDescriptor {
_taut_metadata::BINDING_ConceptDetails.descriptor()
}
pub fn taut_binding() -> &'static crate::resolved_graph::generated::cbor::descriptors::SchemaBinding<Self> { _taut_metadata::BINDING_ConceptDetails }
pub fn validate(&self) -> crate::resolved_graph::generated::validation::ValidationReport { self.validate_with_options(Default::default()) }
pub fn validate_with_options(&self, options: crate::resolved_graph::generated::validation::ValidationOptions) -> crate::resolved_graph::generated::validation::ValidationReport { crate::resolved_graph::generated::validation::validate_record(&Self::taut_binding().bind(self), options) }
pub fn is_valid(&self) -> bool { self.is_valid_with_options(Default::default()) }
pub fn is_valid_with_options(&self, options: crate::resolved_graph::generated::validation::ValidationOptions) -> bool { crate::resolved_graph::generated::validation::is_record_valid(&Self::taut_binding().bind(self), options) }
}
impl DeclarationRecord {
pub const TAUT_DESCRIPTOR_CONTRACT: u32 = 1;
pub const TAUT_CODEC_CONTRACT: u32 = 1;
pub const TAUT_FACTS_FINGERPRINT: &'static str = "0c44a9742cbf82d7da770749485fce8df0c16ba3c721c87cad41d0c6468b7ca4";
pub fn descriptor() -> &'static crate::resolved_graph::generated::cbor::descriptors::MessageDescriptor {
_taut_metadata::BINDING_DeclarationRecord.descriptor()
}
pub fn taut_binding() -> &'static crate::resolved_graph::generated::cbor::descriptors::SchemaBinding<Self> { _taut_metadata::BINDING_DeclarationRecord }
pub fn validate(&self) -> crate::resolved_graph::generated::validation::ValidationReport { self.validate_with_options(Default::default()) }
pub fn validate_with_options(&self, options: crate::resolved_graph::generated::validation::ValidationOptions) -> crate::resolved_graph::generated::validation::ValidationReport { crate::resolved_graph::generated::validation::validate_record(&Self::taut_binding().bind(self), options) }
pub fn is_valid(&self) -> bool { self.is_valid_with_options(Default::default()) }
pub fn is_valid_with_options(&self, options: crate::resolved_graph::generated::validation::ValidationOptions) -> bool { crate::resolved_graph::generated::validation::is_record_valid(&Self::taut_binding().bind(self), options) }
}
impl BindingRecord {
pub const TAUT_DESCRIPTOR_CONTRACT: u32 = 1;
pub const TAUT_CODEC_CONTRACT: u32 = 1;
pub const TAUT_FACTS_FINGERPRINT: &'static str = "21d76f139549fe3ba6b20e66c34da188f07d478c23689b481412feb0e292391c";
pub fn descriptor() -> &'static crate::resolved_graph::generated::cbor::descriptors::MessageDescriptor {
_taut_metadata::BINDING_BindingRecord.descriptor()
}
pub fn taut_binding() -> &'static crate::resolved_graph::generated::cbor::descriptors::SchemaBinding<Self> { _taut_metadata::BINDING_BindingRecord }
pub fn validate(&self) -> crate::resolved_graph::generated::validation::ValidationReport { self.validate_with_options(Default::default()) }
pub fn validate_with_options(&self, options: crate::resolved_graph::generated::validation::ValidationOptions) -> crate::resolved_graph::generated::validation::ValidationReport { crate::resolved_graph::generated::validation::validate_record(&Self::taut_binding().bind(self), options) }
pub fn is_valid(&self) -> bool { self.is_valid_with_options(Default::default()) }
pub fn is_valid_with_options(&self, options: crate::resolved_graph::generated::validation::ValidationOptions) -> bool { crate::resolved_graph::generated::validation::is_record_valid(&Self::taut_binding().bind(self), options) }
}
impl TargetAttachmentRecord {
pub const TAUT_DESCRIPTOR_CONTRACT: u32 = 1;
pub const TAUT_CODEC_CONTRACT: u32 = 1;
pub const TAUT_FACTS_FINGERPRINT: &'static str = "4de38a321dd084c41a13363e34f12f1153890952db2735e998456d812cd871ff";
pub fn descriptor() -> &'static crate::resolved_graph::generated::cbor::descriptors::MessageDescriptor {
_taut_metadata::BINDING_TargetAttachmentRecord.descriptor()
}
pub fn taut_binding() -> &'static crate::resolved_graph::generated::cbor::descriptors::SchemaBinding<Self> { _taut_metadata::BINDING_TargetAttachmentRecord }
pub fn validate(&self) -> crate::resolved_graph::generated::validation::ValidationReport { self.validate_with_options(Default::default()) }
pub fn validate_with_options(&self, options: crate::resolved_graph::generated::validation::ValidationOptions) -> crate::resolved_graph::generated::validation::ValidationReport { crate::resolved_graph::generated::validation::validate_record(&Self::taut_binding().bind(self), options) }
pub fn is_valid(&self) -> bool { self.is_valid_with_options(Default::default()) }
pub fn is_valid_with_options(&self, options: crate::resolved_graph::generated::validation::ValidationOptions) -> bool { crate::resolved_graph::generated::validation::is_record_valid(&Self::taut_binding().bind(self), options) }
}
impl NameExpressionDetails {
pub const TAUT_DESCRIPTOR_CONTRACT: u32 = 1;
pub const TAUT_CODEC_CONTRACT: u32 = 1;
pub const TAUT_FACTS_FINGERPRINT: &'static str = "9bbec53ee6c29d8777286d0ea940d912d4d0dd355e1ea7e2d6efe951b373dc7d";
pub fn descriptor() -> &'static crate::resolved_graph::generated::cbor::descriptors::MessageDescriptor {
_taut_metadata::BINDING_NameExpressionDetails.descriptor()
}
pub fn taut_binding() -> &'static crate::resolved_graph::generated::cbor::descriptors::SchemaBinding<Self> { _taut_metadata::BINDING_NameExpressionDetails }
pub fn validate(&self) -> crate::resolved_graph::generated::validation::ValidationReport { self.validate_with_options(Default::default()) }
pub fn validate_with_options(&self, options: crate::resolved_graph::generated::validation::ValidationOptions) -> crate::resolved_graph::generated::validation::ValidationReport { crate::resolved_graph::generated::validation::validate_record(&Self::taut_binding().bind(self), options) }
pub fn is_valid(&self) -> bool { self.is_valid_with_options(Default::default()) }
pub fn is_valid_with_options(&self, options: crate::resolved_graph::generated::validation::ValidationOptions) -> bool { crate::resolved_graph::generated::validation::is_record_valid(&Self::taut_binding().bind(self), options) }
}
impl CallExpressionDetails {
pub const TAUT_DESCRIPTOR_CONTRACT: u32 = 1;
pub const TAUT_CODEC_CONTRACT: u32 = 1;
pub const TAUT_FACTS_FINGERPRINT: &'static str = "e138e310ba9f27a56dac3be5b5a5b7b214b271308209ef07b854703be1653ead";
pub fn descriptor() -> &'static crate::resolved_graph::generated::cbor::descriptors::MessageDescriptor {
_taut_metadata::BINDING_CallExpressionDetails.descriptor()
}
pub fn taut_binding() -> &'static crate::resolved_graph::generated::cbor::descriptors::SchemaBinding<Self> { _taut_metadata::BINDING_CallExpressionDetails }
pub fn validate(&self) -> crate::resolved_graph::generated::validation::ValidationReport { self.validate_with_options(Default::default()) }
pub fn validate_with_options(&self, options: crate::resolved_graph::generated::validation::ValidationOptions) -> crate::resolved_graph::generated::validation::ValidationReport { crate::resolved_graph::generated::validation::validate_record(&Self::taut_binding().bind(self), options) }
pub fn is_valid(&self) -> bool { self.is_valid_with_options(Default::default()) }
pub fn is_valid_with_options(&self, options: crate::resolved_graph::generated::validation::ValidationOptions) -> bool { crate::resolved_graph::generated::validation::is_record_valid(&Self::taut_binding().bind(self), options) }
}
impl ConceptExpressionDetails {
pub const TAUT_DESCRIPTOR_CONTRACT: u32 = 1;
pub const TAUT_CODEC_CONTRACT: u32 = 1;
pub const TAUT_FACTS_FINGERPRINT: &'static str = "d5f95694d48fc28df3356dac0daeb4cace60ee189d969ae41d57a80bed565034";
pub fn descriptor() -> &'static crate::resolved_graph::generated::cbor::descriptors::MessageDescriptor {
_taut_metadata::BINDING_ConceptExpressionDetails.descriptor()
}
pub fn taut_binding() -> &'static crate::resolved_graph::generated::cbor::descriptors::SchemaBinding<Self> { _taut_metadata::BINDING_ConceptExpressionDetails }
pub fn validate(&self) -> crate::resolved_graph::generated::validation::ValidationReport { self.validate_with_options(Default::default()) }
pub fn validate_with_options(&self, options: crate::resolved_graph::generated::validation::ValidationOptions) -> crate::resolved_graph::generated::validation::ValidationReport { crate::resolved_graph::generated::validation::validate_record(&Self::taut_binding().bind(self), options) }
pub fn is_valid(&self) -> bool { self.is_valid_with_options(Default::default()) }
pub fn is_valid_with_options(&self, options: crate::resolved_graph::generated::validation::ValidationOptions) -> bool { crate::resolved_graph::generated::validation::is_record_valid(&Self::taut_binding().bind(self), options) }
}
impl LiteralExpressionDetails {
pub const TAUT_DESCRIPTOR_CONTRACT: u32 = 1;
pub const TAUT_CODEC_CONTRACT: u32 = 1;
pub const TAUT_FACTS_FINGERPRINT: &'static str = "4a7546740443853758fed8e5240c85b24182542c79472f1657dafe5141bf397d";
pub fn descriptor() -> &'static crate::resolved_graph::generated::cbor::descriptors::MessageDescriptor {
_taut_metadata::BINDING_LiteralExpressionDetails.descriptor()
}
pub fn taut_binding() -> &'static crate::resolved_graph::generated::cbor::descriptors::SchemaBinding<Self> { _taut_metadata::BINDING_LiteralExpressionDetails }
pub fn validate(&self) -> crate::resolved_graph::generated::validation::ValidationReport { self.validate_with_options(Default::default()) }
pub fn validate_with_options(&self, options: crate::resolved_graph::generated::validation::ValidationOptions) -> crate::resolved_graph::generated::validation::ValidationReport { crate::resolved_graph::generated::validation::validate_record(&Self::taut_binding().bind(self), options) }
pub fn is_valid(&self) -> bool { self.is_valid_with_options(Default::default()) }
pub fn is_valid_with_options(&self, options: crate::resolved_graph::generated::validation::ValidationOptions) -> bool { crate::resolved_graph::generated::validation::is_record_valid(&Self::taut_binding().bind(self), options) }
}
impl ValidationExpressionDetails {
pub const TAUT_DESCRIPTOR_CONTRACT: u32 = 1;
pub const TAUT_CODEC_CONTRACT: u32 = 1;
pub const TAUT_FACTS_FINGERPRINT: &'static str = "59307d76ecf8b9a77e5efb2a2a241dfb1dc981425f6d55547049d1ae8feb78ea";
pub fn descriptor() -> &'static crate::resolved_graph::generated::cbor::descriptors::MessageDescriptor {
_taut_metadata::BINDING_ValidationExpressionDetails.descriptor()
}
pub fn taut_binding() -> &'static crate::resolved_graph::generated::cbor::descriptors::SchemaBinding<Self> { _taut_metadata::BINDING_ValidationExpressionDetails }
pub fn validate(&self) -> crate::resolved_graph::generated::validation::ValidationReport { self.validate_with_options(Default::default()) }
pub fn validate_with_options(&self, options: crate::resolved_graph::generated::validation::ValidationOptions) -> crate::resolved_graph::generated::validation::ValidationReport { crate::resolved_graph::generated::validation::validate_record(&Self::taut_binding().bind(self), options) }
pub fn is_valid(&self) -> bool { self.is_valid_with_options(Default::default()) }
pub fn is_valid_with_options(&self, options: crate::resolved_graph::generated::validation::ValidationOptions) -> bool { crate::resolved_graph::generated::validation::is_record_valid(&Self::taut_binding().bind(self), options) }
}
impl ExpressionRecord {
pub const TAUT_DESCRIPTOR_CONTRACT: u32 = 1;
pub const TAUT_CODEC_CONTRACT: u32 = 1;
pub const TAUT_FACTS_FINGERPRINT: &'static str = "2557610058d79c5b02b27f814f226832e24f9eaba8a91d20518a145f1f17cd1b";
pub fn descriptor() -> &'static crate::resolved_graph::generated::cbor::descriptors::MessageDescriptor {
_taut_metadata::BINDING_ExpressionRecord.descriptor()
}
pub fn taut_binding() -> &'static crate::resolved_graph::generated::cbor::descriptors::SchemaBinding<Self> { _taut_metadata::BINDING_ExpressionRecord }
pub fn validate(&self) -> crate::resolved_graph::generated::validation::ValidationReport { self.validate_with_options(Default::default()) }
pub fn validate_with_options(&self, options: crate::resolved_graph::generated::validation::ValidationOptions) -> crate::resolved_graph::generated::validation::ValidationReport { crate::resolved_graph::generated::validation::validate_record(&Self::taut_binding().bind(self), options) }
pub fn is_valid(&self) -> bool { self.is_valid_with_options(Default::default()) }
pub fn is_valid_with_options(&self, options: crate::resolved_graph::generated::validation::ValidationOptions) -> bool { crate::resolved_graph::generated::validation::is_record_valid(&Self::taut_binding().bind(self), options) }
}
impl CallArgumentRecord {
pub const TAUT_DESCRIPTOR_CONTRACT: u32 = 1;
pub const TAUT_CODEC_CONTRACT: u32 = 1;
pub const TAUT_FACTS_FINGERPRINT: &'static str = "45a9a859b2073b4c23241bc75f50c500f2e9a93f39c1ca3a85ee52ed93914d48";
pub fn descriptor() -> &'static crate::resolved_graph::generated::cbor::descriptors::MessageDescriptor {
_taut_metadata::BINDING_CallArgumentRecord.descriptor()
}
pub fn taut_binding() -> &'static crate::resolved_graph::generated::cbor::descriptors::SchemaBinding<Self> { _taut_metadata::BINDING_CallArgumentRecord }
pub fn validate(&self) -> crate::resolved_graph::generated::validation::ValidationReport { self.validate_with_options(Default::default()) }
pub fn validate_with_options(&self, options: crate::resolved_graph::generated::validation::ValidationOptions) -> crate::resolved_graph::generated::validation::ValidationReport { crate::resolved_graph::generated::validation::validate_record(&Self::taut_binding().bind(self), options) }
pub fn is_valid(&self) -> bool { self.is_valid_with_options(Default::default()) }
pub fn is_valid_with_options(&self, options: crate::resolved_graph::generated::validation::ValidationOptions) -> bool { crate::resolved_graph::generated::validation::is_record_valid(&Self::taut_binding().bind(self), options) }
}
impl SyntaxRecord {
pub const TAUT_DESCRIPTOR_CONTRACT: u32 = 1;
pub const TAUT_CODEC_CONTRACT: u32 = 1;
pub const TAUT_FACTS_FINGERPRINT: &'static str = "44eab093be7f5425279b00c170cc2c6b1e62dffd15ffa5f65e8cdab8fbff668b";
pub fn descriptor() -> &'static crate::resolved_graph::generated::cbor::descriptors::MessageDescriptor {
_taut_metadata::BINDING_SyntaxRecord.descriptor()
}
pub fn taut_binding() -> &'static crate::resolved_graph::generated::cbor::descriptors::SchemaBinding<Self> { _taut_metadata::BINDING_SyntaxRecord }
pub fn validate(&self) -> crate::resolved_graph::generated::validation::ValidationReport { self.validate_with_options(Default::default()) }
pub fn validate_with_options(&self, options: crate::resolved_graph::generated::validation::ValidationOptions) -> crate::resolved_graph::generated::validation::ValidationReport { crate::resolved_graph::generated::validation::validate_record(&Self::taut_binding().bind(self), options) }
pub fn is_valid(&self) -> bool { self.is_valid_with_options(Default::default()) }
pub fn is_valid_with_options(&self, options: crate::resolved_graph::generated::validation::ValidationOptions) -> bool { crate::resolved_graph::generated::validation::is_record_valid(&Self::taut_binding().bind(self), options) }
}
impl RequirementRecord {
pub const TAUT_DESCRIPTOR_CONTRACT: u32 = 1;
pub const TAUT_CODEC_CONTRACT: u32 = 1;
pub const TAUT_FACTS_FINGERPRINT: &'static str = "36148933d6775505d585e61ee645eed875e4f9a17b599da7581043e5202a95ad";
pub fn descriptor() -> &'static crate::resolved_graph::generated::cbor::descriptors::MessageDescriptor {
_taut_metadata::BINDING_RequirementRecord.descriptor()
}
pub fn taut_binding() -> &'static crate::resolved_graph::generated::cbor::descriptors::SchemaBinding<Self> { _taut_metadata::BINDING_RequirementRecord }
pub fn validate(&self) -> crate::resolved_graph::generated::validation::ValidationReport { self.validate_with_options(Default::default()) }
pub fn validate_with_options(&self, options: crate::resolved_graph::generated::validation::ValidationOptions) -> crate::resolved_graph::generated::validation::ValidationReport { crate::resolved_graph::generated::validation::validate_record(&Self::taut_binding().bind(self), options) }
pub fn is_valid(&self) -> bool { self.is_valid_with_options(Default::default()) }
pub fn is_valid_with_options(&self, options: crate::resolved_graph::generated::validation::ValidationOptions) -> bool { crate::resolved_graph::generated::validation::is_record_valid(&Self::taut_binding().bind(self), options) }
}
impl ValueTypeRecord {
pub const TAUT_DESCRIPTOR_CONTRACT: u32 = 1;
pub const TAUT_CODEC_CONTRACT: u32 = 1;
pub const TAUT_FACTS_FINGERPRINT: &'static str = "c5748257a3ce826bcca7d76ad8a57201e9dd4082987ea7b111a2f2be1aca0d0e";
pub fn descriptor() -> &'static crate::resolved_graph::generated::cbor::descriptors::MessageDescriptor {
_taut_metadata::BINDING_ValueTypeRecord.descriptor()
}
pub fn taut_binding() -> &'static crate::resolved_graph::generated::cbor::descriptors::SchemaBinding<Self> { _taut_metadata::BINDING_ValueTypeRecord }
pub fn validate(&self) -> crate::resolved_graph::generated::validation::ValidationReport { self.validate_with_options(Default::default()) }
pub fn validate_with_options(&self, options: crate::resolved_graph::generated::validation::ValidationOptions) -> crate::resolved_graph::generated::validation::ValidationReport { crate::resolved_graph::generated::validation::validate_record(&Self::taut_binding().bind(self), options) }
pub fn is_valid(&self) -> bool { self.is_valid_with_options(Default::default()) }
pub fn is_valid_with_options(&self, options: crate::resolved_graph::generated::validation::ValidationOptions) -> bool { crate::resolved_graph::generated::validation::is_record_valid(&Self::taut_binding().bind(self), options) }
}
impl ListValueDetails {
pub const TAUT_DESCRIPTOR_CONTRACT: u32 = 1;
pub const TAUT_CODEC_CONTRACT: u32 = 1;
pub const TAUT_FACTS_FINGERPRINT: &'static str = "6e6af8475f675573b865a8593d05af9b1c8adfde40b728b54c09bbc8554a7792";
pub fn descriptor() -> &'static crate::resolved_graph::generated::cbor::descriptors::MessageDescriptor {
_taut_metadata::BINDING_ListValueDetails.descriptor()
}
pub fn taut_binding() -> &'static crate::resolved_graph::generated::cbor::descriptors::SchemaBinding<Self> { _taut_metadata::BINDING_ListValueDetails }
pub fn validate(&self) -> crate::resolved_graph::generated::validation::ValidationReport { self.validate_with_options(Default::default()) }
pub fn validate_with_options(&self, options: crate::resolved_graph::generated::validation::ValidationOptions) -> crate::resolved_graph::generated::validation::ValidationReport { crate::resolved_graph::generated::validation::validate_record(&Self::taut_binding().bind(self), options) }
pub fn is_valid(&self) -> bool { self.is_valid_with_options(Default::default()) }
pub fn is_valid_with_options(&self, options: crate::resolved_graph::generated::validation::ValidationOptions) -> bool { crate::resolved_graph::generated::validation::is_record_valid(&Self::taut_binding().bind(self), options) }
}
impl DecimalLiteralDetails {
pub const TAUT_DESCRIPTOR_CONTRACT: u32 = 1;
pub const TAUT_CODEC_CONTRACT: u32 = 1;
pub const TAUT_FACTS_FINGERPRINT: &'static str = "106d7c51d8fae959d33c4278b77109a14a224a90e69e53533b9146930425c307";
pub fn descriptor() -> &'static crate::resolved_graph::generated::cbor::descriptors::MessageDescriptor {
_taut_metadata::BINDING_DecimalLiteralDetails.descriptor()
}
pub fn taut_binding() -> &'static crate::resolved_graph::generated::cbor::descriptors::SchemaBinding<Self> { _taut_metadata::BINDING_DecimalLiteralDetails }
pub fn validate(&self) -> crate::resolved_graph::generated::validation::ValidationReport { self.validate_with_options(Default::default()) }
pub fn validate_with_options(&self, options: crate::resolved_graph::generated::validation::ValidationOptions) -> crate::resolved_graph::generated::validation::ValidationReport { crate::resolved_graph::generated::validation::validate_record(&Self::taut_binding().bind(self), options) }
pub fn is_valid(&self) -> bool { self.is_valid_with_options(Default::default()) }
pub fn is_valid_with_options(&self, options: crate::resolved_graph::generated::validation::ValidationOptions) -> bool { crate::resolved_graph::generated::validation::is_record_valid(&Self::taut_binding().bind(self), options) }
}
impl NullLiteralDetails {
pub const TAUT_DESCRIPTOR_CONTRACT: u32 = 1;
pub const TAUT_CODEC_CONTRACT: u32 = 1;
pub const TAUT_FACTS_FINGERPRINT: &'static str = "1181493e5ad61bf79958870c1ea44bc68fab5aa1bb5d026372bf21b10c7036b6";
pub fn descriptor() -> &'static crate::resolved_graph::generated::cbor::descriptors::MessageDescriptor {
_taut_metadata::BINDING_NullLiteralDetails.descriptor()
}
pub fn taut_binding() -> &'static crate::resolved_graph::generated::cbor::descriptors::SchemaBinding<Self> { _taut_metadata::BINDING_NullLiteralDetails }
pub fn validate(&self) -> crate::resolved_graph::generated::validation::ValidationReport { self.validate_with_options(Default::default()) }
pub fn validate_with_options(&self, options: crate::resolved_graph::generated::validation::ValidationOptions) -> crate::resolved_graph::generated::validation::ValidationReport { crate::resolved_graph::generated::validation::validate_record(&Self::taut_binding().bind(self), options) }
pub fn is_valid(&self) -> bool { self.is_valid_with_options(Default::default()) }
pub fn is_valid_with_options(&self, options: crate::resolved_graph::generated::validation::ValidationOptions) -> bool { crate::resolved_graph::generated::validation::is_record_valid(&Self::taut_binding().bind(self), options) }
}
impl ValueRecord {
pub const TAUT_DESCRIPTOR_CONTRACT: u32 = 1;
pub const TAUT_CODEC_CONTRACT: u32 = 1;
pub const TAUT_FACTS_FINGERPRINT: &'static str = "d0368043adda29389984b97c6693a13e0f1c68e7ddc7f51c5921c83d6faf1757";
pub fn descriptor() -> &'static crate::resolved_graph::generated::cbor::descriptors::MessageDescriptor {
_taut_metadata::BINDING_ValueRecord.descriptor()
}
pub fn taut_binding() -> &'static crate::resolved_graph::generated::cbor::descriptors::SchemaBinding<Self> { _taut_metadata::BINDING_ValueRecord }
pub fn validate(&self) -> crate::resolved_graph::generated::validation::ValidationReport { self.validate_with_options(Default::default()) }
pub fn validate_with_options(&self, options: crate::resolved_graph::generated::validation::ValidationOptions) -> crate::resolved_graph::generated::validation::ValidationReport { crate::resolved_graph::generated::validation::validate_record(&Self::taut_binding().bind(self), options) }
pub fn is_valid(&self) -> bool { self.is_valid_with_options(Default::default()) }
pub fn is_valid_with_options(&self, options: crate::resolved_graph::generated::validation::ValidationOptions) -> bool { crate::resolved_graph::generated::validation::is_record_valid(&Self::taut_binding().bind(self), options) }
}
impl SymbolicInputRecord {
pub const TAUT_DESCRIPTOR_CONTRACT: u32 = 1;
pub const TAUT_CODEC_CONTRACT: u32 = 1;
pub const TAUT_FACTS_FINGERPRINT: &'static str = "ab108836bc8cc9203eb4094aefdd87dc7f2a4afdd437f0922a792bb339fc7e16";
pub fn descriptor() -> &'static crate::resolved_graph::generated::cbor::descriptors::MessageDescriptor {
_taut_metadata::BINDING_SymbolicInputRecord.descriptor()
}
pub fn taut_binding() -> &'static crate::resolved_graph::generated::cbor::descriptors::SchemaBinding<Self> { _taut_metadata::BINDING_SymbolicInputRecord }
pub fn validate(&self) -> crate::resolved_graph::generated::validation::ValidationReport { self.validate_with_options(Default::default()) }
pub fn validate_with_options(&self, options: crate::resolved_graph::generated::validation::ValidationOptions) -> crate::resolved_graph::generated::validation::ValidationReport { crate::resolved_graph::generated::validation::validate_record(&Self::taut_binding().bind(self), options) }
pub fn is_valid(&self) -> bool { self.is_valid_with_options(Default::default()) }
pub fn is_valid_with_options(&self, options: crate::resolved_graph::generated::validation::ValidationOptions) -> bool { crate::resolved_graph::generated::validation::is_record_valid(&Self::taut_binding().bind(self), options) }
}
impl PendingSegment {
pub const TAUT_DESCRIPTOR_CONTRACT: u32 = 1;
pub const TAUT_CODEC_CONTRACT: u32 = 1;
pub const TAUT_FACTS_FINGERPRINT: &'static str = "eef09f509b0fbb30747c6812ee6422d29dce999c44ded0d11c219a2c41e61b1a";
pub fn descriptor() -> &'static crate::resolved_graph::generated::cbor::descriptors::MessageDescriptor {
_taut_metadata::BINDING_PendingSegment.descriptor()
}
pub fn taut_binding() -> &'static crate::resolved_graph::generated::cbor::descriptors::SchemaBinding<Self> { _taut_metadata::BINDING_PendingSegment }
pub fn validate(&self) -> crate::resolved_graph::generated::validation::ValidationReport { self.validate_with_options(Default::default()) }
pub fn validate_with_options(&self, options: crate::resolved_graph::generated::validation::ValidationOptions) -> crate::resolved_graph::generated::validation::ValidationReport { crate::resolved_graph::generated::validation::validate_record(&Self::taut_binding().bind(self), options) }
pub fn is_valid(&self) -> bool { self.is_valid_with_options(Default::default()) }
pub fn is_valid_with_options(&self, options: crate::resolved_graph::generated::validation::ValidationOptions) -> bool { crate::resolved_graph::generated::validation::is_record_valid(&Self::taut_binding().bind(self), options) }
}
impl PendingApplicationDetails {
pub const TAUT_DESCRIPTOR_CONTRACT: u32 = 1;
pub const TAUT_CODEC_CONTRACT: u32 = 1;
pub const TAUT_FACTS_FINGERPRINT: &'static str = "99c61262d5b8a834d6130c9115d72a3019b218945329b34097c72d952c91539c";
pub fn descriptor() -> &'static crate::resolved_graph::generated::cbor::descriptors::MessageDescriptor {
_taut_metadata::BINDING_PendingApplicationDetails.descriptor()
}
pub fn taut_binding() -> &'static crate::resolved_graph::generated::cbor::descriptors::SchemaBinding<Self> { _taut_metadata::BINDING_PendingApplicationDetails }
pub fn validate(&self) -> crate::resolved_graph::generated::validation::ValidationReport { self.validate_with_options(Default::default()) }
pub fn validate_with_options(&self, options: crate::resolved_graph::generated::validation::ValidationOptions) -> crate::resolved_graph::generated::validation::ValidationReport { crate::resolved_graph::generated::validation::validate_record(&Self::taut_binding().bind(self), options) }
pub fn is_valid(&self) -> bool { self.is_valid_with_options(Default::default()) }
pub fn is_valid_with_options(&self, options: crate::resolved_graph::generated::validation::ValidationOptions) -> bool { crate::resolved_graph::generated::validation::is_record_valid(&Self::taut_binding().bind(self), options) }
}
impl PendingEvaluationDetails {
pub const TAUT_DESCRIPTOR_CONTRACT: u32 = 1;
pub const TAUT_CODEC_CONTRACT: u32 = 1;
pub const TAUT_FACTS_FINGERPRINT: &'static str = "7f24e437431a325a36bd4ff7da37099460b05e2525bb38837562ede2e36d2183";
pub fn descriptor() -> &'static crate::resolved_graph::generated::cbor::descriptors::MessageDescriptor {
_taut_metadata::BINDING_PendingEvaluationDetails.descriptor()
}
pub fn taut_binding() -> &'static crate::resolved_graph::generated::cbor::descriptors::SchemaBinding<Self> { _taut_metadata::BINDING_PendingEvaluationDetails }
pub fn validate(&self) -> crate::resolved_graph::generated::validation::ValidationReport { self.validate_with_options(Default::default()) }
pub fn validate_with_options(&self, options: crate::resolved_graph::generated::validation::ValidationOptions) -> crate::resolved_graph::generated::validation::ValidationReport { crate::resolved_graph::generated::validation::validate_record(&Self::taut_binding().bind(self), options) }
pub fn is_valid(&self) -> bool { self.is_valid_with_options(Default::default()) }
pub fn is_valid_with_options(&self, options: crate::resolved_graph::generated::validation::ValidationOptions) -> bool { crate::resolved_graph::generated::validation::is_record_valid(&Self::taut_binding().bind(self), options) }
}
impl PendingMemberDetails {
pub const TAUT_DESCRIPTOR_CONTRACT: u32 = 1;
pub const TAUT_CODEC_CONTRACT: u32 = 1;
pub const TAUT_FACTS_FINGERPRINT: &'static str = "60f09671cbcb5ec45692090660d23a7e9f20baac6d10d9938880421b920c2366";
pub fn descriptor() -> &'static crate::resolved_graph::generated::cbor::descriptors::MessageDescriptor {
_taut_metadata::BINDING_PendingMemberDetails.descriptor()
}
pub fn taut_binding() -> &'static crate::resolved_graph::generated::cbor::descriptors::SchemaBinding<Self> { _taut_metadata::BINDING_PendingMemberDetails }
pub fn validate(&self) -> crate::resolved_graph::generated::validation::ValidationReport { self.validate_with_options(Default::default()) }
pub fn validate_with_options(&self, options: crate::resolved_graph::generated::validation::ValidationOptions) -> crate::resolved_graph::generated::validation::ValidationReport { crate::resolved_graph::generated::validation::validate_record(&Self::taut_binding().bind(self), options) }
pub fn is_valid(&self) -> bool { self.is_valid_with_options(Default::default()) }
pub fn is_valid_with_options(&self, options: crate::resolved_graph::generated::validation::ValidationOptions) -> bool { crate::resolved_graph::generated::validation::is_record_valid(&Self::taut_binding().bind(self), options) }
}
impl PendingIndexDetails {
pub const TAUT_DESCRIPTOR_CONTRACT: u32 = 1;
pub const TAUT_CODEC_CONTRACT: u32 = 1;
pub const TAUT_FACTS_FINGERPRINT: &'static str = "0643c4103c9a4c08323daebd3d7617e090b7a330943330bcd975f695c7781277";
pub fn descriptor() -> &'static crate::resolved_graph::generated::cbor::descriptors::MessageDescriptor {
_taut_metadata::BINDING_PendingIndexDetails.descriptor()
}
pub fn taut_binding() -> &'static crate::resolved_graph::generated::cbor::descriptors::SchemaBinding<Self> { _taut_metadata::BINDING_PendingIndexDetails }
pub fn validate(&self) -> crate::resolved_graph::generated::validation::ValidationReport { self.validate_with_options(Default::default()) }
pub fn validate_with_options(&self, options: crate::resolved_graph::generated::validation::ValidationOptions) -> crate::resolved_graph::generated::validation::ValidationReport { crate::resolved_graph::generated::validation::validate_record(&Self::taut_binding().bind(self), options) }
pub fn is_valid(&self) -> bool { self.is_valid_with_options(Default::default()) }
pub fn is_valid_with_options(&self, options: crate::resolved_graph::generated::validation::ValidationOptions) -> bool { crate::resolved_graph::generated::validation::is_record_valid(&Self::taut_binding().bind(self), options) }
}
impl PendingRecord {
pub const TAUT_DESCRIPTOR_CONTRACT: u32 = 1;
pub const TAUT_CODEC_CONTRACT: u32 = 1;
pub const TAUT_FACTS_FINGERPRINT: &'static str = "26aca395a9179f753b01a5bfd734ffd6a90a62b0148510c5906e4c90037cf43d";
pub fn descriptor() -> &'static crate::resolved_graph::generated::cbor::descriptors::MessageDescriptor {
_taut_metadata::BINDING_PendingRecord.descriptor()
}
pub fn taut_binding() -> &'static crate::resolved_graph::generated::cbor::descriptors::SchemaBinding<Self> { _taut_metadata::BINDING_PendingRecord }
pub fn validate(&self) -> crate::resolved_graph::generated::validation::ValidationReport { self.validate_with_options(Default::default()) }
pub fn validate_with_options(&self, options: crate::resolved_graph::generated::validation::ValidationOptions) -> crate::resolved_graph::generated::validation::ValidationReport { crate::resolved_graph::generated::validation::validate_record(&Self::taut_binding().bind(self), options) }
pub fn is_valid(&self) -> bool { self.is_valid_with_options(Default::default()) }
pub fn is_valid_with_options(&self, options: crate::resolved_graph::generated::validation::ValidationOptions) -> bool { crate::resolved_graph::generated::validation::is_record_valid(&Self::taut_binding().bind(self), options) }
}
impl GenericDependencyRecord {
pub const TAUT_DESCRIPTOR_CONTRACT: u32 = 1;
pub const TAUT_CODEC_CONTRACT: u32 = 1;
pub const TAUT_FACTS_FINGERPRINT: &'static str = "d88cbde38ea4b0e03b68cbcd2ee05b748f278b2c9e81c7dd89884eb9236da4e2";
pub fn descriptor() -> &'static crate::resolved_graph::generated::cbor::descriptors::MessageDescriptor {
_taut_metadata::BINDING_GenericDependencyRecord.descriptor()
}
pub fn taut_binding() -> &'static crate::resolved_graph::generated::cbor::descriptors::SchemaBinding<Self> { _taut_metadata::BINDING_GenericDependencyRecord }
pub fn validate(&self) -> crate::resolved_graph::generated::validation::ValidationReport { self.validate_with_options(Default::default()) }
pub fn validate_with_options(&self, options: crate::resolved_graph::generated::validation::ValidationOptions) -> crate::resolved_graph::generated::validation::ValidationReport { crate::resolved_graph::generated::validation::validate_record(&Self::taut_binding().bind(self), options) }
pub fn is_valid(&self) -> bool { self.is_valid_with_options(Default::default()) }
pub fn is_valid_with_options(&self, options: crate::resolved_graph::generated::validation::ValidationOptions) -> bool { crate::resolved_graph::generated::validation::is_record_valid(&Self::taut_binding().bind(self), options) }
}
impl CauseRecord {
pub const TAUT_DESCRIPTOR_CONTRACT: u32 = 1;
pub const TAUT_CODEC_CONTRACT: u32 = 1;
pub const TAUT_FACTS_FINGERPRINT: &'static str = "2ca509aeed1fb2463d0f1f7ec0119b72e5aea3039443a72ec29aaa7e7d67ac66";
pub fn descriptor() -> &'static crate::resolved_graph::generated::cbor::descriptors::MessageDescriptor {
_taut_metadata::BINDING_CauseRecord.descriptor()
}
pub fn taut_binding() -> &'static crate::resolved_graph::generated::cbor::descriptors::SchemaBinding<Self> { _taut_metadata::BINDING_CauseRecord }
pub fn validate(&self) -> crate::resolved_graph::generated::validation::ValidationReport { self.validate_with_options(Default::default()) }
pub fn validate_with_options(&self, options: crate::resolved_graph::generated::validation::ValidationOptions) -> crate::resolved_graph::generated::validation::ValidationReport { crate::resolved_graph::generated::validation::validate_record(&Self::taut_binding().bind(self), options) }
pub fn is_valid(&self) -> bool { self.is_valid_with_options(Default::default()) }
pub fn is_valid_with_options(&self, options: crate::resolved_graph::generated::validation::ValidationOptions) -> bool { crate::resolved_graph::generated::validation::is_record_valid(&Self::taut_binding().bind(self), options) }
}
impl NodeRecord {
pub const TAUT_DESCRIPTOR_CONTRACT: u32 = 1;
pub const TAUT_CODEC_CONTRACT: u32 = 1;
pub const TAUT_FACTS_FINGERPRINT: &'static str = "1186825b5db4acd4ca371c940e690199084bd15ebb02b68baca4ae02d168f156";
pub fn descriptor() -> &'static crate::resolved_graph::generated::cbor::descriptors::MessageDescriptor {
_taut_metadata::BINDING_NodeRecord.descriptor()
}
pub fn taut_binding() -> &'static crate::resolved_graph::generated::cbor::descriptors::SchemaBinding<Self> { _taut_metadata::BINDING_NodeRecord }
pub fn validate(&self) -> crate::resolved_graph::generated::validation::ValidationReport { self.validate_with_options(Default::default()) }
pub fn validate_with_options(&self, options: crate::resolved_graph::generated::validation::ValidationOptions) -> crate::resolved_graph::generated::validation::ValidationReport { crate::resolved_graph::generated::validation::validate_record(&Self::taut_binding().bind(self), options) }
pub fn is_valid(&self) -> bool { self.is_valid_with_options(Default::default()) }
pub fn is_valid_with_options(&self, options: crate::resolved_graph::generated::validation::ValidationOptions) -> bool { crate::resolved_graph::generated::validation::is_record_valid(&Self::taut_binding().bind(self), options) }
}
impl GraphDocument {
pub const TAUT_DESCRIPTOR_CONTRACT: u32 = 1;
pub const TAUT_CODEC_CONTRACT: u32 = 1;
pub const TAUT_FACTS_FINGERPRINT: &'static str = "29cb5c93de71c2d8e123e68048ec48148eb059e6f2d642160d0d66c7c94b392f";
pub fn descriptor() -> &'static crate::resolved_graph::generated::cbor::descriptors::MessageDescriptor {
_taut_metadata::BINDING_GraphDocument.descriptor()
}
pub fn taut_binding() -> &'static crate::resolved_graph::generated::cbor::descriptors::SchemaBinding<Self> { _taut_metadata::BINDING_GraphDocument }
pub fn validate(&self) -> crate::resolved_graph::generated::validation::ValidationReport { self.validate_with_options(Default::default()) }
pub fn validate_with_options(&self, options: crate::resolved_graph::generated::validation::ValidationOptions) -> crate::resolved_graph::generated::validation::ValidationReport { crate::resolved_graph::generated::validation::validate_record(&Self::taut_binding().bind(self), options) }
pub fn is_valid(&self) -> bool { self.is_valid_with_options(Default::default()) }
pub fn is_valid_with_options(&self, options: crate::resolved_graph::generated::validation::ValidationOptions) -> bool { crate::resolved_graph::generated::validation::is_record_valid(&Self::taut_binding().bind(self), options) }
}
pub static SCHEMA_DESCRIPTOR: &crate::resolved_graph::generated::cbor::descriptors::SchemaDescriptor = &crate::resolved_graph::generated::cbor::descriptors::SchemaDescriptor::new(1, 3, "garns.resolved_graph.v2",
&[NodeRef::descriptor, SourceRecord::descriptor, OriginRecord::descriptor, NamePath::descriptor, RootOutcome::descriptor, RelatedDiagnostic::descriptor, CandidateDiagnostic::descriptor, DiagnosticRecord::descriptor, SequenceItems::descriptor, SequenceSlice::descriptor, SequenceConcat::descriptor, SequenceRecord::descriptor, WorldDetails::descriptor, CapturedLexicalScope::descriptor, ProjectionMember::descriptor, ComponentViewRecord::descriptor, ComponentEdgeRecord::descriptor, LookupRecord::descriptor, ResourceDetails::descriptor, RelationDetails::descriptor, TypeDetails::descriptor, FieldDetails::descriptor, CallableDetails::descriptor, ConceptDetails::descriptor, DeclarationRecord::descriptor, BindingRecord::descriptor, TargetAttachmentRecord::descriptor, NameExpressionDetails::descriptor, CallExpressionDetails::descriptor, ConceptExpressionDetails::descriptor, LiteralExpressionDetails::descriptor, ValidationExpressionDetails::descriptor, ExpressionRecord::descriptor, CallArgumentRecord::descriptor, SyntaxRecord::descriptor, RequirementRecord::descriptor, ValueTypeRecord::descriptor, ListValueDetails::descriptor, DecimalLiteralDetails::descriptor, NullLiteralDetails::descriptor, ValueRecord::descriptor, SymbolicInputRecord::descriptor, PendingSegment::descriptor, PendingApplicationDetails::descriptor, PendingEvaluationDetails::descriptor, PendingMemberDetails::descriptor, PendingIndexDetails::descriptor, PendingRecord::descriptor, GenericDependencyRecord::descriptor, CauseRecord::descriptor, NodeRecord::descriptor, GraphDocument::descriptor],
&[ResultState::descriptor, RootRole::descriptor, Severity::descriptor, NodeTag::descriptor, DeclarationView::descriptor, ImplementationKind::descriptor, SequenceKind::descriptor, ExpressionView::descriptor, SyntaxForm::descriptor, RequirementRole::descriptor, ValueKind::descriptor, DecimalSign::descriptor, ScalarValueKind::descriptor, SymbolicRole::descriptor, PendingOperation::descriptor, SegmentKind::descriptor, ComponentViewRole::descriptor, MemberLookupStatus::descriptor, ComponentEdgeRole::descriptor, Visibility::descriptor, LookupMode::descriptor, LookupOutcome::descriptor, LookupUnavailableReason::descriptor],
_taut_metadata::FILE_OPTIONS, _taut_metadata::FILE_EFFECTIVE);
#[allow(non_upper_case_globals, unused_variables, unused_imports)]
mod _taut_metadata {
use super::*;
use crate::resolved_graph::generated::cbor::descriptors::*;
pub const FILE_OPTIONS: Options = &[];
pub const FILE_EFFECTIVE: Options = &[("max_depth", OptionValue::Int(32)), ("max_encoded_len", OptionValue::Null)];
pub fn check_external() {
require_contract("garns.resolved_graph.v2", "taut.rust.foundation", 1, 1, &["descriptors.v1", "codec.v1", "oneof.v1"]);
}
pub static ENUM_ResultState: &EnumDescriptor = &EnumDescriptor::new("ResultState", "garns.resolved_graph.v2.ResultState", &[EnumMemberDescriptor::new("complete", 0, &[]), EnumMemberDescriptor::new("pending", 1, &[]), EnumMemberDescriptor::new("failed", 2, &[])], &[]);
pub static ENUM_RootRole: &EnumDescriptor = &EnumDescriptor::new("RootRole", "garns.resolved_graph.v2.RootRole", &[EnumMemberDescriptor::new("world", 0, &[]), EnumMemberDescriptor::new("library", 1, &[])], &[]);
pub static ENUM_Severity: &EnumDescriptor = &EnumDescriptor::new("Severity", "garns.resolved_graph.v2.Severity", &[EnumMemberDescriptor::new("error", 0, &[]), EnumMemberDescriptor::new("warning", 1, &[]), EnumMemberDescriptor::new("note", 2, &[])], &[]);
pub static ENUM_NodeTag: &EnumDescriptor = &EnumDescriptor::new("NodeTag", "garns.resolved_graph.v2.NodeTag", &[EnumMemberDescriptor::new("declaration", 0, &[]), EnumMemberDescriptor::new("binding", 1, &[]), EnumMemberDescriptor::new("sequence", 2, &[]), EnumMemberDescriptor::new("target_attachment", 3, &[]), EnumMemberDescriptor::new("expression", 4, &[]), EnumMemberDescriptor::new("call_argument", 5, &[]), EnumMemberDescriptor::new("syntax", 6, &[]), EnumMemberDescriptor::new("requirement", 7, &[]), EnumMemberDescriptor::new("value", 8, &[]), EnumMemberDescriptor::new("symbolic_input", 9, &[]), EnumMemberDescriptor::new("pending", 10, &[]), EnumMemberDescriptor::new("generic_dependency", 11, &[]), EnumMemberDescriptor::new("cause", 12, &[]), EnumMemberDescriptor::new("component_view", 13, &[]), EnumMemberDescriptor::new("component_edge", 14, &[]), EnumMemberDescriptor::new("lookup", 15, &[])], &[]);
pub static ENUM_DeclarationView: &EnumDescriptor = &EnumDescriptor::new("DeclarationView", "garns.resolved_graph.v2.DeclarationView", &[EnumMemberDescriptor::new("declaration", 0, &[]), EnumMemberDescriptor::new("world", 1, &[]), EnumMemberDescriptor::new("resource", 2, &[]), EnumMemberDescriptor::new("type_view", 3, &[]), EnumMemberDescriptor::new("field", 4, &[]), EnumMemberDescriptor::new("callable", 5, &[]), EnumMemberDescriptor::new("concept", 6, &[]), EnumMemberDescriptor::new("relation", 7, &[])], &[]);
pub static ENUM_ImplementationKind: &EnumDescriptor = &EnumDescriptor::new("ImplementationKind", "garns.resolved_graph.v2.ImplementationKind", &[EnumMemberDescriptor::new("garns", 0, &[]), EnumMemberDescriptor::new("builtin", 1, &[]), EnumMemberDescriptor::new("external", 2, &[])], &[]);
pub static ENUM_SequenceKind: &EnumDescriptor = &EnumDescriptor::new("SequenceKind", "garns.resolved_graph.v2.SequenceKind", &[EnumMemberDescriptor::new("items", 0, &[]), EnumMemberDescriptor::new("slice", 1, &[]), EnumMemberDescriptor::new("concat", 2, &[])], &[]);
pub static ENUM_ExpressionView: &EnumDescriptor = &EnumDescriptor::new("ExpressionView", "garns.resolved_graph.v2.ExpressionView", &[EnumMemberDescriptor::new("structural", 0, &[]), EnumMemberDescriptor::new("name", 1, &[]), EnumMemberDescriptor::new("call", 2, &[]), EnumMemberDescriptor::new("concept_application", 3, &[]), EnumMemberDescriptor::new("literal", 4, &[]), EnumMemberDescriptor::new("validation_input", 5, &[])], &[]);
pub static ENUM_SyntaxForm: &EnumDescriptor = &EnumDescriptor::new("SyntaxForm", "garns.resolved_graph.v2.SyntaxForm", &[EnumMemberDescriptor::new("tree", 0, &[]), EnumMemberDescriptor::new("token", 1, &[])], &[]);
pub static ENUM_RequirementRole: &EnumDescriptor = &EnumDescriptor::new("RequirementRole", "garns.resolved_graph.v2.RequirementRole", &[EnumMemberDescriptor::new("family", 0, &[]), EnumMemberDescriptor::new("local", 1, &[])], &[]);
pub static ENUM_ValueKind: &EnumDescriptor = &EnumDescriptor::new("ValueKind", "garns.resolved_graph.v2.ValueKind", &[EnumMemberDescriptor::new("integer", 0, &[]), EnumMemberDescriptor::new("boolean", 1, &[]), EnumMemberDescriptor::new("text", 2, &[]), EnumMemberDescriptor::new("list_value", 3, &[]), EnumMemberDescriptor::new("decimal_literal", 4, &[]), EnumMemberDescriptor::new("null_literal", 5, &[])], &[]);
pub static ENUM_DecimalSign: &EnumDescriptor = &EnumDescriptor::new("DecimalSign", "garns.resolved_graph.v2.DecimalSign", &[EnumMemberDescriptor::new("positive", 0, &[]), EnumMemberDescriptor::new("negative", 1, &[])], &[]);
pub static ENUM_ScalarValueKind: &EnumDescriptor = &EnumDescriptor::new("ScalarValueKind", "garns.resolved_graph.v2.ScalarValueKind", &[EnumMemberDescriptor::new("integer", 0, &[]), EnumMemberDescriptor::new("boolean", 1, &[]), EnumMemberDescriptor::new("text", 2, &[])], &[]);
pub static ENUM_SymbolicRole: &EnumDescriptor = &EnumDescriptor::new("SymbolicRole", "garns.resolved_graph.v2.SymbolicRole", &[EnumMemberDescriptor::new("value", 0, &[]), EnumMemberDescriptor::new("type_role", 1, &[]), EnumMemberDescriptor::new("module", 2, &[]), EnumMemberDescriptor::new("family", 3, &[]), EnumMemberDescriptor::new("pack", 4, &[])], &[]);
pub static ENUM_PendingOperation: &EnumDescriptor = &EnumDescriptor::new("PendingOperation", "garns.resolved_graph.v2.PendingOperation", &[EnumMemberDescriptor::new("application", 0, &[]), EnumMemberDescriptor::new("value", 1, &[]), EnumMemberDescriptor::new("expansion", 2, &[]), EnumMemberDescriptor::new("member", 3, &[]), EnumMemberDescriptor::new("index", 4, &[])], &[]);
pub static ENUM_SegmentKind: &EnumDescriptor = &EnumDescriptor::new("SegmentKind", "garns.resolved_graph.v2.SegmentKind", &[EnumMemberDescriptor::new("known", 0, &[]), EnumMemberDescriptor::new("expansion", 1, &[])], &[]);
pub static ENUM_ComponentViewRole: &EnumDescriptor = &EnumDescriptor::new("ComponentViewRole", "garns.resolved_graph.v2.ComponentViewRole", &[EnumMemberDescriptor::new("created_primary", 0, &[]), EnumMemberDescriptor::new("owned_base", 1, &[]), EnumMemberDescriptor::new("definition", 2, &[]), EnumMemberDescriptor::new("surface_projection", 3, &[])], &[]);
pub static ENUM_MemberLookupStatus: &EnumDescriptor = &EnumDescriptor::new("MemberLookupStatus", "garns.resolved_graph.v2.MemberLookupStatus", &[EnumMemberDescriptor::new("complete", 0, &[]), EnumMemberDescriptor::new("pending", 1, &[])], &[]);
pub static ENUM_ComponentEdgeRole: &EnumDescriptor = &EnumDescriptor::new("ComponentEdgeRole", "garns.resolved_graph.v2.ComponentEdgeRole", &[EnumMemberDescriptor::new("owned_base", 0, &[]), EnumMemberDescriptor::new("shared_base", 1, &[]), EnumMemberDescriptor::new("owned_creation", 2, &[]), EnumMemberDescriptor::new("supplied_component", 3, &[])], &[]);
pub static ENUM_Visibility: &EnumDescriptor = &EnumDescriptor::new("Visibility", "garns.resolved_graph.v2.Visibility", &[EnumMemberDescriptor::new("public", 0, &[]), EnumMemberDescriptor::new("protected", 1, &[]), EnumMemberDescriptor::new("private", 2, &[])], &[]);
pub static ENUM_LookupMode: &EnumDescriptor = &EnumDescriptor::new("LookupMode", "garns.resolved_graph.v2.LookupMode", &[EnumMemberDescriptor::new("initial", 0, &[]), EnumMemberDescriptor::new("member", 1, &[])], &[]);
pub static ENUM_LookupOutcome: &EnumDescriptor = &EnumDescriptor::new("LookupOutcome", "garns.resolved_graph.v2.LookupOutcome", &[EnumMemberDescriptor::new("found", 0, &[]), EnumMemberDescriptor::new("inaccessible", 1, &[]), EnumMemberDescriptor::new("ambiguous", 2, &[]), EnumMemberDescriptor::new("unavailable", 3, &[]), EnumMemberDescriptor::new("absent", 4, &[])], &[]);
pub static ENUM_LookupUnavailableReason: &EnumDescriptor = &EnumDescriptor::new("LookupUnavailableReason", "garns.resolved_graph.v2.LookupUnavailableReason", &[EnumMemberDescriptor::new("pending", 0, &[]), EnumMemberDescriptor::new("unsupported", 1, &[])], &[]);
pub static BINDING_NodeRef: &SchemaBinding<NodeRef> = &SchemaBinding::new(MessageDescriptor::new("NodeRef", "garns.resolved_graph.v2.NodeRef", 1, &[
FieldDescriptor::new("node_id", Some("node_id"), 1, TypeDescriptor::String, "required", false, false, &[]),
], &[
], &[], &[], &[], Some(2), &[], &[("max_depth", OptionValue::Int(32)), ("max_encoded_len", OptionValue::Null)]), check_external, |value, index| {
match index {
0 => FieldState::from_primitive(PrimitiveValue::String(&value.node_id)),
_ => panic!("Taut typed binding field mismatch: regenerate artifact"),
}
}, |value, index, visitor| {
true });
pub static BINDING_SourceRecord: &SchemaBinding<SourceRecord> = &SchemaBinding::new(MessageDescriptor::new("SourceRecord", "garns.resolved_graph.v2.SourceRecord", 1, &[
FieldDescriptor::new("source_id", Some("source_id"), 1, TypeDescriptor::String, "required", false, false, &[]),
FieldDescriptor::new("path", Some("path"), 2, TypeDescriptor::String, "required", false, false, &[]),
], &[
], &[], &[], &[], Some(3), &[], &[("max_depth", OptionValue::Int(32)), ("max_encoded_len", OptionValue::Null)]), check_external, |value, index| {
match index {
0 => FieldState::from_primitive(PrimitiveValue::String(&value.source_id)),
1 => FieldState::from_primitive(PrimitiveValue::String(&value.path)),
_ => panic!("Taut typed binding field mismatch: regenerate artifact"),
}
}, |value, index, visitor| {
true });
pub static BINDING_OriginRecord: &SchemaBinding<OriginRecord> = &SchemaBinding::new(MessageDescriptor::new("OriginRecord", "garns.resolved_graph.v2.OriginRecord", 1, &[
FieldDescriptor::new("source_id", Some("source_id"), 1, TypeDescriptor::String, "required", false, false, &[]),
FieldDescriptor::new("line", Some("line"), 2, TypeDescriptor::Int, "nullable", false, false, &[]),
FieldDescriptor::new("column", Some("column"), 3, TypeDescriptor::Int, "nullable", false, false, &[]),
FieldDescriptor::new("end_line", Some("end_line"), 4, TypeDescriptor::Int, "nullable", false, false, &[]),
FieldDescriptor::new("end_column", Some("end_column"), 5, TypeDescriptor::Int, "nullable", false, false, &[]),
], &[
], &[], &[], &[], Some(6), &[], &[("max_depth", OptionValue::Int(32)), ("max_encoded_len", OptionValue::Null)]), check_external, |value, index| {
match index {
0 => FieldState::from_primitive(PrimitiveValue::String(&value.source_id)),
1 => match &value.line { Some(v) => FieldState::from_primitive(PrimitiveValue::Int(*v)), None => FieldState::new(false, None) },
2 => match &value.column { Some(v) => FieldState::from_primitive(PrimitiveValue::Int(*v)), None => FieldState::new(false, None) },
3 => match &value.end_line { Some(v) => FieldState::from_primitive(PrimitiveValue::Int(*v)), None => FieldState::new(false, None) },
4 => match &value.end_column { Some(v) => FieldState::from_primitive(PrimitiveValue::Int(*v)), None => FieldState::new(false, None) },
_ => panic!("Taut typed binding field mismatch: regenerate artifact"),
}
}, |value, index, visitor| {
true });
pub static BINDING_NamePath: &SchemaBinding<NamePath> = &SchemaBinding::new(MessageDescriptor::new("NamePath", "garns.resolved_graph.v2.NamePath", 1, &[
FieldDescriptor::new("components", Some("components"), 1, TypeDescriptor::List(&TypeDescriptor::String), "required", false, false, &[]),
], &[
], &[], &[], &[], Some(2), &[], &[("max_depth", OptionValue::Int(32)), ("max_encoded_len", OptionValue::Null)]), check_external, |value, index| {
match index {
0 => FieldState::new(true, None),
_ => panic!("Taut typed binding field mismatch: regenerate artifact"),
}
}, |value, index, visitor| {
true });
pub static BINDING_RootOutcome: &SchemaBinding<RootOutcome> = &SchemaBinding::new(MessageDescriptor::new("RootOutcome", "garns.resolved_graph.v2.RootOutcome", 1, &[
FieldDescriptor::new("role", Some("role"), 1, TypeDescriptor::Enum(RootRole::descriptor), "required", false, false, &[]),
FieldDescriptor::new("selector", Some("selector"), 2, TypeDescriptor::List(&TypeDescriptor::String), "required", false, false, &[]),
FieldDescriptor::new("state", Some("state"), 3, TypeDescriptor::Enum(ResultState::descriptor), "required", false, false, &[]),
FieldDescriptor::new("node", Some("node"), 4, TypeDescriptor::Message(NodeRef::descriptor), "nullable", false, false, &[]),
FieldDescriptor::new("diagnostics", Some("diagnostics"), 5, TypeDescriptor::List(&TypeDescriptor::String), "required", false, false, &[]),
FieldDescriptor::new("generic_dependencies", Some("generic_dependencies"), 6, TypeDescriptor::List(&TypeDescriptor::Message(NodeRef::descriptor)), "required", false, false, &[]),
FieldDescriptor::new("source_id", Some("source_id"), 7, TypeDescriptor::String, "nullable", false, false, &[]),
], &[
], &[], &[], &[], Some(8), &[], &[("max_depth", OptionValue::Int(32)), ("max_encoded_len", OptionValue::Null)]), check_external, |value, index| {
match index {
0 => FieldState::new(true, Some(value.role.wire())),
1 => FieldState::new(true, None),
2 => FieldState::new(true, Some(value.state.wire())),
3 => FieldState::new(value.node.is_some(), None),
4 => FieldState::new(true, None),
5 => FieldState::new(true, None),
6 => match &value.source_id { Some(v) => FieldState::from_primitive(PrimitiveValue::String(v)), None => FieldState::new(false, None) },
_ => panic!("Taut typed binding field mismatch: regenerate artifact"),
}
}, |value, index, visitor| {
if index == 3 {
if let Some(child) = &value.node {
if !visitor.record(&NodeRef::taut_binding().bind(child)) { return false; }
}
}
if index == 5 {
for (index0, item0) in value.generic_dependencies.iter().enumerate() {
visitor.push_index(index0);
if !visitor.record(&NodeRef::taut_binding().bind(item0)) { return false; }
visitor.pop();
}
}
true });
pub static BINDING_RelatedDiagnostic: &SchemaBinding<RelatedDiagnostic> = &SchemaBinding::new(MessageDescriptor::new("RelatedDiagnostic", "garns.resolved_graph.v2.RelatedDiagnostic", 1, &[
FieldDescriptor::new("message", Some("message"), 1, TypeDescriptor::String, "required", false, false, &[]),
FieldDescriptor::new("origin", Some("origin"), 2, TypeDescriptor::Message(OriginRecord::descriptor), "nullable", false, false, &[]),
], &[
], &[], &[], &[], Some(3), &[], &[("max_depth", OptionValue::Int(32)), ("max_encoded_len", OptionValue::Null)]), check_external, |value, index| {
match index {
0 => FieldState::from_primitive(PrimitiveValue::String(&value.message)),
1 => FieldState::new(value.origin.is_some(), None),
_ => panic!("Taut typed binding field mismatch: regenerate artifact"),
}
}, |value, index, visitor| {
if index == 1 {
if let Some(child) = &value.origin {
if !visitor.record(&OriginRecord::taut_binding().bind(child)) { return false; }
}
}
true });
pub static BINDING_CandidateDiagnostic: &SchemaBinding<CandidateDiagnostic> = &SchemaBinding::new(MessageDescriptor::new("CandidateDiagnostic", "garns.resolved_graph.v2.CandidateDiagnostic", 1, &[
FieldDescriptor::new("label", Some("label"), 1, TypeDescriptor::String, "required", false, false, &[]),
FieldDescriptor::new("rejection_kind", Some("rejection_kind"), 2, TypeDescriptor::String, "required", false, false, &[]),
FieldDescriptor::new("substitution_kind", Some("substitution_kind"), 3, TypeDescriptor::String, "nullable", false, false, &[]),
FieldDescriptor::new("reason", Some("reason"), 4, TypeDescriptor::String, "required", false, false, &[]),
FieldDescriptor::new("origin", Some("origin"), 5, TypeDescriptor::Message(OriginRecord::descriptor), "nullable", false, false, &[]),
FieldDescriptor::new("failure_origin", Some("failure_origin"), 6, TypeDescriptor::Message(OriginRecord::descriptor), "nullable", false, false, &[]),
FieldDescriptor::new("notes", Some("notes"), 7, TypeDescriptor::List(&TypeDescriptor::Message(RelatedDiagnostic::descriptor)), "required", false, false, &[]),
], &[
], &[], &[], &[], Some(8), &[], &[("max_depth", OptionValue::Int(32)), ("max_encoded_len", OptionValue::Null)]), check_external, |value, index| {
match index {
0 => FieldState::from_primitive(PrimitiveValue::String(&value.label)),
1 => FieldState::from_primitive(PrimitiveValue::String(&value.rejection_kind)),
2 => match &value.substitution_kind { Some(v) => FieldState::from_primitive(PrimitiveValue::String(v)), None => FieldState::new(false, None) },
3 => FieldState::from_primitive(PrimitiveValue::String(&value.reason)),
4 => FieldState::new(value.origin.is_some(), None),
5 => FieldState::new(value.failure_origin.is_some(), None),
6 => FieldState::new(true, None),
_ => panic!("Taut typed binding field mismatch: regenerate artifact"),
}
}, |value, index, visitor| {
if index == 4 {
if let Some(child) = &value.origin {
if !visitor.record(&OriginRecord::taut_binding().bind(child)) { return false; }
}
}
if index == 5 {
if let Some(child) = &value.failure_origin {
if !visitor.record(&OriginRecord::taut_binding().bind(child)) { return false; }
}
}
if index == 6 {
for (index0, item0) in value.notes.iter().enumerate() {
visitor.push_index(index0);
if !visitor.record(&RelatedDiagnostic::taut_binding().bind(item0)) { return false; }
visitor.pop();
}
}
true });
pub static BINDING_DiagnosticRecord: &SchemaBinding<DiagnosticRecord> = &SchemaBinding::new(MessageDescriptor::new("DiagnosticRecord", "garns.resolved_graph.v2.DiagnosticRecord", 1, &[
FieldDescriptor::new("diagnostic_id", Some("diagnostic_id"), 1, TypeDescriptor::String, "required", false, false, &[]),
FieldDescriptor::new("severity", Some("severity"), 2, TypeDescriptor::Enum(Severity::descriptor), "required", false, false, &[]),
FieldDescriptor::new("code", Some("code"), 3, TypeDescriptor::String, "required", false, false, &[]),
FieldDescriptor::new("message", Some("message"), 4, TypeDescriptor::String, "required", false, false, &[]),
FieldDescriptor::new("origin", Some("origin"), 5, TypeDescriptor::Message(OriginRecord::descriptor), "nullable", false, false, &[]),
FieldDescriptor::new("related", Some("related"), 6, TypeDescriptor::List(&TypeDescriptor::Message(RelatedDiagnostic::descriptor)), "required", false, false, &[]),
FieldDescriptor::new("candidates", Some("candidates"), 7, TypeDescriptor::List(&TypeDescriptor::Message(CandidateDiagnostic::descriptor)), "required", false, false, &[]),
FieldDescriptor::new("provenance", Some("provenance"), 8, TypeDescriptor::Message(NodeRef::descriptor), "nullable", false, false, &[]),
], &[
], &[], &[], &[], Some(9), &[], &[("max_depth", OptionValue::Int(32)), ("max_encoded_len", OptionValue::Null)]), check_external, |value, index| {
match index {
0 => FieldState::from_primitive(PrimitiveValue::String(&value.diagnostic_id)),
1 => FieldState::new(true, Some(value.severity.wire())),
2 => FieldState::from_primitive(PrimitiveValue::String(&value.code)),
3 => FieldState::from_primitive(PrimitiveValue::String(&value.message)),
4 => FieldState::new(value.origin.is_some(), None),
5 => FieldState::new(true, None),
6 => FieldState::new(true, None),
7 => FieldState::new(value.provenance.is_some(), None),
_ => panic!("Taut typed binding field mismatch: regenerate artifact"),
}
}, |value, index, visitor| {
if index == 4 {
if let Some(child) = &value.origin {
if !visitor.record(&OriginRecord::taut_binding().bind(child)) { return false; }
}
}
if index == 5 {
for (index0, item0) in value.related.iter().enumerate() {
visitor.push_index(index0);
if !visitor.record(&RelatedDiagnostic::taut_binding().bind(item0)) { return false; }
visitor.pop();
}
}
if index == 6 {
for (index0, item0) in value.candidates.iter().enumerate() {
visitor.push_index(index0);
if !visitor.record(&CandidateDiagnostic::taut_binding().bind(item0)) { return false; }
visitor.pop();
}
}
if index == 7 {
if let Some(child) = &value.provenance {
if !visitor.record(&NodeRef::taut_binding().bind(child)) { return false; }
}
}
true });
pub static BINDING_SequenceItems: &SchemaBinding<SequenceItems> = &SchemaBinding::new(MessageDescriptor::new("SequenceItems", "garns.resolved_graph.v2.SequenceItems", 1, &[
FieldDescriptor::new("items", Some("items"), 1, TypeDescriptor::List(&TypeDescriptor::Message(NodeRef::descriptor)), "required", false, false, &[]),
], &[
], &[], &[], &[], Some(2), &[], &[("max_depth", OptionValue::Int(32)), ("max_encoded_len", OptionValue::Null)]), check_external, |value, index| {
match index {
0 => FieldState::new(true, None),
_ => panic!("Taut typed binding field mismatch: regenerate artifact"),
}
}, |value, index, visitor| {
if index == 0 {
for (index0, item0) in value.items.iter().enumerate() {
visitor.push_index(index0);
if !visitor.record(&NodeRef::taut_binding().bind(item0)) { return false; }
visitor.pop();
}
}
true });
pub static BINDING_SequenceSlice: &SchemaBinding<SequenceSlice> = &SchemaBinding::new(MessageDescriptor::new("SequenceSlice", "garns.resolved_graph.v2.SequenceSlice", 1, &[
FieldDescriptor::new("source", Some("source"), 1, TypeDescriptor::Message(NodeRef::descriptor), "required", false, false, &[]),
FieldDescriptor::new("start", Some("start"), 2, TypeDescriptor::String, "required", false, false, &[]),
], &[
], &[], &[], &[], Some(3), &[], &[("max_depth", OptionValue::Int(32)), ("max_encoded_len", OptionValue::Null)]), check_external, |value, index| {
match index {
0 => FieldState::new(true, None),
1 => FieldState::from_primitive(PrimitiveValue::String(&value.start)),
_ => panic!("Taut typed binding field mismatch: regenerate artifact"),
}
}, |value, index, visitor| {
if index == 0 {
if !visitor.record(&NodeRef::taut_binding().bind(&value.source)) { return false; }
}
true });
pub static BINDING_SequenceConcat: &SchemaBinding<SequenceConcat> = &SchemaBinding::new(MessageDescriptor::new("SequenceConcat", "garns.resolved_graph.v2.SequenceConcat", 1, &[
FieldDescriptor::new("parts", Some("parts"), 1, TypeDescriptor::List(&TypeDescriptor::Message(NodeRef::descriptor)), "required", false, false, &[]),
], &[
], &[], &[], &[], Some(2), &[], &[("max_depth", OptionValue::Int(32)), ("max_encoded_len", OptionValue::Null)]), check_external, |value, index| {
match index {
0 => FieldState::new(true, None),
_ => panic!("Taut typed binding field mismatch: regenerate artifact"),
}
}, |value, index, visitor| {
if index == 0 {
for (index0, item0) in value.parts.iter().enumerate() {
visitor.push_index(index0);
if !visitor.record(&NodeRef::taut_binding().bind(item0)) { return false; }
visitor.pop();
}
}
true });
pub static BINDING_SequenceRecord: &SchemaBinding<SequenceRecord> = &SchemaBinding::new(MessageDescriptor::new("SequenceRecord", "garns.resolved_graph.v2.SequenceRecord", 1, &[
FieldDescriptor::new("length", Some("length"), 1, TypeDescriptor::String, "required", false, false, &[]),
FieldDescriptor::new("representation", Some("representation"), 2, TypeDescriptor::Enum(SequenceKind::descriptor), "required", false, false, &[]),
FieldDescriptor::new("items", Some("items"), 3, TypeDescriptor::Message(SequenceItems::descriptor), "nullable", false, false, &[]),
FieldDescriptor::new("slice", Some("slice"), 4, TypeDescriptor::Message(SequenceSlice::descriptor), "nullable", false, false, &[]),
FieldDescriptor::new("concat", Some("concat"), 5, TypeDescriptor::Message(SequenceConcat::descriptor), "nullable", false, false, &[]),
], &[
OneOfDescriptor::new("representation", SequenceKind::descriptor, false, true, &[OneOfMemberDescriptor::new("items", 0, Some("items")), OneOfMemberDescriptor::new("slice", 1, Some("slice")), OneOfMemberDescriptor::new("concat", 2, Some("concat"))]),
], &[ConstraintDescriptor::new(ONEOF_RULE, &[("controlling_field", OptionValue::String("representation"))])], &[], &[], Some(6), &[], &[("max_depth", OptionValue::Int(32)), ("max_encoded_len", OptionValue::Null)]), check_external, |value, index| {
match index {
0 => FieldState::from_primitive(PrimitiveValue::String(&value.length)),
1 => FieldState::new(true, Some(value.representation.wire())),
2 => FieldState::new(value.items.is_some(), None),
3 => FieldState::new(value.slice.is_some(), None),
4 => FieldState::new(value.concat.is_some(), None),
_ => panic!("Taut typed binding field mismatch: regenerate artifact"),
}
}, |value, index, visitor| {
if index == 2 {
if let Some(child) = &value.items {
if !visitor.record(&SequenceItems::taut_binding().bind(child)) { return false; }
}
}
if index == 3 {
if let Some(child) = &value.slice {
if !visitor.record(&SequenceSlice::taut_binding().bind(child)) { return false; }
}
}
if index == 4 {
if let Some(child) = &value.concat {
if !visitor.record(&SequenceConcat::taut_binding().bind(child)) { return false; }
}
}
true });
pub static BINDING_WorldDetails: &SchemaBinding<WorldDetails> = &SchemaBinding::new(MessageDescriptor::new("WorldDetails", "garns.resolved_graph.v2.WorldDetails", 1, &[
FieldDescriptor::new("declarations", Some("declarations"), 1, TypeDescriptor::Message(NodeRef::descriptor), "required", false, false, &[]),
FieldDescriptor::new("primary_view", Some("primary_view"), 2, TypeDescriptor::Message(NodeRef::descriptor), "nullable", false, false, &[]),
FieldDescriptor::new("lookups", Some("lookups"), 3, TypeDescriptor::Message(NodeRef::descriptor), "nullable", false, false, &[]),
], &[
], &[], &[], &[], Some(4), &[], &[("max_depth", OptionValue::Int(32)), ("max_encoded_len", OptionValue::Null)]), check_external, |value, index| {
match index {
0 => FieldState::new(true, None),
1 => FieldState::new(value.primary_view.is_some(), None),
2 => FieldState::new(value.lookups.is_some(), None),
_ => panic!("Taut typed binding field mismatch: regenerate artifact"),
}
}, |value, index, visitor| {
if index == 0 {
if !visitor.record(&NodeRef::taut_binding().bind(&value.declarations)) { return false; }
}
if index == 1 {
if let Some(child) = &value.primary_view {
if !visitor.record(&NodeRef::taut_binding().bind(child)) { return false; }
}
}
if index == 2 {
if let Some(child) = &value.lookups {
if !visitor.record(&NodeRef::taut_binding().bind(child)) { return false; }
}
}
true });
pub static BINDING_CapturedLexicalScope: &SchemaBinding<CapturedLexicalScope> = &SchemaBinding::new(MessageDescriptor::new("CapturedLexicalScope", "garns.resolved_graph.v2.CapturedLexicalScope", 1, &[
FieldDescriptor::new("members", Some("members"), 1, TypeDescriptor::Message(NodeRef::descriptor), "required", false, false, &[]),
FieldDescriptor::new("bindings", Some("bindings"), 2, TypeDescriptor::Message(NodeRef::descriptor), "required", false, false, &[]),
], &[
], &[], &[], &[], Some(3), &[], &[("max_depth", OptionValue::Int(32)), ("max_encoded_len", OptionValue::Null)]), check_external, |value, index| {
match index {
0 => FieldState::new(true, None),
1 => FieldState::new(true, None),
_ => panic!("Taut typed binding field mismatch: regenerate artifact"),
}
}, |value, index, visitor| {
if index == 0 {
if !visitor.record(&NodeRef::taut_binding().bind(&value.members)) { return false; }
}
if index == 1 {
if !visitor.record(&NodeRef::taut_binding().bind(&value.bindings)) { return false; }
}
true });
pub static BINDING_ProjectionMember: &SchemaBinding<ProjectionMember> = &SchemaBinding::new(MessageDescriptor::new("ProjectionMember", "garns.resolved_graph.v2.ProjectionMember", 1, &[
FieldDescriptor::new("name", Some("name"), 1, TypeDescriptor::String, "required", false, false, &[]),
FieldDescriptor::new("public_sources", Some("public_sources"), 2, TypeDescriptor::List(&TypeDescriptor::Message(NodeRef::descriptor)), "required", false, false, &[]),
], &[
], &[], &[], &[], Some(3), &[], &[("max_depth", OptionValue::Int(32)), ("max_encoded_len", OptionValue::Null)]), check_external, |value, index| {
match index {
0 => FieldState::from_primitive(PrimitiveValue::String(&value.name)),
1 => FieldState::new(true, None),
_ => panic!("Taut typed binding field mismatch: regenerate artifact"),
}
}, |value, index, visitor| {
if index == 1 {
for (index0, item0) in value.public_sources.iter().enumerate() {
visitor.push_index(index0);
if !visitor.record(&NodeRef::taut_binding().bind(item0)) { return false; }
visitor.pop();
}
}
true });
pub static BINDING_ComponentViewRecord: &SchemaBinding<ComponentViewRecord> = &SchemaBinding::new(MessageDescriptor::new("ComponentViewRecord", "garns.resolved_graph.v2.ComponentViewRecord", 1, &[
FieldDescriptor::new("role", Some("role"), 1, TypeDescriptor::Enum(ComponentViewRole::descriptor), "required", false, false, &[]),
FieldDescriptor::new("component", Some("component"), 2, TypeDescriptor::Message(NodeRef::descriptor), "nullable", false, false, &[]),
FieldDescriptor::new("facade", Some("facade"), 3, TypeDescriptor::Message(NodeRef::descriptor), "required", false, false, &[]),
FieldDescriptor::new("definition", Some("definition"), 4, TypeDescriptor::Message(NodeRef::descriptor), "required", false, false, &[]),
FieldDescriptor::new("bindings", Some("bindings"), 5, TypeDescriptor::Message(NodeRef::descriptor), "required", false, false, &[]),
FieldDescriptor::new("members", Some("members"), 6, TypeDescriptor::Message(NodeRef::descriptor), "required", false, false, &[]),
FieldDescriptor::new("edges", Some("edges"), 7, TypeDescriptor::Message(NodeRef::descriptor), "required", false, false, &[]),
FieldDescriptor::new("lexical_scopes", Some("lexical_scopes"), 8, TypeDescriptor::List(&TypeDescriptor::Message(CapturedLexicalScope::descriptor)), "required", false, false, &[]),
FieldDescriptor::new("projection_of", Some("projection_of"), 9, TypeDescriptor::Message(NodeRef::descriptor), "nullable", false, false, &[]),
FieldDescriptor::new("projection_members", Some("projection_members"), 10, TypeDescriptor::List(&TypeDescriptor::Message(ProjectionMember::descriptor)), "required", false, false, &[]),
FieldDescriptor::new("member_lookup_status", Some("member_lookup_status"), 11, TypeDescriptor::Enum(MemberLookupStatus::descriptor), "required", false, false, &[]),
], &[
], &[], &[], &[], Some(12), &[], &[("max_depth", OptionValue::Int(32)), ("max_encoded_len", OptionValue::Null)]), check_external, |value, index| {
match index {
0 => FieldState::new(true, Some(value.role.wire())),
1 => FieldState::new(value.component.is_some(), None),
2 => FieldState::new(true, None),
3 => FieldState::new(true, None),
4 => FieldState::new(true, None),
5 => FieldState::new(true, None),
6 => FieldState::new(true, None),
7 => FieldState::new(true, None),
8 => FieldState::new(value.projection_of.is_some(), None),
9 => FieldState::new(true, None),
10 => FieldState::new(true, Some(value.member_lookup_status.wire())),
_ => panic!("Taut typed binding field mismatch: regenerate artifact"),
}
}, |value, index, visitor| {
if index == 1 {
if let Some(child) = &value.component {
if !visitor.record(&NodeRef::taut_binding().bind(child)) { return false; }
}
}
if index == 2 {
if !visitor.record(&NodeRef::taut_binding().bind(&value.facade)) { return false; }
}
if index == 3 {
if !visitor.record(&NodeRef::taut_binding().bind(&value.definition)) { return false; }
}
if index == 4 {
if !visitor.record(&NodeRef::taut_binding().bind(&value.bindings)) { return false; }
}
if index == 5 {
if !visitor.record(&NodeRef::taut_binding().bind(&value.members)) { return false; }
}
if index == 6 {
if !visitor.record(&NodeRef::taut_binding().bind(&value.edges)) { return false; }
}
if index == 7 {
for (index0, item0) in value.lexical_scopes.iter().enumerate() {
visitor.push_index(index0);
if !visitor.record(&CapturedLexicalScope::taut_binding().bind(item0)) { return false; }
visitor.pop();
}
}
if index == 8 {
if let Some(child) = &value.projection_of {
if !visitor.record(&NodeRef::taut_binding().bind(child)) { return false; }
}
}
if index == 9 {
for (index0, item0) in value.projection_members.iter().enumerate() {
visitor.push_index(index0);
if !visitor.record(&ProjectionMember::taut_binding().bind(item0)) { return false; }
visitor.pop();
}
}
true });
pub static BINDING_ComponentEdgeRecord: &SchemaBinding<ComponentEdgeRecord> = &SchemaBinding::new(MessageDescriptor::new("ComponentEdgeRecord", "garns.resolved_graph.v2.ComponentEdgeRecord", 1, &[
FieldDescriptor::new("source_view", Some("source_view"), 1, TypeDescriptor::Message(NodeRef::descriptor), "required", false, false, &[]),
FieldDescriptor::new("target_view", Some("target_view"), 2, TypeDescriptor::Message(NodeRef::descriptor), "required", false, false, &[]),
FieldDescriptor::new("role", Some("role"), 3, TypeDescriptor::Enum(ComponentEdgeRole::descriptor), "required", false, false, &[]),
FieldDescriptor::new("alias", Some("alias"), 4, TypeDescriptor::String, "nullable", false, false, &[]),
FieldDescriptor::new("visibility", Some("visibility"), 5, TypeDescriptor::Enum(Visibility::descriptor), "required", false, false, &[]),
FieldDescriptor::new("origin", Some("origin"), 6, TypeDescriptor::Message(OriginRecord::descriptor), "nullable", false, false, &[]),
FieldDescriptor::new("binding_formal", Some("binding_formal"), 7, TypeDescriptor::Message(NodeRef::descriptor), "nullable", false, false, &[]),
], &[
], &[], &[], &[], Some(8), &[], &[("max_depth", OptionValue::Int(32)), ("max_encoded_len", OptionValue::Null)]), check_external, |value, index| {
match index {
0 => FieldState::new(true, None),
1 => FieldState::new(true, None),
2 => FieldState::new(true, Some(value.role.wire())),
3 => match &value.alias { Some(v) => FieldState::from_primitive(PrimitiveValue::String(v)), None => FieldState::new(false, None) },
4 => FieldState::new(true, Some(value.visibility.wire())),
5 => FieldState::new(value.origin.is_some(), None),
6 => FieldState::new(value.binding_formal.is_some(), None),
_ => panic!("Taut typed binding field mismatch: regenerate artifact"),
}
}, |value, index, visitor| {
if index == 0 {
if !visitor.record(&NodeRef::taut_binding().bind(&value.source_view)) { return false; }
}
if index == 1 {
if !visitor.record(&NodeRef::taut_binding().bind(&value.target_view)) { return false; }
}
if index == 5 {
if let Some(child) = &value.origin {
if !visitor.record(&OriginRecord::taut_binding().bind(child)) { return false; }
}
}
if index == 6 {
if let Some(child) = &value.binding_formal {
if !visitor.record(&NodeRef::taut_binding().bind(child)) { return false; }
}
}
true });
pub static BINDING_LookupRecord: &SchemaBinding<LookupRecord> = &SchemaBinding::new(MessageDescriptor::new("LookupRecord", "garns.resolved_graph.v2.LookupRecord", 1, &[
FieldDescriptor::new("root_world", Some("root_world"), 1, TypeDescriptor::Message(NodeRef::descriptor), "required", false, false, &[]),
FieldDescriptor::new("context_view", Some("context_view"), 2, TypeDescriptor::Message(NodeRef::descriptor), "required", false, false, &[]),
FieldDescriptor::new("mode", Some("mode"), 3, TypeDescriptor::Enum(LookupMode::descriptor), "required", false, false, &[]),
FieldDescriptor::new("path", Some("path"), 4, TypeDescriptor::List(&TypeDescriptor::String), "required", false, false, &[]),
FieldDescriptor::new("outcome", Some("outcome"), 5, TypeDescriptor::Enum(LookupOutcome::descriptor), "required", false, false, &[]),
FieldDescriptor::new("selected_source", Some("selected_source"), 6, TypeDescriptor::Message(NodeRef::descriptor), "nullable", false, false, &[]),
FieldDescriptor::new("target", Some("target"), 7, TypeDescriptor::Message(NodeRef::descriptor), "nullable", false, false, &[]),
FieldDescriptor::new("continuation_view", Some("continuation_view"), 8, TypeDescriptor::Message(NodeRef::descriptor), "nullable", false, false, &[]),
FieldDescriptor::new("candidates", Some("candidates"), 9, TypeDescriptor::Message(NodeRef::descriptor), "required", false, false, &[]),
FieldDescriptor::new("unavailable_reason", Some("unavailable_reason"), 10, TypeDescriptor::Enum(LookupUnavailableReason::descriptor), "nullable", false, false, &[]),
], &[
], &[], &[], &[], Some(11), &[], &[("max_depth", OptionValue::Int(32)), ("max_encoded_len", OptionValue::Null)]), check_external, |value, index| {
match index {
0 => FieldState::new(true, None),
1 => FieldState::new(true, None),
2 => FieldState::new(true, Some(value.mode.wire())),
3 => FieldState::new(true, None),
4 => FieldState::new(true, Some(value.outcome.wire())),
5 => FieldState::new(value.selected_source.is_some(), None),
6 => FieldState::new(value.target.is_some(), None),
7 => FieldState::new(value.continuation_view.is_some(), None),
8 => FieldState::new(true, None),
9 => FieldState::new(value.unavailable_reason.is_some(), value.unavailable_reason.as_ref().map(|v| v.wire())),
_ => panic!("Taut typed binding field mismatch: regenerate artifact"),
}
}, |value, index, visitor| {
if index == 0 {
if !visitor.record(&NodeRef::taut_binding().bind(&value.root_world)) { return false; }
}
if index == 1 {
if !visitor.record(&NodeRef::taut_binding().bind(&value.context_view)) { return false; }
}
if index == 5 {
if let Some(child) = &value.selected_source {
if !visitor.record(&NodeRef::taut_binding().bind(child)) { return false; }
}
}
if index == 6 {
if let Some(child) = &value.target {
if !visitor.record(&NodeRef::taut_binding().bind(child)) { return false; }
}
}
if index == 7 {
if let Some(child) = &value.continuation_view {
if !visitor.record(&NodeRef::taut_binding().bind(child)) { return false; }
}
}
if index == 8 {
if !visitor.record(&NodeRef::taut_binding().bind(&value.candidates)) { return false; }
}
true });
pub static BINDING_ResourceDetails: &SchemaBinding<ResourceDetails> = &SchemaBinding::new(MessageDescriptor::new("ResourceDetails", "garns.resolved_graph.v2.ResourceDetails", 1, &[
FieldDescriptor::new("row_type", Some("row_type"), 1, TypeDescriptor::Message(NodeRef::descriptor), "nullable", false, false, &[]),
FieldDescriptor::new("fields", Some("fields"), 2, TypeDescriptor::Message(NodeRef::descriptor), "required", false, false, &[]),
FieldDescriptor::new("identity_paths", Some("identity_paths"), 3, TypeDescriptor::List(&TypeDescriptor::Message(NamePath::descriptor)), "nullable", false, false, &[]),
FieldDescriptor::new("constraints", Some("constraints"), 4, TypeDescriptor::Message(NodeRef::descriptor), "required", false, false, &[]),
FieldDescriptor::new("target_name", Some("target_name"), 5, TypeDescriptor::Message(NodeRef::descriptor), "nullable", false, false, &[]),
], &[
], &[], &[], &[], Some(6), &[], &[("max_depth", OptionValue::Int(32)), ("max_encoded_len", OptionValue::Null)]), check_external, |value, index| {
match index {
0 => FieldState::new(value.row_type.is_some(), None),
1 => FieldState::new(true, None),
2 => FieldState::new(value.identity_paths.is_some(), None),
3 => FieldState::new(true, None),
4 => FieldState::new(value.target_name.is_some(), None),
_ => panic!("Taut typed binding field mismatch: regenerate artifact"),
}
}, |value, index, visitor| {
if index == 0 {
if let Some(child) = &value.row_type {
if !visitor.record(&NodeRef::taut_binding().bind(child)) { return false; }
}
}
if index == 1 {
if !visitor.record(&NodeRef::taut_binding().bind(&value.fields)) { return false; }
}
if index == 2 {
if let Some(child) = &value.identity_paths {
for (index0, item0) in child.iter().enumerate() {
visitor.push_index(index0);
if !visitor.record(&NamePath::taut_binding().bind(item0)) { return false; }
visitor.pop();
}
}
}
if index == 3 {
if !visitor.record(&NodeRef::taut_binding().bind(&value.constraints)) { return false; }
}
if index == 4 {
if let Some(child) = &value.target_name {
if !visitor.record(&NodeRef::taut_binding().bind(child)) { return false; }
}
}
true });
pub static BINDING_RelationDetails: &SchemaBinding<RelationDetails> = &SchemaBinding::new(MessageDescriptor::new("RelationDetails", "garns.resolved_graph.v2.RelationDetails", 1, &[
FieldDescriptor::new("declared_row", Some("declared_row"), 1, TypeDescriptor::Message(NodeRef::descriptor), "required", false, false, &[]),
FieldDescriptor::new("key_paths", Some("key_paths"), 2, TypeDescriptor::List(&TypeDescriptor::Message(NamePath::descriptor)), "required", false, false, &[]),
FieldDescriptor::new("query", Some("query"), 3, TypeDescriptor::Message(NodeRef::descriptor), "nullable", false, false, &[]),
FieldDescriptor::new("forwarded_fields", Some("forwarded_fields"), 4, TypeDescriptor::Message(NodeRef::descriptor), "required", false, false, &[]),
], &[
], &[], &[], &[], Some(5), &[], &[("max_depth", OptionValue::Int(32)), ("max_encoded_len", OptionValue::Null)]), check_external, |value, index| {
match index {
0 => FieldState::new(true, None),
1 => FieldState::new(true, None),
2 => FieldState::new(value.query.is_some(), None),
3 => FieldState::new(true, None),
_ => panic!("Taut typed binding field mismatch: regenerate artifact"),
}
}, |value, index, visitor| {
if index == 0 {
if !visitor.record(&NodeRef::taut_binding().bind(&value.declared_row)) { return false; }
}
if index == 1 {
for (index0, item0) in value.key_paths.iter().enumerate() {
visitor.push_index(index0);
if !visitor.record(&NamePath::taut_binding().bind(item0)) { return false; }
visitor.pop();
}
}
if index == 2 {
if let Some(child) = &value.query {
if !visitor.record(&NodeRef::taut_binding().bind(child)) { return false; }
}
}
if index == 3 {
if !visitor.record(&NodeRef::taut_binding().bind(&value.forwarded_fields)) { return false; }
}
true });
pub static BINDING_TypeDetails: &SchemaBinding<TypeDetails> = &SchemaBinding::new(MessageDescriptor::new("TypeDetails", "garns.resolved_graph.v2.TypeDetails", 1, &[
FieldDescriptor::new("base_type", Some("base_type"), 1, TypeDescriptor::Message(NodeRef::descriptor), "nullable", false, false, &[]),
FieldDescriptor::new("requires", Some("requires"), 2, TypeDescriptor::Message(NodeRef::descriptor), "required", false, false, &[]),
FieldDescriptor::new("fields", Some("fields"), 3, TypeDescriptor::Message(NodeRef::descriptor), "required", false, false, &[]),
], &[
], &[], &[], &[], Some(4), &[], &[("max_depth", OptionValue::Int(32)), ("max_encoded_len", OptionValue::Null)]), check_external, |value, index| {
match index {
0 => FieldState::new(value.base_type.is_some(), None),
1 => FieldState::new(true, None),
2 => FieldState::new(true, None),
_ => panic!("Taut typed binding field mismatch: regenerate artifact"),
}
}, |value, index, visitor| {
if index == 0 {
if let Some(child) = &value.base_type {
if !visitor.record(&NodeRef::taut_binding().bind(child)) { return false; }
}
}
if index == 1 {
if !visitor.record(&NodeRef::taut_binding().bind(&value.requires)) { return false; }
}
if index == 2 {
if !visitor.record(&NodeRef::taut_binding().bind(&value.fields)) { return false; }
}
true });
pub static BINDING_FieldDetails: &SchemaBinding<FieldDetails> = &SchemaBinding::new(MessageDescriptor::new("FieldDetails", "garns.resolved_graph.v2.FieldDetails", 1, &[
FieldDescriptor::new("declared_type", Some("declared_type"), 1, TypeDescriptor::Message(NodeRef::descriptor), "required", false, false, &[]),
FieldDescriptor::new("default_expressions", Some("default_expressions"), 2, TypeDescriptor::Message(NodeRef::descriptor), "nullable", false, false, &[]),
FieldDescriptor::new("policy_expressions", Some("policy_expressions"), 3, TypeDescriptor::Message(NodeRef::descriptor), "nullable", false, false, &[]),
], &[
], &[], &[], &[], Some(4), &[], &[("max_depth", OptionValue::Int(32)), ("max_encoded_len", OptionValue::Null)]), check_external, |value, index| {
match index {
0 => FieldState::new(true, None),
1 => FieldState::new(value.default_expressions.is_some(), None),
2 => FieldState::new(value.policy_expressions.is_some(), None),
_ => panic!("Taut typed binding field mismatch: regenerate artifact"),
}
}, |value, index, visitor| {
if index == 0 {
if !visitor.record(&NodeRef::taut_binding().bind(&value.declared_type)) { return false; }
}
if index == 1 {
if let Some(child) = &value.default_expressions {
if !visitor.record(&NodeRef::taut_binding().bind(child)) { return false; }
}
}
if index == 2 {
if let Some(child) = &value.policy_expressions {
if !visitor.record(&NodeRef::taut_binding().bind(child)) { return false; }
}
}
true });
pub static BINDING_CallableDetails: &SchemaBinding<CallableDetails> = &SchemaBinding::new(MessageDescriptor::new("CallableDetails", "garns.resolved_graph.v2.CallableDetails", 1, &[
FieldDescriptor::new("parameters", Some("parameters"), 1, TypeDescriptor::Message(NodeRef::descriptor), "required", false, false, &[]),
FieldDescriptor::new("body", Some("body"), 2, TypeDescriptor::Message(NodeRef::descriptor), "nullable", false, false, &[]),
FieldDescriptor::new("implementation_kind", Some("implementation_kind"), 3, TypeDescriptor::Enum(ImplementationKind::descriptor), "required", false, false, &[]),
], &[
], &[], &[], &[], Some(4), &[], &[("max_depth", OptionValue::Int(32)), ("max_encoded_len", OptionValue::Null)]), check_external, |value, index| {
match index {
0 => FieldState::new(true, None),
1 => FieldState::new(value.body.is_some(), None),
2 => FieldState::new(true, Some(value.implementation_kind.wire())),
_ => panic!("Taut typed binding field mismatch: regenerate artifact"),
}
}, |value, index, visitor| {
if index == 0 {
if !visitor.record(&NodeRef::taut_binding().bind(&value.parameters)) { return false; }
}
if index == 1 {
if let Some(child) = &value.body {
if !visitor.record(&NodeRef::taut_binding().bind(child)) { return false; }
}
}
true });
pub static BINDING_ConceptDetails: &SchemaBinding<ConceptDetails> = &SchemaBinding::new(MessageDescriptor::new("ConceptDetails", "garns.resolved_graph.v2.ConceptDetails", 1, &[
FieldDescriptor::new("condition", Some("condition"), 1, TypeDescriptor::Message(NodeRef::descriptor), "required", false, false, &[]),
], &[
], &[], &[], &[], Some(2), &[], &[("max_depth", OptionValue::Int(32)), ("max_encoded_len", OptionValue::Null)]), check_external, |value, index| {
match index {
0 => FieldState::new(true, None),
_ => panic!("Taut typed binding field mismatch: regenerate artifact"),
}
}, |value, index, visitor| {
if index == 0 {
if !visitor.record(&NodeRef::taut_binding().bind(&value.condition)) { return false; }
}
true });
pub static BINDING_DeclarationRecord: &SchemaBinding<DeclarationRecord> = &SchemaBinding::new(MessageDescriptor::new("DeclarationRecord", "garns.resolved_graph.v2.DeclarationRecord", 1, &[
FieldDescriptor::new("view", Some("view"), 1, TypeDescriptor::Enum(DeclarationView::descriptor), "required", false, false, &[]),
FieldDescriptor::new("kind", Some("kind"), 2, TypeDescriptor::String, "required", false, false, &[]),
FieldDescriptor::new("name", Some("name"), 3, TypeDescriptor::String, "required", false, false, &[]),
FieldDescriptor::new("path", Some("path"), 4, TypeDescriptor::List(&TypeDescriptor::String), "required", false, false, &[]),
FieldDescriptor::new("origin", Some("origin"), 5, TypeDescriptor::Message(OriginRecord::descriptor), "nullable", false, false, &[]),
FieldDescriptor::new("bindings", Some("bindings"), 6, TypeDescriptor::Message(NodeRef::descriptor), "required", false, false, &[]),
FieldDescriptor::new("arguments", Some("arguments"), 7, TypeDescriptor::Message(NodeRef::descriptor), "required", false, false, &[]),
FieldDescriptor::new("template_requirements", Some("template_requirements"), 8, TypeDescriptor::Message(NodeRef::descriptor), "required", false, false, &[]),
FieldDescriptor::new("target_scopes", Some("target_scopes"), 9, TypeDescriptor::Message(NodeRef::descriptor), "required", false, false, &[]),
FieldDescriptor::new("alias_target", Some("alias_target"), 10, TypeDescriptor::Message(NodeRef::descriptor), "nullable", false, false, &[]),
FieldDescriptor::new("constant_value", Some("constant_value"), 11, TypeDescriptor::Message(NodeRef::descriptor), "nullable", false, false, &[]),
FieldDescriptor::new("world", Some("world"), 12, TypeDescriptor::Message(WorldDetails::descriptor), "nullable", false, false, &[]),
FieldDescriptor::new("resource", Some("resource"), 13, TypeDescriptor::Message(ResourceDetails::descriptor), "nullable", false, false, &[]),
FieldDescriptor::new("type_details", Some("type_details"), 14, TypeDescriptor::Message(TypeDetails::descriptor), "nullable", false, false, &[]),
FieldDescriptor::new("field", Some("field"), 15, TypeDescriptor::Message(FieldDetails::descriptor), "nullable", false, false, &[]),
FieldDescriptor::new("callable", Some("callable"), 16, TypeDescriptor::Message(CallableDetails::descriptor), "nullable", false, false, &[]),
FieldDescriptor::new("concept", Some("concept"), 17, TypeDescriptor::Message(ConceptDetails::descriptor), "nullable", false, false, &[]),
FieldDescriptor::new("owner", Some("owner"), 18, TypeDescriptor::Message(NodeRef::descriptor), "nullable", false, false, &[]),
FieldDescriptor::new("component_view", Some("component_view"), 19, TypeDescriptor::Message(NodeRef::descriptor), "nullable", false, false, &[]),
FieldDescriptor::new("relation", Some("relation"), 20, TypeDescriptor::Message(RelationDetails::descriptor), "nullable", false, false, &[]),
FieldDescriptor::new("referent", Some("referent"), 21, TypeDescriptor::Message(NodeRef::descriptor), "nullable", false, false, &[]),
FieldDescriptor::new("role_owner", Some("role_owner"), 22, TypeDescriptor::Message(NodeRef::descriptor), "nullable", false, false, &[]),
FieldDescriptor::new("semantic_reference", Some("semantic_reference"), 23, TypeDescriptor::Message(NodeRef::descriptor), "nullable", false, false, &[]),
], &[
OneOfDescriptor::new("view", DeclarationView::descriptor, false, false, &[OneOfMemberDescriptor::new("declaration", 0, None), OneOfMemberDescriptor::new("world", 1, Some("world")), OneOfMemberDescriptor::new("resource", 2, Some("resource")), OneOfMemberDescriptor::new("type_view", 3, Some("type_details")), OneOfMemberDescriptor::new("field", 4, Some("field")), OneOfMemberDescriptor::new("callable", 5, Some("callable")), OneOfMemberDescriptor::new("concept", 6, Some("concept")), OneOfMemberDescriptor::new("relation", 7, Some("relation"))]),
], &[ConstraintDescriptor::new(ONEOF_RULE, &[("controlling_field", OptionValue::String("view"))])], &[], &[], Some(24), &[], &[("max_depth", OptionValue::Int(32)), ("max_encoded_len", OptionValue::Null)]), check_external, |value, index| {
match index {
0 => FieldState::new(true, Some(value.view.wire())),
1 => FieldState::from_primitive(PrimitiveValue::String(&value.kind)),
2 => FieldState::from_primitive(PrimitiveValue::String(&value.name)),
3 => FieldState::new(true, None),
4 => FieldState::new(value.origin.is_some(), None),
5 => FieldState::new(true, None),
6 => FieldState::new(true, None),
7 => FieldState::new(true, None),
8 => FieldState::new(true, None),
9 => FieldState::new(value.alias_target.is_some(), None),
10 => FieldState::new(value.constant_value.is_some(), None),
11 => FieldState::new(value.world.is_some(), None),
12 => FieldState::new(value.resource.is_some(), None),
13 => FieldState::new(value.type_details.is_some(), None),
14 => FieldState::new(value.field.is_some(), None),
15 => FieldState::new(value.callable.is_some(), None),
16 => FieldState::new(value.concept.is_some(), None),
17 => FieldState::new(value.owner.is_some(), None),
18 => FieldState::new(value.component_view.is_some(), None),
19 => FieldState::new(value.relation.is_some(), None),
20 => FieldState::new(value.referent.is_some(), None),
21 => FieldState::new(value.role_owner.is_some(), None),
22 => FieldState::new(value.semantic_reference.is_some(), None),
_ => panic!("Taut typed binding field mismatch: regenerate artifact"),
}
}, |value, index, visitor| {
if index == 4 {
if let Some(child) = &value.origin {
if !visitor.record(&OriginRecord::taut_binding().bind(child)) { return false; }
}
}
if index == 5 {
if !visitor.record(&NodeRef::taut_binding().bind(&value.bindings)) { return false; }
}
if index == 6 {
if !visitor.record(&NodeRef::taut_binding().bind(&value.arguments)) { return false; }
}
if index == 7 {
if !visitor.record(&NodeRef::taut_binding().bind(&value.template_requirements)) { return false; }
}
if index == 8 {
if !visitor.record(&NodeRef::taut_binding().bind(&value.target_scopes)) { return false; }
}
if index == 9 {
if let Some(child) = &value.alias_target {
if !visitor.record(&NodeRef::taut_binding().bind(child)) { return false; }
}
}
if index == 10 {
if let Some(child) = &value.constant_value {
if !visitor.record(&NodeRef::taut_binding().bind(child)) { return false; }
}
}
if index == 11 {
if let Some(child) = &value.world {
if !visitor.record(&WorldDetails::taut_binding().bind(child)) { return false; }
}
}
if index == 12 {
if let Some(child) = &value.resource {
if !visitor.record(&ResourceDetails::taut_binding().bind(child)) { return false; }
}
}
if index == 13 {
if let Some(child) = &value.type_details {
if !visitor.record(&TypeDetails::taut_binding().bind(child)) { return false; }
}
}
if index == 14 {
if let Some(child) = &value.field {
if !visitor.record(&FieldDetails::taut_binding().bind(child)) { return false; }
}
}
if index == 15 {
if let Some(child) = &value.callable {
if !visitor.record(&CallableDetails::taut_binding().bind(child)) { return false; }
}
}
if index == 16 {
if let Some(child) = &value.concept {
if !visitor.record(&ConceptDetails::taut_binding().bind(child)) { return false; }
}
}
if index == 17 {
if let Some(child) = &value.owner {
if !visitor.record(&NodeRef::taut_binding().bind(child)) { return false; }
}
}
if index == 18 {
if let Some(child) = &value.component_view {
if !visitor.record(&NodeRef::taut_binding().bind(child)) { return false; }
}
}
if index == 19 {
if let Some(child) = &value.relation {
if !visitor.record(&RelationDetails::taut_binding().bind(child)) { return false; }
}
}
if index == 20 {
if let Some(child) = &value.referent {
if !visitor.record(&NodeRef::taut_binding().bind(child)) { return false; }
}
}
if index == 21 {
if let Some(child) = &value.role_owner {
if !visitor.record(&NodeRef::taut_binding().bind(child)) { return false; }
}
}
if index == 22 {
if let Some(child) = &value.semantic_reference {
if !visitor.record(&NodeRef::taut_binding().bind(child)) { return false; }
}
}
true });
pub static BINDING_BindingRecord: &SchemaBinding<BindingRecord> = &SchemaBinding::new(MessageDescriptor::new("BindingRecord", "garns.resolved_graph.v2.BindingRecord", 1, &[
FieldDescriptor::new("formal", Some("formal"), 1, TypeDescriptor::Message(NodeRef::descriptor), "required", false, false, &[]),
FieldDescriptor::new("actual", Some("actual"), 2, TypeDescriptor::Message(NodeRef::descriptor), "required", false, false, &[]),
], &[
], &[], &[], &[], Some(3), &[], &[("max_depth", OptionValue::Int(32)), ("max_encoded_len", OptionValue::Null)]), check_external, |value, index| {
match index {
0 => FieldState::new(true, None),
1 => FieldState::new(true, None),
_ => panic!("Taut typed binding field mismatch: regenerate artifact"),
}
}, |value, index, visitor| {
if index == 0 {
if !visitor.record(&NodeRef::taut_binding().bind(&value.formal)) { return false; }
}
if index == 1 {
if !visitor.record(&NodeRef::taut_binding().bind(&value.actual)) { return false; }
}
true });
pub static BINDING_TargetAttachmentRecord: &SchemaBinding<TargetAttachmentRecord> = &SchemaBinding::new(MessageDescriptor::new("TargetAttachmentRecord", "garns.resolved_graph.v2.TargetAttachmentRecord", 1, &[
FieldDescriptor::new("module", Some("module"), 1, TypeDescriptor::Message(NodeRef::descriptor), "required", false, false, &[]),
FieldDescriptor::new("owner_path", Some("owner_path"), 2, TypeDescriptor::List(&TypeDescriptor::String), "required", false, false, &[]),
FieldDescriptor::new("origin", Some("origin"), 3, TypeDescriptor::Message(OriginRecord::descriptor), "nullable", false, false, &[]),
], &[
], &[], &[], &[], Some(4), &[], &[("max_depth", OptionValue::Int(32)), ("max_encoded_len", OptionValue::Null)]), check_external, |value, index| {
match index {
0 => FieldState::new(true, None),
1 => FieldState::new(true, None),
2 => FieldState::new(value.origin.is_some(), None),
_ => panic!("Taut typed binding field mismatch: regenerate artifact"),
}
}, |value, index, visitor| {
if index == 0 {
if !visitor.record(&NodeRef::taut_binding().bind(&value.module)) { return false; }
}
if index == 2 {
if let Some(child) = &value.origin {
if !visitor.record(&OriginRecord::taut_binding().bind(child)) { return false; }
}
}
true });
pub static BINDING_NameExpressionDetails: &SchemaBinding<NameExpressionDetails> = &SchemaBinding::new(MessageDescriptor::new("NameExpressionDetails", "garns.resolved_graph.v2.NameExpressionDetails", 1, &[
FieldDescriptor::new("referenced_declaration", Some("referenced_declaration"), 1, TypeDescriptor::Message(NodeRef::descriptor), "required", false, false, &[]),
], &[
], &[], &[], &[], Some(2), &[], &[("max_depth", OptionValue::Int(32)), ("max_encoded_len", OptionValue::Null)]), check_external, |value, index| {
match index {
0 => FieldState::new(true, None),
_ => panic!("Taut typed binding field mismatch: regenerate artifact"),
}
}, |value, index, visitor| {
if index == 0 {
if !visitor.record(&NodeRef::taut_binding().bind(&value.referenced_declaration)) { return false; }
}
true });
pub static BINDING_CallExpressionDetails: &SchemaBinding<CallExpressionDetails> = &SchemaBinding::new(MessageDescriptor::new("CallExpressionDetails", "garns.resolved_graph.v2.CallExpressionDetails", 1, &[
FieldDescriptor::new("callee", Some("callee"), 1, TypeDescriptor::Message(NodeRef::descriptor), "required", false, false, &[]),
FieldDescriptor::new("arguments", Some("arguments"), 2, TypeDescriptor::Message(NodeRef::descriptor), "required", false, false, &[]),
], &[
], &[], &[], &[], Some(3), &[], &[("max_depth", OptionValue::Int(32)), ("max_encoded_len", OptionValue::Null)]), check_external, |value, index| {
match index {
0 => FieldState::new(true, None),
1 => FieldState::new(true, None),
_ => panic!("Taut typed binding field mismatch: regenerate artifact"),
}
}, |value, index, visitor| {
if index == 0 {
if !visitor.record(&NodeRef::taut_binding().bind(&value.callee)) { return false; }
}
if index == 1 {
if !visitor.record(&NodeRef::taut_binding().bind(&value.arguments)) { return false; }
}
true });
pub static BINDING_ConceptExpressionDetails: &SchemaBinding<ConceptExpressionDetails> = &SchemaBinding::new(MessageDescriptor::new("ConceptExpressionDetails", "garns.resolved_graph.v2.ConceptExpressionDetails", 1, &[
FieldDescriptor::new("concept", Some("concept"), 1, TypeDescriptor::Message(NodeRef::descriptor), "required", false, false, &[]),
FieldDescriptor::new("arguments", Some("arguments"), 2, TypeDescriptor::Message(NodeRef::descriptor), "required", false, false, &[]),
], &[
], &[], &[], &[], Some(3), &[], &[("max_depth", OptionValue::Int(32)), ("max_encoded_len", OptionValue::Null)]), check_external, |value, index| {
match index {
0 => FieldState::new(true, None),
1 => FieldState::new(true, None),
_ => panic!("Taut typed binding field mismatch: regenerate artifact"),
}
}, |value, index, visitor| {
if index == 0 {
if !visitor.record(&NodeRef::taut_binding().bind(&value.concept)) { return false; }
}
if index == 1 {
if !visitor.record(&NodeRef::taut_binding().bind(&value.arguments)) { return false; }
}
true });
pub static BINDING_LiteralExpressionDetails: &SchemaBinding<LiteralExpressionDetails> = &SchemaBinding::new(MessageDescriptor::new("LiteralExpressionDetails", "garns.resolved_graph.v2.LiteralExpressionDetails", 1, &[
FieldDescriptor::new("value", Some("value"), 1, TypeDescriptor::Message(NodeRef::descriptor), "required", false, false, &[]),
], &[
], &[], &[], &[], Some(2), &[], &[("max_depth", OptionValue::Int(32)), ("max_encoded_len", OptionValue::Null)]), check_external, |value, index| {
match index {
0 => FieldState::new(true, None),
_ => panic!("Taut typed binding field mismatch: regenerate artifact"),
}
}, |value, index, visitor| {
if index == 0 {
if !visitor.record(&NodeRef::taut_binding().bind(&value.value)) { return false; }
}
true });
pub static BINDING_ValidationExpressionDetails: &SchemaBinding<ValidationExpressionDetails> = &SchemaBinding::new(MessageDescriptor::new("ValidationExpressionDetails", "garns.resolved_graph.v2.ValidationExpressionDetails", 1, &[
FieldDescriptor::new("validation_owner", Some("validation_owner"), 1, TypeDescriptor::Message(NodeRef::descriptor), "required", false, false, &[]),
], &[
], &[], &[], &[], Some(2), &[], &[("max_depth", OptionValue::Int(32)), ("max_encoded_len", OptionValue::Null)]), check_external, |value, index| {
match index {
0 => FieldState::new(true, None),
_ => panic!("Taut typed binding field mismatch: regenerate artifact"),
}
}, |value, index, visitor| {
if index == 0 {
if !visitor.record(&NodeRef::taut_binding().bind(&value.validation_owner)) { return false; }
}
true });
pub static BINDING_ExpressionRecord: &SchemaBinding<ExpressionRecord> = &SchemaBinding::new(MessageDescriptor::new("ExpressionRecord", "garns.resolved_graph.v2.ExpressionRecord", 1, &[
FieldDescriptor::new("view", Some("view"), 1, TypeDescriptor::Enum(ExpressionView::descriptor), "required", false, false, &[]),
FieldDescriptor::new("syntax_kind", Some("syntax_kind"), 2, TypeDescriptor::String, "required", false, false, &[]),
FieldDescriptor::new("children", Some("children"), 3, TypeDescriptor::Message(NodeRef::descriptor), "required", false, false, &[]),
FieldDescriptor::new("result_type", Some("result_type"), 4, TypeDescriptor::Message(NodeRef::descriptor), "nullable", false, false, &[]),
FieldDescriptor::new("syntax", Some("syntax"), 5, TypeDescriptor::Message(NodeRef::descriptor), "required", false, false, &[]),
FieldDescriptor::new("name_details", Some("name_details"), 6, TypeDescriptor::Message(NameExpressionDetails::descriptor), "nullable", false, false, &[]),
FieldDescriptor::new("call", Some("call"), 7, TypeDescriptor::Message(CallExpressionDetails::descriptor), "nullable", false, false, &[]),
FieldDescriptor::new("concept_application", Some("concept_application"), 8, TypeDescriptor::Message(ConceptExpressionDetails::descriptor), "nullable", false, false, &[]),
FieldDescriptor::new("literal", Some("literal"), 9, TypeDescriptor::Message(LiteralExpressionDetails::descriptor), "nullable", false, false, &[]),
FieldDescriptor::new("validation_input", Some("validation_input"), 10, TypeDescriptor::Message(ValidationExpressionDetails::descriptor), "nullable", false, false, &[]),
], &[
OneOfDescriptor::new("view", ExpressionView::descriptor, false, false, &[OneOfMemberDescriptor::new("structural", 0, None), OneOfMemberDescriptor::new("name", 1, Some("name_details")), OneOfMemberDescriptor::new("call", 2, Some("call")), OneOfMemberDescriptor::new("concept_application", 3, Some("concept_application")), OneOfMemberDescriptor::new("literal", 4, Some("literal")), OneOfMemberDescriptor::new("validation_input", 5, Some("validation_input"))]),
], &[ConstraintDescriptor::new(ONEOF_RULE, &[("controlling_field", OptionValue::String("view"))])], &[], &[], Some(11), &[], &[("max_depth", OptionValue::Int(32)), ("max_encoded_len", OptionValue::Null)]), check_external, |value, index| {
match index {
0 => FieldState::new(true, Some(value.view.wire())),
1 => FieldState::from_primitive(PrimitiveValue::String(&value.syntax_kind)),
2 => FieldState::new(true, None),
3 => FieldState::new(value.result_type.is_some(), None),
4 => FieldState::new(true, None),
5 => FieldState::new(value.name_details.is_some(), None),
6 => FieldState::new(value.call.is_some(), None),
7 => FieldState::new(value.concept_application.is_some(), None),
8 => FieldState::new(value.literal.is_some(), None),
9 => FieldState::new(value.validation_input.is_some(), None),
_ => panic!("Taut typed binding field mismatch: regenerate artifact"),
}
}, |value, index, visitor| {
if index == 2 {
if !visitor.record(&NodeRef::taut_binding().bind(&value.children)) { return false; }
}
if index == 3 {
if let Some(child) = &value.result_type {
if !visitor.record(&NodeRef::taut_binding().bind(child)) { return false; }
}
}
if index == 4 {
if !visitor.record(&NodeRef::taut_binding().bind(&value.syntax)) { return false; }
}
if index == 5 {
if let Some(child) = &value.name_details {
if !visitor.record(&NameExpressionDetails::taut_binding().bind(child)) { return false; }
}
}
if index == 6 {
if let Some(child) = &value.call {
if !visitor.record(&CallExpressionDetails::taut_binding().bind(child)) { return false; }
}
}
if index == 7 {
if let Some(child) = &value.concept_application {
if !visitor.record(&ConceptExpressionDetails::taut_binding().bind(child)) { return false; }
}
}
if index == 8 {
if let Some(child) = &value.literal {
if !visitor.record(&LiteralExpressionDetails::taut_binding().bind(child)) { return false; }
}
}
if index == 9 {
if let Some(child) = &value.validation_input {
if !visitor.record(&ValidationExpressionDetails::taut_binding().bind(child)) { return false; }
}
}
true });
pub static BINDING_CallArgumentRecord: &SchemaBinding<CallArgumentRecord> = &SchemaBinding::new(MessageDescriptor::new("CallArgumentRecord", "garns.resolved_graph.v2.CallArgumentRecord", 1, &[
FieldDescriptor::new("label", Some("label"), 1, TypeDescriptor::String, "nullable", false, false, &[]),
FieldDescriptor::new("expression", Some("expression"), 2, TypeDescriptor::Message(NodeRef::descriptor), "required", false, false, &[]),
], &[
], &[], &[], &[], Some(3), &[], &[("max_depth", OptionValue::Int(32)), ("max_encoded_len", OptionValue::Null)]), check_external, |value, index| {
match index {
0 => match &value.label { Some(v) => FieldState::from_primitive(PrimitiveValue::String(v)), None => FieldState::new(false, None) },
1 => FieldState::new(true, None),
_ => panic!("Taut typed binding field mismatch: regenerate artifact"),
}
}, |value, index, visitor| {
if index == 1 {
if !visitor.record(&NodeRef::taut_binding().bind(&value.expression)) { return false; }
}
true });
pub static BINDING_SyntaxRecord: &SchemaBinding<SyntaxRecord> = &SchemaBinding::new(MessageDescriptor::new("SyntaxRecord", "garns.resolved_graph.v2.SyntaxRecord", 1, &[
FieldDescriptor::new("form", Some("form"), 1, TypeDescriptor::Enum(SyntaxForm::descriptor), "required", false, false, &[]),
FieldDescriptor::new("kind", Some("kind"), 2, TypeDescriptor::String, "required", false, false, &[]),
FieldDescriptor::new("text", Some("text"), 3, TypeDescriptor::String, "nullable", false, false, &[]),
FieldDescriptor::new("children", Some("children"), 4, TypeDescriptor::Message(NodeRef::descriptor), "required", false, false, &[]),
FieldDescriptor::new("origin", Some("origin"), 5, TypeDescriptor::Message(OriginRecord::descriptor), "nullable", false, false, &[]),
], &[
], &[], &[], &[], Some(6), &[], &[("max_depth", OptionValue::Int(32)), ("max_encoded_len", OptionValue::Null)]), check_external, |value, index| {
match index {
0 => FieldState::new(true, Some(value.form.wire())),
1 => FieldState::from_primitive(PrimitiveValue::String(&value.kind)),
2 => match &value.text { Some(v) => FieldState::from_primitive(PrimitiveValue::String(v)), None => FieldState::new(false, None) },
3 => FieldState::new(true, None),
4 => FieldState::new(value.origin.is_some(), None),
_ => panic!("Taut typed binding field mismatch: regenerate artifact"),
}
}, |value, index, visitor| {
if index == 3 {
if !visitor.record(&NodeRef::taut_binding().bind(&value.children)) { return false; }
}
if index == 4 {
if let Some(child) = &value.origin {
if !visitor.record(&OriginRecord::taut_binding().bind(child)) { return false; }
}
}
true });
pub static BINDING_RequirementRecord: &SchemaBinding<RequirementRecord> = &SchemaBinding::new(MessageDescriptor::new("RequirementRecord", "garns.resolved_graph.v2.RequirementRecord", 1, &[
FieldDescriptor::new("role", Some("role"), 1, TypeDescriptor::Enum(RequirementRole::descriptor), "required", false, false, &[]),
FieldDescriptor::new("expression", Some("expression"), 2, TypeDescriptor::Message(NodeRef::descriptor), "required", false, false, &[]),
FieldDescriptor::new("origin", Some("origin"), 3, TypeDescriptor::Message(OriginRecord::descriptor), "nullable", false, false, &[]),
], &[
], &[], &[], &[], Some(4), &[], &[("max_depth", OptionValue::Int(32)), ("max_encoded_len", OptionValue::Null)]), check_external, |value, index| {
match index {
0 => FieldState::new(true, Some(value.role.wire())),
1 => FieldState::new(true, None),
2 => FieldState::new(value.origin.is_some(), None),
_ => panic!("Taut typed binding field mismatch: regenerate artifact"),
}
}, |value, index, visitor| {
if index == 1 {
if !visitor.record(&NodeRef::taut_binding().bind(&value.expression)) { return false; }
}
if index == 2 {
if let Some(child) = &value.origin {
if !visitor.record(&OriginRecord::taut_binding().bind(child)) { return false; }
}
}
true });
pub static BINDING_ValueTypeRecord: &SchemaBinding<ValueTypeRecord> = &SchemaBinding::new(MessageDescriptor::new("ValueTypeRecord", "garns.resolved_graph.v2.ValueTypeRecord", 1, &[
FieldDescriptor::new("scalar_kind", Some("scalar_kind"), 1, TypeDescriptor::Enum(ScalarValueKind::descriptor), "required", false, false, &[]),
FieldDescriptor::new("list_depth", Some("list_depth"), 2, TypeDescriptor::String, "required", false, false, &[]),
], &[
], &[], &[], &[], Some(3), &[], &[("max_depth", OptionValue::Int(32)), ("max_encoded_len", OptionValue::Null)]), check_external, |value, index| {
match index {
0 => FieldState::new(true, Some(value.scalar_kind.wire())),
1 => FieldState::from_primitive(PrimitiveValue::String(&value.list_depth)),
_ => panic!("Taut typed binding field mismatch: regenerate artifact"),
}
}, |value, index, visitor| {
true });
pub static BINDING_ListValueDetails: &SchemaBinding<ListValueDetails> = &SchemaBinding::new(MessageDescriptor::new("ListValueDetails", "garns.resolved_graph.v2.ListValueDetails", 1, &[
FieldDescriptor::new("element_type", Some("element_type"), 1, TypeDescriptor::Message(ValueTypeRecord::descriptor), "required", false, false, &[]),
FieldDescriptor::new("items", Some("items"), 2, TypeDescriptor::Message(NodeRef::descriptor), "required", false, false, &[]),
], &[
], &[], &[], &[], Some(3), &[], &[("max_depth", OptionValue::Int(32)), ("max_encoded_len", OptionValue::Null)]), check_external, |value, index| {
match index {
0 => FieldState::new(true, None),
1 => FieldState::new(true, None),
_ => panic!("Taut typed binding field mismatch: regenerate artifact"),
}
}, |value, index, visitor| {
if index == 0 {
if !visitor.record(&ValueTypeRecord::taut_binding().bind(&value.element_type)) { return false; }
}
if index == 1 {
if !visitor.record(&NodeRef::taut_binding().bind(&value.items)) { return false; }
}
true });
pub static BINDING_DecimalLiteralDetails: &SchemaBinding<DecimalLiteralDetails> = &SchemaBinding::new(MessageDescriptor::new("DecimalLiteralDetails", "garns.resolved_graph.v2.DecimalLiteralDetails", 1, &[
FieldDescriptor::new("sign", Some("sign"), 1, TypeDescriptor::Enum(DecimalSign::descriptor), "required", false, false, &[]),
FieldDescriptor::new("coefficient", Some("coefficient"), 2, TypeDescriptor::String, "required", false, false, &[]),
FieldDescriptor::new("exponent", Some("exponent"), 3, TypeDescriptor::String, "required", false, false, &[]),
], &[
], &[], &[], &[], Some(4), &[], &[("max_depth", OptionValue::Int(32)), ("max_encoded_len", OptionValue::Null)]), check_external, |value, index| {
match index {
0 => FieldState::new(true, Some(value.sign.wire())),
1 => FieldState::from_primitive(PrimitiveValue::String(&value.coefficient)),
2 => FieldState::from_primitive(PrimitiveValue::String(&value.exponent)),
_ => panic!("Taut typed binding field mismatch: regenerate artifact"),
}
}, |value, index, visitor| {
true });
pub static BINDING_NullLiteralDetails: &SchemaBinding<NullLiteralDetails> = &SchemaBinding::new(MessageDescriptor::new("NullLiteralDetails", "garns.resolved_graph.v2.NullLiteralDetails", 1, &[
], &[
], &[], &[], &[], Some(1), &[], &[("max_depth", OptionValue::Int(32)), ("max_encoded_len", OptionValue::Null)]), check_external, |value, index| {
panic!("Taut typed binding field mismatch: regenerate artifact")
}, |value, index, visitor| {
true });
pub static BINDING_ValueRecord: &SchemaBinding<ValueRecord> = &SchemaBinding::new(MessageDescriptor::new("ValueRecord", "garns.resolved_graph.v2.ValueRecord", 1, &[
FieldDescriptor::new("kind", Some("kind"), 1, TypeDescriptor::Enum(ValueKind::descriptor), "required", false, false, &[]),
FieldDescriptor::new("integer_value", Some("integer_value"), 2, TypeDescriptor::String, "nullable", false, false, &[]),
FieldDescriptor::new("boolean_value", Some("boolean_value"), 3, TypeDescriptor::Bool, "nullable", false, false, &[]),
FieldDescriptor::new("text_value", Some("text_value"), 4, TypeDescriptor::String, "nullable", false, false, &[]),
FieldDescriptor::new("list_value", Some("list_value"), 5, TypeDescriptor::Message(ListValueDetails::descriptor), "nullable", false, false, &[]),
FieldDescriptor::new("decimal_literal", Some("decimal_literal"), 6, TypeDescriptor::Message(DecimalLiteralDetails::descriptor), "nullable", false, false, &[]),
FieldDescriptor::new("null_literal", Some("null_literal"), 7, TypeDescriptor::Message(NullLiteralDetails::descriptor), "nullable", false, false, &[]),
], &[
OneOfDescriptor::new("kind", ValueKind::descriptor, false, true, &[OneOfMemberDescriptor::new("integer", 0, Some("integer_value")), OneOfMemberDescriptor::new("boolean", 1, Some("boolean_value")), OneOfMemberDescriptor::new("text", 2, Some("text_value")), OneOfMemberDescriptor::new("list_value", 3, Some("list_value")), OneOfMemberDescriptor::new("decimal_literal", 4, Some("decimal_literal")), OneOfMemberDescriptor::new("null_literal", 5, Some("null_literal"))]),
], &[ConstraintDescriptor::new(ONEOF_RULE, &[("controlling_field", OptionValue::String("kind"))])], &[], &[], Some(8), &[], &[("max_depth", OptionValue::Int(32)), ("max_encoded_len", OptionValue::Null)]), check_external, |value, index| {
match index {
0 => FieldState::new(true, Some(value.kind.wire())),
1 => match &value.integer_value { Some(v) => FieldState::from_primitive(PrimitiveValue::String(v)), None => FieldState::new(false, None) },
2 => match &value.boolean_value { Some(v) => FieldState::from_primitive(PrimitiveValue::Bool(*v)), None => FieldState::new(false, None) },
3 => match &value.text_value { Some(v) => FieldState::from_primitive(PrimitiveValue::String(v)), None => FieldState::new(false, None) },
4 => FieldState::new(value.list_value.is_some(), None),
5 => FieldState::new(value.decimal_literal.is_some(), None),
6 => FieldState::new(value.null_literal.is_some(), None),
_ => panic!("Taut typed binding field mismatch: regenerate artifact"),
}
}, |value, index, visitor| {
if index == 4 {
if let Some(child) = &value.list_value {
if !visitor.record(&ListValueDetails::taut_binding().bind(child)) { return false; }
}
}
if index == 5 {
if let Some(child) = &value.decimal_literal {
if !visitor.record(&DecimalLiteralDetails::taut_binding().bind(child)) { return false; }
}
}
if index == 6 {
if let Some(child) = &value.null_literal {
if !visitor.record(&NullLiteralDetails::taut_binding().bind(child)) { return false; }
}
}
true });
pub static BINDING_SymbolicInputRecord: &SchemaBinding<SymbolicInputRecord> = &SchemaBinding::new(MessageDescriptor::new("SymbolicInputRecord", "garns.resolved_graph.v2.SymbolicInputRecord", 1, &[
FieldDescriptor::new("formal", Some("formal"), 1, TypeDescriptor::Message(NodeRef::descriptor), "required", false, false, &[]),
FieldDescriptor::new("role", Some("role"), 2, TypeDescriptor::Enum(SymbolicRole::descriptor), "required", false, false, &[]),
FieldDescriptor::new("constraint", Some("constraint"), 3, TypeDescriptor::Message(NodeRef::descriptor), "nullable", false, false, &[]),
FieldDescriptor::new("origin", Some("origin"), 4, TypeDescriptor::Message(OriginRecord::descriptor), "nullable", false, false, &[]),
], &[
], &[], &[], &[], Some(5), &[], &[("max_depth", OptionValue::Int(32)), ("max_encoded_len", OptionValue::Null)]), check_external, |value, index| {
match index {
0 => FieldState::new(true, None),
1 => FieldState::new(true, Some(value.role.wire())),
2 => FieldState::new(value.constraint.is_some(), None),
3 => FieldState::new(value.origin.is_some(), None),
_ => panic!("Taut typed binding field mismatch: regenerate artifact"),
}
}, |value, index, visitor| {
if index == 0 {
if !visitor.record(&NodeRef::taut_binding().bind(&value.formal)) { return false; }
}
if index == 2 {
if let Some(child) = &value.constraint {
if !visitor.record(&NodeRef::taut_binding().bind(child)) { return false; }
}
}
if index == 3 {
if let Some(child) = &value.origin {
if !visitor.record(&OriginRecord::taut_binding().bind(child)) { return false; }
}
}
true });
pub static BINDING_PendingSegment: &SchemaBinding<PendingSegment> = &SchemaBinding::new(MessageDescriptor::new("PendingSegment", "garns.resolved_graph.v2.PendingSegment", 1, &[
FieldDescriptor::new("kind", Some("kind"), 1, TypeDescriptor::Enum(SegmentKind::descriptor), "required", false, false, &[]),
FieldDescriptor::new("items", Some("items"), 2, TypeDescriptor::Message(NodeRef::descriptor), "nullable", false, false, &[]),
FieldDescriptor::new("expansion", Some("expansion"), 3, TypeDescriptor::Message(NodeRef::descriptor), "nullable", false, false, &[]),
], &[
OneOfDescriptor::new("kind", SegmentKind::descriptor, false, true, &[OneOfMemberDescriptor::new("known", 0, Some("items")), OneOfMemberDescriptor::new("expansion", 1, Some("expansion"))]),
], &[ConstraintDescriptor::new(ONEOF_RULE, &[("controlling_field", OptionValue::String("kind"))])], &[], &[], Some(4), &[], &[("max_depth", OptionValue::Int(32)), ("max_encoded_len", OptionValue::Null)]), check_external, |value, index| {
match index {
0 => FieldState::new(true, Some(value.kind.wire())),
1 => FieldState::new(value.items.is_some(), None),
2 => FieldState::new(value.expansion.is_some(), None),
_ => panic!("Taut typed binding field mismatch: regenerate artifact"),
}
}, |value, index, visitor| {
if index == 1 {
if let Some(child) = &value.items {
if !visitor.record(&NodeRef::taut_binding().bind(child)) { return false; }
}
}
if index == 2 {
if let Some(child) = &value.expansion {
if !visitor.record(&NodeRef::taut_binding().bind(child)) { return false; }
}
}
true });
pub static BINDING_PendingApplicationDetails: &SchemaBinding<PendingApplicationDetails> = &SchemaBinding::new(MessageDescriptor::new("PendingApplicationDetails", "garns.resolved_graph.v2.PendingApplicationDetails", 1, &[
FieldDescriptor::new("family", Some("family"), 1, TypeDescriptor::Message(NodeRef::descriptor), "required", false, false, &[]),
FieldDescriptor::new("segments", Some("segments"), 2, TypeDescriptor::List(&TypeDescriptor::Message(PendingSegment::descriptor)), "required", false, false, &[]),
], &[
], &[], &[], &[], Some(3), &[], &[("max_depth", OptionValue::Int(32)), ("max_encoded_len", OptionValue::Null)]), check_external, |value, index| {
match index {
0 => FieldState::new(true, None),
1 => FieldState::new(true, None),
_ => panic!("Taut typed binding field mismatch: regenerate artifact"),
}
}, |value, index, visitor| {
if index == 0 {
if !visitor.record(&NodeRef::taut_binding().bind(&value.family)) { return false; }
}
if index == 1 {
for (index0, item0) in value.segments.iter().enumerate() {
visitor.push_index(index0);
if !visitor.record(&PendingSegment::taut_binding().bind(item0)) { return false; }
visitor.pop();
}
}
true });
pub static BINDING_PendingEvaluationDetails: &SchemaBinding<PendingEvaluationDetails> = &SchemaBinding::new(MessageDescriptor::new("PendingEvaluationDetails", "garns.resolved_graph.v2.PendingEvaluationDetails", 1, &[
FieldDescriptor::new("syntax", Some("syntax"), 1, TypeDescriptor::Message(NodeRef::descriptor), "required", false, false, &[]),
FieldDescriptor::new("bindings", Some("bindings"), 2, TypeDescriptor::Message(NodeRef::descriptor), "required", false, false, &[]),
], &[
], &[], &[], &[], Some(3), &[], &[("max_depth", OptionValue::Int(32)), ("max_encoded_len", OptionValue::Null)]), check_external, |value, index| {
match index {
0 => FieldState::new(true, None),
1 => FieldState::new(true, None),
_ => panic!("Taut typed binding field mismatch: regenerate artifact"),
}
}, |value, index, visitor| {
if index == 0 {
if !visitor.record(&NodeRef::taut_binding().bind(&value.syntax)) { return false; }
}
if index == 1 {
if !visitor.record(&NodeRef::taut_binding().bind(&value.bindings)) { return false; }
}
true });
pub static BINDING_PendingMemberDetails: &SchemaBinding<PendingMemberDetails> = &SchemaBinding::new(MessageDescriptor::new("PendingMemberDetails", "garns.resolved_graph.v2.PendingMemberDetails", 1, &[
FieldDescriptor::new("receiver", Some("receiver"), 1, TypeDescriptor::Message(NodeRef::descriptor), "required", false, false, &[]),
FieldDescriptor::new("name", Some("name"), 2, TypeDescriptor::String, "required", false, false, &[]),
], &[
], &[], &[], &[], Some(3), &[], &[("max_depth", OptionValue::Int(32)), ("max_encoded_len", OptionValue::Null)]), check_external, |value, index| {
match index {
0 => FieldState::new(true, None),
1 => FieldState::from_primitive(PrimitiveValue::String(&value.name)),
_ => panic!("Taut typed binding field mismatch: regenerate artifact"),
}
}, |value, index, visitor| {
if index == 0 {
if !visitor.record(&NodeRef::taut_binding().bind(&value.receiver)) { return false; }
}
true });
pub static BINDING_PendingIndexDetails: &SchemaBinding<PendingIndexDetails> = &SchemaBinding::new(MessageDescriptor::new("PendingIndexDetails", "garns.resolved_graph.v2.PendingIndexDetails", 1, &[
FieldDescriptor::new("receiver", Some("receiver"), 1, TypeDescriptor::Message(NodeRef::descriptor), "required", false, false, &[]),
FieldDescriptor::new("index", Some("index"), 2, TypeDescriptor::Message(NodeRef::descriptor), "required", false, false, &[]),
], &[
], &[], &[], &[], Some(3), &[], &[("max_depth", OptionValue::Int(32)), ("max_encoded_len", OptionValue::Null)]), check_external, |value, index| {
match index {
0 => FieldState::new(true, None),
1 => FieldState::new(true, None),
_ => panic!("Taut typed binding field mismatch: regenerate artifact"),
}
}, |value, index, visitor| {
if index == 0 {
if !visitor.record(&NodeRef::taut_binding().bind(&value.receiver)) { return false; }
}
if index == 1 {
if !visitor.record(&NodeRef::taut_binding().bind(&value.index)) { return false; }
}
true });
pub static BINDING_PendingRecord: &SchemaBinding<PendingRecord> = &SchemaBinding::new(MessageDescriptor::new("PendingRecord", "garns.resolved_graph.v2.PendingRecord", 1, &[
FieldDescriptor::new("operation", Some("operation"), 1, TypeDescriptor::Enum(PendingOperation::descriptor), "required", false, false, &[]),
FieldDescriptor::new("symbolic_inputs", Some("symbolic_inputs"), 2, TypeDescriptor::Message(NodeRef::descriptor), "required", false, false, &[]),
FieldDescriptor::new("origin", Some("origin"), 3, TypeDescriptor::Message(OriginRecord::descriptor), "nullable", false, false, &[]),
FieldDescriptor::new("application", Some("application"), 4, TypeDescriptor::Message(PendingApplicationDetails::descriptor), "nullable", false, false, &[]),
FieldDescriptor::new("evaluation", Some("evaluation"), 5, TypeDescriptor::Message(PendingEvaluationDetails::descriptor), "nullable", false, false, &[]),
FieldDescriptor::new("member", Some("member"), 6, TypeDescriptor::Message(PendingMemberDetails::descriptor), "nullable", false, false, &[]),
FieldDescriptor::new("index", Some("index"), 7, TypeDescriptor::Message(PendingIndexDetails::descriptor), "nullable", false, false, &[]),
], &[
OneOfDescriptor::new("operation", PendingOperation::descriptor, false, true, &[OneOfMemberDescriptor::new("application", 0, Some("application")), OneOfMemberDescriptor::new("value", 1, Some("evaluation")), OneOfMemberDescriptor::new("expansion", 2, Some("evaluation")), OneOfMemberDescriptor::new("member", 3, Some("member")), OneOfMemberDescriptor::new("index", 4, Some("index"))]),
], &[ConstraintDescriptor::new(ONEOF_RULE, &[("controlling_field", OptionValue::String("operation"))])], &[], &[], Some(8), &[], &[("max_depth", OptionValue::Int(32)), ("max_encoded_len", OptionValue::Null)]), check_external, |value, index| {
match index {
0 => FieldState::new(true, Some(value.operation.wire())),
1 => FieldState::new(true, None),
2 => FieldState::new(value.origin.is_some(), None),
3 => FieldState::new(value.application.is_some(), None),
4 => FieldState::new(value.evaluation.is_some(), None),
5 => FieldState::new(value.member.is_some(), None),
6 => FieldState::new(value.index.is_some(), None),
_ => panic!("Taut typed binding field mismatch: regenerate artifact"),
}
}, |value, index, visitor| {
if index == 1 {
if !visitor.record(&NodeRef::taut_binding().bind(&value.symbolic_inputs)) { return false; }
}
if index == 2 {
if let Some(child) = &value.origin {
if !visitor.record(&OriginRecord::taut_binding().bind(child)) { return false; }
}
}
if index == 3 {
if let Some(child) = &value.application {
if !visitor.record(&PendingApplicationDetails::taut_binding().bind(child)) { return false; }
}
}
if index == 4 {
if let Some(child) = &value.evaluation {
if !visitor.record(&PendingEvaluationDetails::taut_binding().bind(child)) { return false; }
}
}
if index == 5 {
if let Some(child) = &value.member {
if !visitor.record(&PendingMemberDetails::taut_binding().bind(child)) { return false; }
}
}
if index == 6 {
if let Some(child) = &value.index {
if !visitor.record(&PendingIndexDetails::taut_binding().bind(child)) { return false; }
}
}
true });
pub static BINDING_GenericDependencyRecord: &SchemaBinding<GenericDependencyRecord> = &SchemaBinding::new(MessageDescriptor::new("GenericDependencyRecord", "garns.resolved_graph.v2.GenericDependencyRecord", 1, &[
FieldDescriptor::new("pending", Some("pending"), 1, TypeDescriptor::Message(NodeRef::descriptor), "required", false, false, &[]),
FieldDescriptor::new("symbolic_inputs", Some("symbolic_inputs"), 2, TypeDescriptor::Message(NodeRef::descriptor), "required", false, false, &[]),
FieldDescriptor::new("dependents", Some("dependents"), 3, TypeDescriptor::Message(NodeRef::descriptor), "required", false, false, &[]),
FieldDescriptor::new("origin", Some("origin"), 4, TypeDescriptor::Message(OriginRecord::descriptor), "nullable", false, false, &[]),
FieldDescriptor::new("causes", Some("causes"), 5, TypeDescriptor::Message(NodeRef::descriptor), "required", false, false, &[]),
], &[
], &[], &[], &[], Some(6), &[], &[("max_depth", OptionValue::Int(32)), ("max_encoded_len", OptionValue::Null)]), check_external, |value, index| {
match index {
0 => FieldState::new(true, None),
1 => FieldState::new(true, None),
2 => FieldState::new(true, None),
3 => FieldState::new(value.origin.is_some(), None),
4 => FieldState::new(true, None),
_ => panic!("Taut typed binding field mismatch: regenerate artifact"),
}
}, |value, index, visitor| {
if index == 0 {
if !visitor.record(&NodeRef::taut_binding().bind(&value.pending)) { return false; }
}
if index == 1 {
if !visitor.record(&NodeRef::taut_binding().bind(&value.symbolic_inputs)) { return false; }
}
if index == 2 {
if !visitor.record(&NodeRef::taut_binding().bind(&value.dependents)) { return false; }
}
if index == 3 {
if let Some(child) = &value.origin {
if !visitor.record(&OriginRecord::taut_binding().bind(child)) { return false; }
}
}
if index == 4 {
if !visitor.record(&NodeRef::taut_binding().bind(&value.causes)) { return false; }
}
true });
pub static BINDING_CauseRecord: &SchemaBinding<CauseRecord> = &SchemaBinding::new(MessageDescriptor::new("CauseRecord", "garns.resolved_graph.v2.CauseRecord", 1, &[
FieldDescriptor::new("kind", Some("kind"), 1, TypeDescriptor::String, "required", false, false, &[]),
FieldDescriptor::new("label", Some("label"), 2, TypeDescriptor::String, "required", false, false, &[]),
FieldDescriptor::new("origin", Some("origin"), 3, TypeDescriptor::Message(OriginRecord::descriptor), "nullable", false, false, &[]),
FieldDescriptor::new("causes", Some("causes"), 4, TypeDescriptor::Message(NodeRef::descriptor), "required", false, false, &[]),
], &[
], &[], &[], &[], Some(5), &[], &[("max_depth", OptionValue::Int(32)), ("max_encoded_len", OptionValue::Null)]), check_external, |value, index| {
match index {
0 => FieldState::from_primitive(PrimitiveValue::String(&value.kind)),
1 => FieldState::from_primitive(PrimitiveValue::String(&value.label)),
2 => FieldState::new(value.origin.is_some(), None),
3 => FieldState::new(true, None),
_ => panic!("Taut typed binding field mismatch: regenerate artifact"),
}
}, |value, index, visitor| {
if index == 2 {
if let Some(child) = &value.origin {
if !visitor.record(&OriginRecord::taut_binding().bind(child)) { return false; }
}
}
if index == 3 {
if !visitor.record(&NodeRef::taut_binding().bind(&value.causes)) { return false; }
}
true });
pub static BINDING_NodeRecord: &SchemaBinding<NodeRecord> = &SchemaBinding::new(MessageDescriptor::new("NodeRecord", "garns.resolved_graph.v2.NodeRecord", 1, &[
FieldDescriptor::new("tag", Some("tag"), 1, TypeDescriptor::Enum(NodeTag::descriptor), "required", false, false, &[]),
FieldDescriptor::new("declaration", Some("declaration"), 2, TypeDescriptor::Message(DeclarationRecord::descriptor), "nullable", false, false, &[]),
FieldDescriptor::new("binding", Some("binding"), 3, TypeDescriptor::Message(BindingRecord::descriptor), "nullable", false, false, &[]),
FieldDescriptor::new("sequence", Some("sequence"), 4, TypeDescriptor::Message(SequenceRecord::descriptor), "nullable", false, false, &[]),
FieldDescriptor::new("target_attachment", Some("target_attachment"), 5, TypeDescriptor::Message(TargetAttachmentRecord::descriptor), "nullable", false, false, &[]),
FieldDescriptor::new("expression", Some("expression"), 6, TypeDescriptor::Message(ExpressionRecord::descriptor), "nullable", false, false, &[]),
FieldDescriptor::new("call_argument", Some("call_argument"), 7, TypeDescriptor::Message(CallArgumentRecord::descriptor), "nullable", false, false, &[]),
FieldDescriptor::new("syntax", Some("syntax"), 8, TypeDescriptor::Message(SyntaxRecord::descriptor), "nullable", false, false, &[]),
FieldDescriptor::new("requirement", Some("requirement"), 9, TypeDescriptor::Message(RequirementRecord::descriptor), "nullable", false, false, &[]),
FieldDescriptor::new("value", Some("value"), 10, TypeDescriptor::Message(ValueRecord::descriptor), "nullable", false, false, &[]),
FieldDescriptor::new("symbolic_input", Some("symbolic_input"), 11, TypeDescriptor::Message(SymbolicInputRecord::descriptor), "nullable", false, false, &[]),
FieldDescriptor::new("pending", Some("pending"), 12, TypeDescriptor::Message(PendingRecord::descriptor), "nullable", false, false, &[]),
FieldDescriptor::new("generic_dependency", Some("generic_dependency"), 13, TypeDescriptor::Message(GenericDependencyRecord::descriptor), "nullable", false, false, &[]),
FieldDescriptor::new("cause", Some("cause"), 14, TypeDescriptor::Message(CauseRecord::descriptor), "nullable", false, false, &[]),
FieldDescriptor::new("component_view", Some("component_view"), 15, TypeDescriptor::Message(ComponentViewRecord::descriptor), "nullable", false, false, &[]),
FieldDescriptor::new("component_edge", Some("component_edge"), 16, TypeDescriptor::Message(ComponentEdgeRecord::descriptor), "nullable", false, false, &[]),
FieldDescriptor::new("lookup", Some("lookup"), 17, TypeDescriptor::Message(LookupRecord::descriptor), "nullable", false, false, &[]),
], &[
OneOfDescriptor::new("tag", NodeTag::descriptor, false, true, &[OneOfMemberDescriptor::new("declaration", 0, Some("declaration")), OneOfMemberDescriptor::new("binding", 1, Some("binding")), OneOfMemberDescriptor::new("sequence", 2, Some("sequence")), OneOfMemberDescriptor::new("target_attachment", 3, Some("target_attachment")), OneOfMemberDescriptor::new("expression", 4, Some("expression")), OneOfMemberDescriptor::new("call_argument", 5, Some("call_argument")), OneOfMemberDescriptor::new("syntax", 6, Some("syntax")), OneOfMemberDescriptor::new("requirement", 7, Some("requirement")), OneOfMemberDescriptor::new("value", 8, Some("value")), OneOfMemberDescriptor::new("symbolic_input", 9, Some("symbolic_input")), OneOfMemberDescriptor::new("pending", 10, Some("pending")), OneOfMemberDescriptor::new("generic_dependency", 11, Some("generic_dependency")), OneOfMemberDescriptor::new("cause", 12, Some("cause")), OneOfMemberDescriptor::new("component_view", 13, Some("component_view")), OneOfMemberDescriptor::new("component_edge", 14, Some("component_edge")), OneOfMemberDescriptor::new("lookup", 15, Some("lookup"))]),
], &[ConstraintDescriptor::new(ONEOF_RULE, &[("controlling_field", OptionValue::String("tag"))])], &[], &[], Some(18), &[], &[("max_depth", OptionValue::Int(32)), ("max_encoded_len", OptionValue::Null)]), check_external, |value, index| {
match index {
0 => FieldState::new(true, Some(value.tag.wire())),
1 => FieldState::new(value.declaration.is_some(), None),
2 => FieldState::new(value.binding.is_some(), None),
3 => FieldState::new(value.sequence.is_some(), None),
4 => FieldState::new(value.target_attachment.is_some(), None),
5 => FieldState::new(value.expression.is_some(), None),
6 => FieldState::new(value.call_argument.is_some(), None),
7 => FieldState::new(value.syntax.is_some(), None),
8 => FieldState::new(value.requirement.is_some(), None),
9 => FieldState::new(value.value.is_some(), None),
10 => FieldState::new(value.symbolic_input.is_some(), None),
11 => FieldState::new(value.pending.is_some(), None),
12 => FieldState::new(value.generic_dependency.is_some(), None),
13 => FieldState::new(value.cause.is_some(), None),
14 => FieldState::new(value.component_view.is_some(), None),
15 => FieldState::new(value.component_edge.is_some(), None),
16 => FieldState::new(value.lookup.is_some(), None),
_ => panic!("Taut typed binding field mismatch: regenerate artifact"),
}
}, |value, index, visitor| {
if index == 1 {
if let Some(child) = &value.declaration {
if !visitor.record(&DeclarationRecord::taut_binding().bind(child)) { return false; }
}
}
if index == 2 {
if let Some(child) = &value.binding {
if !visitor.record(&BindingRecord::taut_binding().bind(child)) { return false; }
}
}
if index == 3 {
if let Some(child) = &value.sequence {
if !visitor.record(&SequenceRecord::taut_binding().bind(child)) { return false; }
}
}
if index == 4 {
if let Some(child) = &value.target_attachment {
if !visitor.record(&TargetAttachmentRecord::taut_binding().bind(child)) { return false; }
}
}
if index == 5 {
if let Some(child) = &value.expression {
if !visitor.record(&ExpressionRecord::taut_binding().bind(child)) { return false; }
}
}
if index == 6 {
if let Some(child) = &value.call_argument {
if !visitor.record(&CallArgumentRecord::taut_binding().bind(child)) { return false; }
}
}
if index == 7 {
if let Some(child) = &value.syntax {
if !visitor.record(&SyntaxRecord::taut_binding().bind(child)) { return false; }
}
}
if index == 8 {
if let Some(child) = &value.requirement {
if !visitor.record(&RequirementRecord::taut_binding().bind(child)) { return false; }
}
}
if index == 9 {
if let Some(child) = &value.value {
if !visitor.record(&ValueRecord::taut_binding().bind(child)) { return false; }
}
}
if index == 10 {
if let Some(child) = &value.symbolic_input {
if !visitor.record(&SymbolicInputRecord::taut_binding().bind(child)) { return false; }
}
}
if index == 11 {
if let Some(child) = &value.pending {
if !visitor.record(&PendingRecord::taut_binding().bind(child)) { return false; }
}
}
if index == 12 {
if let Some(child) = &value.generic_dependency {
if !visitor.record(&GenericDependencyRecord::taut_binding().bind(child)) { return false; }
}
}
if index == 13 {
if let Some(child) = &value.cause {
if !visitor.record(&CauseRecord::taut_binding().bind(child)) { return false; }
}
}
if index == 14 {
if let Some(child) = &value.component_view {
if !visitor.record(&ComponentViewRecord::taut_binding().bind(child)) { return false; }
}
}
if index == 15 {
if let Some(child) = &value.component_edge {
if !visitor.record(&ComponentEdgeRecord::taut_binding().bind(child)) { return false; }
}
}
if index == 16 {
if let Some(child) = &value.lookup {
if !visitor.record(&LookupRecord::taut_binding().bind(child)) { return false; }
}
}
true });
pub static BINDING_GraphDocument: &SchemaBinding<GraphDocument> = &SchemaBinding::new(MessageDescriptor::new("GraphDocument", "garns.resolved_graph.v2.GraphDocument", 1, &[
FieldDescriptor::new("format", Some("format"), 1, TypeDescriptor::String, "required", false, false, &[]),
FieldDescriptor::new("version", Some("version"), 2, TypeDescriptor::Int, "required", false, false, &[]),
FieldDescriptor::new("state", Some("state"), 3, TypeDescriptor::Enum(ResultState::descriptor), "required", false, false, &[]),
FieldDescriptor::new("sources", Some("sources"), 4, TypeDescriptor::List(&TypeDescriptor::Message(SourceRecord::descriptor)), "required", false, false, &[]),
FieldDescriptor::new("roots", Some("roots"), 5, TypeDescriptor::List(&TypeDescriptor::Message(RootOutcome::descriptor)), "required", false, false, &[]),
FieldDescriptor::new("nodes", Some("nodes"), 6, TypeDescriptor::Map(&TypeDescriptor::String, &TypeDescriptor::Message(NodeRecord::descriptor)), "required", false, false, &[]),
FieldDescriptor::new("diagnostics", Some("diagnostics"), 7, TypeDescriptor::List(&TypeDescriptor::Message(DiagnosticRecord::descriptor)), "required", false, false, &[]),
FieldDescriptor::new("generic_dependencies", Some("generic_dependencies"), 8, TypeDescriptor::List(&TypeDescriptor::Message(NodeRef::descriptor)), "required", false, false, &[]),
], &[
], &[], &[], &[], Some(9), &[], &[("max_depth", OptionValue::Int(32)), ("max_encoded_len", OptionValue::Null)]), check_external, |value, index| {
match index {
0 => FieldState::from_primitive(PrimitiveValue::String(&value.format)),
1 => FieldState::from_primitive(PrimitiveValue::Int(value.version)),
2 => FieldState::new(true, Some(value.state.wire())),
3 => FieldState::new(true, None),
4 => FieldState::new(true, None),
5 => FieldState::new(true, None),
6 => FieldState::new(true, None),
7 => FieldState::new(true, None),
_ => panic!("Taut typed binding field mismatch: regenerate artifact"),
}
}, |value, index, visitor| {
if index == 3 {
for (index0, item0) in value.sources.iter().enumerate() {
visitor.push_index(index0);
if !visitor.record(&SourceRecord::taut_binding().bind(item0)) { return false; }
visitor.pop();
}
}
if index == 4 {
for (index0, item0) in value.roots.iter().enumerate() {
visitor.push_index(index0);
if !visitor.record(&RootOutcome::taut_binding().bind(item0)) { return false; }
visitor.pop();
}
}
if index == 5 {
let mut entries0: Vec<_> = value.nodes.iter().map(|(key0, item0)| (KeyRef::String(key0).canonical_bytes(), key0, item0)).collect();
entries0.sort_by(|a, b| a.0.cmp(&b.0));
for (_, key0, item0) in entries0 {
visitor.push_key(KeyRef::String(key0));
if !visitor.record(&NodeRecord::taut_binding().bind(item0)) { return false; }
visitor.pop();
}
}
if index == 6 {
for (index0, item0) in value.diagnostics.iter().enumerate() {
visitor.push_index(index0);
if !visitor.record(&DiagnosticRecord::taut_binding().bind(item0)) { return false; }
visitor.pop();
}
}
if index == 7 {
for (index0, item0) in value.generic_dependencies.iter().enumerate() {
visitor.push_index(index0);
if !visitor.record(&NodeRef::taut_binding().bind(item0)) { return false; }
visitor.pop();
}
}
true });
}
