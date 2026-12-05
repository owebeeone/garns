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
#[derive(Clone, Copy, Debug, PartialEq, Default)]
pub enum Choice {
    #[default] Empty,
    Text,
    Count,
}
impl Choice {
    pub fn wire(self) -> i64 { match self {
        Self::Empty => 0,
        Self::Text => 1,
        Self::Count => 2,
    } }
    pub fn from_wire(v: i64) -> Result<Self, DecodeError> { Ok(match v {
        0 => Self::Empty,
        1 => Self::Text,
        2 => Self::Count,
        _ => return Err(DecodeError::UnknownEnum { enum_name: "Choice", value: v }),
    }) }
}
#[derive(Clone, Debug, PartialEq, Default)]
pub struct Child {
    pub label: String,
}
impl Child {
    pub const MAX_DEPTH: usize = 32;
    pub const MAX_ENCODED_LEN: Option<usize> = None;
    pub fn to_cbor(&self) -> Cbor {
        Cbor::Map(vec![
            (1, Cbor::Text(self.label.clone())),
        ])
    }
    pub fn from_cbor(c: &Cbor) -> Result<Self, DecodeError> {
        Ok(Self {
            label: c.try_get(1)?.try_text()?,
        })
    }
    pub fn decode(bytes: &[u8]) -> Result<Self, DecodeError> {
        Self::from_cbor(&crate::cbor::try_decode_with(bytes, Self::MAX_DEPTH, Self::MAX_ENCODED_LEN)?)
    }
}
#[derive(Clone, Debug, PartialEq, Default)]
pub struct Packet {
    pub child: Child,
    pub maybe: Option<String>,
    pub values: Vec<i64>,
    pub labels: alloc::collections::BTreeMap<String, i64>,
    pub choice: Choice,
    pub text: Option<String>,
    pub count: Option<i64>,
    pub boolean: bool,
}
impl Packet {
    pub const MAX_DEPTH: usize = 32;
    pub const MAX_ENCODED_LEN: Option<usize> = None;
    pub fn to_cbor(&self) -> Cbor {
        Cbor::Map(vec![
            (1, self.child.to_cbor()),
            (2, match &self.maybe { Some(v) => Cbor::Text(v.clone()), None => Cbor::Null }),
            (3, Cbor::Array(self.values.iter().map(|x| Cbor::Int(*x)).collect())),
            (4, Cbor::Array(self.labels.iter().map(|(k, v)| Cbor::Map(vec![(1, Cbor::Text(k.clone())), (2, Cbor::Int(*v))])).collect())),
            (5, Cbor::Int(self.choice.wire())),
            (6, match &self.text { Some(v) => Cbor::Text(v.clone()), None => Cbor::Null }),
            (7, match &self.count { Some(v) => Cbor::Int(*v), None => Cbor::Null }),
            (8, Cbor::Bool(self.boolean)),
        ])
    }
    pub fn from_cbor(c: &Cbor) -> Result<Self, DecodeError> {
        Ok(Self {
            child: Child::from_cbor(c.try_get(1)?)?,
            maybe: { let v = c.try_get(2)?; if v.is_null() { None } else { Some(v.try_text()?) } },
            values: c.try_get(3)?.try_array()?.iter().map(|x| Ok(x.try_int()?)).collect::<Result<Vec<_>, DecodeError>>()?,
            labels: { let mut m = alloc::collections::BTreeMap::new(); for e in c.try_get(4)?.try_array()? { let ek = e.try_get(1)?; let ev = e.try_get(2)?; let k = ek.try_text()?; if m.contains_key(&k) { return Err(DecodeError::DuplicateMapKey(k.into())); } m.insert(k, ev.try_int()?); } m },
            choice: Choice::from_wire(c.try_get(5)?.try_int()?)?,
            text: { let v = c.try_get(6)?; if v.is_null() { None } else { Some(v.try_text()?) } },
            count: { let v = c.try_get(7)?; if v.is_null() { None } else { Some(v.try_int()?) } },
            boolean: c.try_get(8)?.try_bool()?,
        })
    }
    pub fn decode(bytes: &[u8]) -> Result<Self, DecodeError> {
        Self::from_cbor(&crate::cbor::try_decode_with(bytes, Self::MAX_DEPTH, Self::MAX_ENCODED_LEN)?)
    }
}
// Generator build rust-oneof-reference.1; descriptor=1; codec=1; owner=taut.rust.foundation
const _: () = assert!(crate::cbor::descriptors::DESCRIPTOR_CONTRACT == 1, "Taut descriptor contract mismatch: rebind runtime");
const _: () = assert!(crate::cbor::descriptors::CODEC_CONTRACT == 1, "Taut codec contract mismatch: rebind runtime");
impl Choice {
pub const TAUT_DESCRIPTOR_CONTRACT: u32 = 1;
pub const TAUT_CODEC_CONTRACT: u32 = 1;
pub const TAUT_FACTS_FINGERPRINT: &'static str = "aaf5851dcd6873e98c961f72bef69bb988fa449253f5b825907e04e7a61afaea";
pub fn descriptor() -> &'static crate::cbor::descriptors::EnumDescriptor { let descriptor = _taut_metadata::ENUM_Choice; descriptor.check(); descriptor }
}
impl Child {
pub const TAUT_DESCRIPTOR_CONTRACT: u32 = 1;
pub const TAUT_CODEC_CONTRACT: u32 = 1;
pub const TAUT_FACTS_FINGERPRINT: &'static str = "475fa72303b15b5423710e2791c68615cbefa93a749956dc6701c1c7f43b27ec";
pub fn descriptor() -> &'static crate::cbor::descriptors::MessageDescriptor {
_taut_metadata::BINDING_Child.descriptor()
}
pub fn taut_binding() -> &'static crate::cbor::descriptors::SchemaBinding<Self> { _taut_metadata::BINDING_Child }
}
impl Packet {
pub const TAUT_DESCRIPTOR_CONTRACT: u32 = 1;
pub const TAUT_CODEC_CONTRACT: u32 = 1;
pub const TAUT_FACTS_FINGERPRINT: &'static str = "78ac0f5e4acbe211ff2b5bbfe0c70b3917d83f13ccf819ab73d559dae39256aa";
pub fn descriptor() -> &'static crate::cbor::descriptors::MessageDescriptor {
_taut_metadata::BINDING_Packet.descriptor()
}
pub fn taut_binding() -> &'static crate::cbor::descriptors::SchemaBinding<Self> { _taut_metadata::BINDING_Packet }
}
pub static SCHEMA_DESCRIPTOR: &crate::cbor::descriptors::SchemaDescriptor = &crate::cbor::descriptors::SchemaDescriptor::new(1, 3, "schema_64338bc57de5876d",
&[Child::descriptor, Packet::descriptor],
&[Choice::descriptor],
_taut_metadata::FILE_OPTIONS, _taut_metadata::FILE_EFFECTIVE);
#[allow(non_upper_case_globals, unused_variables, unused_imports)]
mod _taut_metadata {
use super::*;
use crate::cbor::descriptors::*;
pub const FILE_OPTIONS: Options = &[];
pub const FILE_EFFECTIVE: Options = &[("max_depth", OptionValue::Int(32)), ("max_encoded_len", OptionValue::Null)];
pub fn check_external() {
require_contract("schema_64338bc57de5876d", "taut.rust.foundation", 1, 1, &["descriptors.v1", "codec.v1", "oneof.v1"]);
}
pub static ENUM_Choice: &EnumDescriptor = &EnumDescriptor::new("Choice", "schema_64338bc57de5876d.Choice", &[EnumMemberDescriptor::new("empty", 0, &[]), EnumMemberDescriptor::new("text", 1, &[]), EnumMemberDescriptor::new("count", 2, &[])], &[]);
pub static BINDING_Child: &SchemaBinding<Child> = &SchemaBinding::new(MessageDescriptor::new("Child", "schema_64338bc57de5876d.Child", 1, &[
FieldDescriptor::new("label", Some("label"), 1, TypeDescriptor::String, "required", false, false, &[]),
], &[
], &[], &[], &[], Some(2), &[], &[("max_depth", OptionValue::Int(32)), ("max_encoded_len", OptionValue::Null)]), check_external, |value, index| {
match index {
0 => FieldState::from_primitive(PrimitiveValue::String(&value.label)),
_ => panic!("Taut typed binding field mismatch: regenerate artifact"),
}
}, |value, index, visitor| {
true });
pub static BINDING_Packet: &SchemaBinding<Packet> = &SchemaBinding::new(MessageDescriptor::new("Packet", "schema_64338bc57de5876d.Packet", 1, &[
FieldDescriptor::new("child", Some("child"), 1, TypeDescriptor::Message(Child::descriptor), "required", false, false, &[]),
FieldDescriptor::new("maybe", Some("maybe"), 2, TypeDescriptor::String, "nullable", false, false, &[]),
FieldDescriptor::new("values", Some("values"), 3, TypeDescriptor::List(&TypeDescriptor::Int), "required", false, false, &[]),
FieldDescriptor::new("labels", Some("labels"), 4, TypeDescriptor::Map(&TypeDescriptor::String, &TypeDescriptor::Int), "required", false, false, &[]),
FieldDescriptor::new("choice", Some("choice"), 5, TypeDescriptor::Enum(Choice::descriptor), "required", false, false, &[]),
FieldDescriptor::new("text", Some("text"), 6, TypeDescriptor::String, "nullable", false, false, &[]),
FieldDescriptor::new("count", Some("count"), 7, TypeDescriptor::Int, "nullable", false, false, &[]),
FieldDescriptor::new("boolean", Some("boolean"), 8, TypeDescriptor::Bool, "required", false, false, &[]),
], &[
OneOfDescriptor::new("choice", Choice::descriptor, false, false, &[OneOfMemberDescriptor::new("empty", 0, None), OneOfMemberDescriptor::new("text", 1, Some("text")), OneOfMemberDescriptor::new("count", 2, Some("count"))]),
], &[ConstraintDescriptor::new(ONEOF_RULE, &[("controlling_field", OptionValue::String("choice"))])], &[], &[], Some(9), &[], &[("max_depth", OptionValue::Int(32)), ("max_encoded_len", OptionValue::Null)]), check_external, |value, index| {
match index {
0 => FieldState::new(true, None),
1 => match &value.maybe { Some(v) => FieldState::from_primitive(PrimitiveValue::String(v)), None => FieldState::new(false, None) },
2 => FieldState::new(true, None),
3 => FieldState::new(true, None),
4 => FieldState::new(true, Some(value.choice.wire())),
5 => match &value.text { Some(v) => FieldState::from_primitive(PrimitiveValue::String(v)), None => FieldState::new(false, None) },
6 => match &value.count { Some(v) => FieldState::from_primitive(PrimitiveValue::Int(*v)), None => FieldState::new(false, None) },
7 => FieldState::from_primitive(PrimitiveValue::Bool(value.boolean)),
_ => panic!("Taut typed binding field mismatch: regenerate artifact"),
}
}, |value, index, visitor| {
if index == 0 {
if !visitor.record(&Child::taut_binding().bind(&value.child)) { return false; }
}
true });
}
