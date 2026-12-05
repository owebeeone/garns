// GENERATED native Rust types + codec — do not edit.
#![allow(dead_code, clippy::redundant_closure, clippy::needless_question_mark, clippy::collapsible_if)]
extern crate alloc;
#[allow(unused_imports)]
use alloc::{string::String, vec, vec::Vec};
use crate::cbor::{Cbor, DecodeError};
// The file's bounds, for a decode rooted at a type that is not a message:
// `cbor::try_decode_with(bytes, MAX_DEPTH, MAX_ENCODED_LEN)`.
pub const MAX_DEPTH: usize = 32;
pub const MAX_ENCODED_LEN: Option<usize> = None;
#[derive(Clone, Debug, PartialEq, Default)]
pub struct Node {
    pub id: String,
    pub kind: String,
    pub name: String,
    pub target: Option<String>,
    pub boolean: Option<bool>,
    pub integer: Option<String>,
    pub children: Vec<String>,
}
impl Node {
    pub const MAX_DEPTH: usize = 32;
    pub const MAX_ENCODED_LEN: Option<usize> = None;
    pub fn to_cbor(&self) -> Cbor {
        Cbor::Map(vec![
            (1, Cbor::Text(self.id.clone())),
            (2, Cbor::Text(self.kind.clone())),
            (3, Cbor::Text(self.name.clone())),
            (4, match &self.target { Some(v) => Cbor::Text(v.clone()), None => Cbor::Null }),
            (5, match &self.boolean { Some(v) => Cbor::Bool(*v), None => Cbor::Null }),
            (6, match &self.integer { Some(v) => Cbor::Text(v.clone()), None => Cbor::Null }),
            (7, Cbor::Array(self.children.iter().map(|x| Cbor::Text(x.clone())).collect())),
        ])
    }
    pub fn from_cbor(c: &Cbor) -> Result<Self, DecodeError> {
        Ok(Self {
            id: c.try_get(1)?.try_text()?,
            kind: c.try_get(2)?.try_text()?,
            name: c.try_get(3)?.try_text()?,
            target: { let v = c.try_get(4)?; if v.is_null() { None } else { Some(v.try_text()?) } },
            boolean: { let v = c.try_get(5)?; if v.is_null() { None } else { Some(v.try_bool()?) } },
            integer: { let v = c.try_get(6)?; if v.is_null() { None } else { Some(v.try_text()?) } },
            children: c.try_get(7)?.try_array()?.iter().map(|x| Ok(x.try_text()?)).collect::<Result<Vec<_>, DecodeError>>()?,
        })
    }
    pub fn decode(bytes: &[u8]) -> Result<Self, DecodeError> {
        Self::from_cbor(&crate::cbor::try_decode_with(bytes, Self::MAX_DEPTH, Self::MAX_ENCODED_LEN)?)
    }
}
#[derive(Clone, Debug, PartialEq, Default)]
pub struct Graph {
    pub version: i64,
    pub roots: Vec<String>,
    pub nodes: Vec<Node>,
}
impl Graph {
    pub const MAX_DEPTH: usize = 32;
    pub const MAX_ENCODED_LEN: Option<usize> = None;
    pub fn to_cbor(&self) -> Cbor {
        Cbor::Map(vec![
            (1, Cbor::Int(self.version)),
            (2, Cbor::Array(self.roots.iter().map(|x| Cbor::Text(x.clone())).collect())),
            (3, Cbor::Array(self.nodes.iter().map(|x| x.to_cbor()).collect())),
        ])
    }
    pub fn from_cbor(c: &Cbor) -> Result<Self, DecodeError> {
        Ok(Self {
            version: c.try_get(1)?.try_int()?,
            roots: c.try_get(2)?.try_array()?.iter().map(|x| Ok(x.try_text()?)).collect::<Result<Vec<_>, DecodeError>>()?,
            nodes: c.try_get(3)?.try_array()?.iter().map(|x| Node::from_cbor(x)).collect::<Result<Vec<_>, DecodeError>>()?,
        })
    }
    pub fn decode(bytes: &[u8]) -> Result<Self, DecodeError> {
        Self::from_cbor(&crate::cbor::try_decode_with(bytes, Self::MAX_DEPTH, Self::MAX_ENCODED_LEN)?)
    }
}
// Generator build rust-oneof-reference.1; descriptor=1; codec=1; owner=taut.rust.foundation
const _: () = assert!(crate::cbor::descriptors::DESCRIPTOR_CONTRACT == 1, "Taut descriptor contract mismatch: rebind runtime");
const _: () = assert!(crate::cbor::descriptors::CODEC_CONTRACT == 1, "Taut codec contract mismatch: rebind runtime");
impl Node {
pub const TAUT_DESCRIPTOR_CONTRACT: u32 = 1;
pub const TAUT_CODEC_CONTRACT: u32 = 1;
pub const TAUT_FACTS_FINGERPRINT: &'static str = "90df54a53e454074b03d9c541726c94d0cd634a0b49ba0d4f180a5a509cee3a0";
pub fn descriptor() -> &'static crate::cbor::descriptors::MessageDescriptor {
_taut_metadata::BINDING_Node.descriptor()
}
pub fn taut_binding() -> &'static crate::cbor::descriptors::SchemaBinding<Self> { _taut_metadata::BINDING_Node }
}
impl Graph {
pub const TAUT_DESCRIPTOR_CONTRACT: u32 = 1;
pub const TAUT_CODEC_CONTRACT: u32 = 1;
pub const TAUT_FACTS_FINGERPRINT: &'static str = "db68584a819552cc4892976d00798dab38054ec48c166094ab8ead4a529d055d";
pub fn descriptor() -> &'static crate::cbor::descriptors::MessageDescriptor {
_taut_metadata::BINDING_Graph.descriptor()
}
pub fn taut_binding() -> &'static crate::cbor::descriptors::SchemaBinding<Self> { _taut_metadata::BINDING_Graph }
}
pub static SCHEMA_DESCRIPTOR: &crate::cbor::descriptors::SchemaDescriptor = &crate::cbor::descriptors::SchemaDescriptor::new(1, 2, "schema_d84a4169f2e2b3f0",
&[Node::descriptor, Graph::descriptor],
&[],
_taut_metadata::FILE_OPTIONS, _taut_metadata::FILE_EFFECTIVE);
#[allow(non_upper_case_globals, unused_variables, unused_imports)]
mod _taut_metadata {
use super::*;
use crate::cbor::descriptors::*;
pub const FILE_OPTIONS: Options = &[];
pub const FILE_EFFECTIVE: Options = &[("max_depth", OptionValue::Int(32)), ("max_encoded_len", OptionValue::Null)];
pub fn check_external() {
require_contract("schema_d84a4169f2e2b3f0", "taut.rust.foundation", 1, 1, &["descriptors.v1", "codec.v1"]);
}
pub static BINDING_Node: &SchemaBinding<Node> = &SchemaBinding::new(MessageDescriptor::new("Node", "schema_d84a4169f2e2b3f0.Node", 1, &[
FieldDescriptor::new("id", Some("id"), 1, TypeDescriptor::String, "required", false, false, &[]),
FieldDescriptor::new("kind", Some("kind"), 2, TypeDescriptor::String, "required", false, false, &[]),
FieldDescriptor::new("name", Some("name"), 3, TypeDescriptor::String, "required", false, false, &[]),
FieldDescriptor::new("target", Some("target"), 4, TypeDescriptor::String, "nullable", false, false, &[]),
FieldDescriptor::new("boolean", Some("boolean"), 5, TypeDescriptor::Bool, "nullable", false, false, &[]),
FieldDescriptor::new("integer", Some("integer"), 6, TypeDescriptor::String, "nullable", false, false, &[]),
FieldDescriptor::new("children", Some("children"), 7, TypeDescriptor::List(&TypeDescriptor::String), "required", false, false, &[]),
], &[
], &[], &[], &[], Some(8), &[], &[("max_depth", OptionValue::Int(32)), ("max_encoded_len", OptionValue::Null)]), check_external, |value, index| {
match index {
0 => FieldState::from_primitive(PrimitiveValue::String(&value.id)),
1 => FieldState::from_primitive(PrimitiveValue::String(&value.kind)),
2 => FieldState::from_primitive(PrimitiveValue::String(&value.name)),
3 => match &value.target { Some(v) => FieldState::from_primitive(PrimitiveValue::String(v)), None => FieldState::new(false, None) },
4 => match &value.boolean { Some(v) => FieldState::from_primitive(PrimitiveValue::Bool(*v)), None => FieldState::new(false, None) },
5 => match &value.integer { Some(v) => FieldState::from_primitive(PrimitiveValue::String(v)), None => FieldState::new(false, None) },
6 => FieldState::new(true, None),
_ => panic!("Taut typed binding field mismatch: regenerate artifact"),
}
}, |value, index, visitor| {
true });
pub static BINDING_Graph: &SchemaBinding<Graph> = &SchemaBinding::new(MessageDescriptor::new("Graph", "schema_d84a4169f2e2b3f0.Graph", 1, &[
FieldDescriptor::new("version", Some("version"), 1, TypeDescriptor::Int, "required", false, false, &[]),
FieldDescriptor::new("roots", Some("roots"), 2, TypeDescriptor::List(&TypeDescriptor::String), "required", false, false, &[]),
FieldDescriptor::new("nodes", Some("nodes"), 3, TypeDescriptor::List(&TypeDescriptor::Message(Node::descriptor)), "required", false, false, &[]),
], &[
], &[], &[], &[], Some(4), &[], &[("max_depth", OptionValue::Int(32)), ("max_encoded_len", OptionValue::Null)]), check_external, |value, index| {
match index {
0 => FieldState::from_primitive(PrimitiveValue::Int(value.version)),
1 => FieldState::new(true, None),
2 => FieldState::new(true, None),
_ => panic!("Taut typed binding field mismatch: regenerate artifact"),
}
}, |value, index, visitor| {
if index == 2 {
for (index0, item0) in value.nodes.iter().enumerate() {
visitor.push_index(index0);
if !visitor.record(&Node::taut_binding().bind(item0)) { return false; }
visitor.pop();
}
}
true });
}
