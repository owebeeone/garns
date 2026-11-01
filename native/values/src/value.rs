//! Immutable compile-time constants (reference: `garns/values/__init__.py`).
//!
//! Equality, ordering and hashing are structural and total, so equal constants are one
//! identity (a list's element type is part of it: `[]` of Integer is not `[]` of Text).
//! Payloads are shared (`Arc`), so cloning a looked-up constant is O(1) for text and
//! lists.

use std::fmt;
use std::sync::Arc;

use num_bigint::BigInt;

use crate::error::{ErrorCode, EvalError};
use crate::nfc::nfc;

/// The scalar constant kinds (the reference's `ValueKind` without `LIST`).
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub enum Scalar {
    Text,
    Integer,
    Boolean,
}

/// A constant type identity: a scalar inside `lists` levels of `list`. The reference
/// spells these `ValueKind.X` and nested `('list', element)` tuples. The flat form makes
/// comparison O(1) however deeply lists nest.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct ConstantType {
    pub lists: u32,
    pub scalar: Scalar,
}

impl ConstantType {
    pub const TEXT: Self = Self::of(Scalar::Text);
    pub const INTEGER: Self = Self::of(Scalar::Integer);
    pub const BOOLEAN: Self = Self::of(Scalar::Boolean);

    pub const fn of(scalar: Scalar) -> Self {
        Self { lists: 0, scalar }
    }

    /// `list[self]`.
    pub fn list(self) -> Self {
        Self { lists: self.lists + 1, scalar: self.scalar }
    }

    /// The element type, when this is a list type.
    pub fn element(self) -> Option<Self> {
        (self.lists > 0).then(|| Self { lists: self.lists - 1, scalar: self.scalar })
    }
}

impl fmt::Display for ConstantType {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let name = match self.scalar {
            Scalar::Text => "Text",
            Scalar::Integer => "Integer",
            Scalar::Boolean => "Boolean",
        };
        for _ in 0..self.lists {
            f.write_str("list[")?;
        }
        f.write_str(name)?;
        for _ in 0..self.lists {
            f.write_str("]")?;
        }
        Ok(())
    }
}

/// NFC-normalized text without the prohibited code points.
#[derive(Clone, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct Text(Arc<str>);

impl Text {
    /// Admit a string: U+FEFF and U+FFFE are rejected, then the text is normalized.
    /// (Rust strings cannot hold the surrogates the reference also rejects; string
    /// literals with unpaired surrogate escapes are rejected when decoded.)
    pub fn new(text: &str) -> Result<Self, EvalError> {
        if text.chars().any(|c| c == '\u{feff}' || c == '\u{fffe}') {
            return Err(EvalError::new(ErrorCode::InvalidValue, "prohibited Unicode character"));
        }
        Ok(Self::normalized(text))
    }

    /// Text already free of prohibited code points (for example a concatenation of
    /// admitted texts), normalized once.
    pub(crate) fn normalized(text: &str) -> Self {
        Self(Arc::from(nfc(text).as_ref()))
    }

    pub fn as_str(&self) -> &str {
        &self.0
    }
}

/// A constant list: its element type and its items, each of that type.
#[derive(Clone, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct List {
    element: ConstantType,
    items: Arc<[Constant]>,
}

impl List {
    pub fn element(&self) -> ConstantType {
        self.element
    }

    pub fn items(&self) -> &[Constant] {
        &self.items
    }
}

/// A compile-time constant value.
#[derive(Clone, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub enum Constant {
    Text(Text),
    Integer(BigInt),
    Boolean(bool),
    List(List),
}

impl Constant {
    /// A text constant (see [`Text::new`]).
    pub fn text(text: &str) -> Result<Self, EvalError> {
        Text::new(text).map(Self::Text)
    }

    pub fn integer(value: impl Into<BigInt>) -> Self {
        Self::Integer(value.into())
    }

    /// A list constant; every item must have type `element`.
    pub fn list(element: ConstantType, items: Vec<Constant>) -> Result<Self, EvalError> {
        if items.iter().any(|item| item.type_identity() != element) {
            return Err(EvalError::new(ErrorCode::OperandType, "list element has wrong type"));
        }
        Ok(Self::List(List { element, items: items.into() }))
    }

    /// The reference's `element_identity`: a list's own type, or a scalar kind.
    pub fn type_identity(&self) -> ConstantType {
        match self {
            Self::Text(_) => ConstantType::TEXT,
            Self::Integer(_) => ConstantType::INTEGER,
            Self::Boolean(_) => ConstantType::BOOLEAN,
            Self::List(list) => list.element.list(),
        }
    }

    /// The reference class name, used in its operand messages (`expected StringValue`).
    pub(crate) fn class_name(&self) -> &'static str {
        match self {
            Self::Text(_) => "StringValue",
            Self::Integer(_) => "IntegerValue",
            Self::Boolean(_) => "BooleanValue",
            Self::List(_) => "ListValue",
        }
    }
}
