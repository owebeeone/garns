//! Interned semantic identities. Child terms and pack slices are IDs, so neither
//! equality nor hashing recursively walks an instance's arguments (R1).

use crate::declarations::model::SymbolId;

macro_rules! ids {
    ($($name:ident;)*) => {$(
        #[derive(Clone, Copy, PartialEq, Eq, Hash, PartialOrd, Ord, Debug)]
        pub struct $name(pub(crate) u32);
    )*};
}

ids! { TermId; PackId; EnvironmentId; InstanceId; CreationId; SignatureId; ConstraintId; NameId; }

/// The category of an already-formed argument. A family and an applied module have
/// different categories even when an empty application can complete its defaults.
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub enum Category {
    Type,
    Intent,
    Target,
    Policy,
    Component,
    Value,
    Record,
    Role,
    Projection,
    Order,
    Fields,
    Assignments,
    Module,
    Family,
    Concept,
}

/// A scalar formal's admission domain. Constraints and nested family signatures
/// are checked by the same admission service for explicit and captured elements.
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct Domain(u32);

impl Domain {
    pub const ANY: Self = Self((1 << 15) - 1);

    pub const fn only(category: Category) -> Self {
        Self(1 << category as u32)
    }

    pub const fn union(self, other: Self) -> Self {
        Self(self.0 | other.0)
    }

    pub fn accepts(self, category: Category) -> bool {
        self.0 & (1 << category as u32) != 0
    }

    pub fn includes(self, other: Self) -> bool {
        self.0 & other.0 == other.0
    }
}

/// Constants are supplied by the constant evaluator as interned value IDs. No
/// machine-sized integer or source spelling is used as their semantic identity.
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct ConstantId(pub u32);

#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub enum PackBuiltin {
    Length,
    Element,
}

#[derive(Clone, PartialEq, Eq, Hash, Debug)]
pub enum Term {
    /// A selected component has its own identity; its applied definition is not
    /// interchangeable with that component or another creation of it.
    Component {
        instance: InstanceId,
        definition: TermId,
    },
    Alias {
        reference: TermId,
        target: TermId,
    },
    Declared {
        reference: TermId,
        target: TermId,
        transparent: bool,
    },
    Surface(TermId),
    PackBuiltin(PackBuiltin),
    Nominal {
        symbol: SymbolId,
        category: Category,
    },
    Bound {
        symbol: SymbolId,
        environment: EnvironmentId,
        category: Category,
    },
    Constant {
        value: ConstantId,
        ty: TermId,
    },
    Variable {
        symbol: SymbolId,
        domain: Domain,
    },
    FamilyVariable {
        symbol: SymbolId,
        signature: SignatureId,
    },
    Family {
        symbol: SymbolId,
        environment: EnvironmentId,
        signature: SignatureId,
    },
    FamilyView {
        family: TermId,
        formal: SymbolId,
        signature: SignatureId,
        environment: EnvironmentId,
    },
    Application {
        family: TermId,
        arguments: PackId,
        category: Category,
    },
    Member {
        receiver: TermId,
        name: NameId,
    },
    Pack(PackId),
    /// Pattern sequence: fixed elements and at most one trailing pack variable.
    Sequence {
        fixed: PackId,
        tail: Option<TermId>,
    },
    /// An unapplied pack formal. It has unknown length, never length zero.
    DependentPack(SymbolId),
    PendingApplication {
        family: TermId,
        segments: Vec<super::Segment>,
    },
    PendingReference {
        syntax: u32,
        steps: u32,
        template: TermId,
    },
    PendingExpansion {
        syntax: u32,
        environment: EnvironmentId,
    },
    PendingValue {
        syntax: u32,
        environment: EnvironmentId,
    },
    PendingIndex {
        receiver: TermId,
        index: TermId,
    },
    PendingPackIndex {
        syntax: u32,
        environment: EnvironmentId,
    },
}

#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct InstanceKey {
    pub declaration: SymbolId,
    pub environment: EnvironmentId,
    pub creation: CreationId,
    pub surface: bool,
    pub role_owner: Option<InstanceId>,
}
