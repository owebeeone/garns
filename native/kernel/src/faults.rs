//! Kernel errors and the fault policy shared by matching, binding and classification.
//! See causal contract §4 and the D-14 and D-21 admission amendments.
use crate::dependence::{Facet, Fault};

/// Limit is shared. The requested application determines its rendered diagnostic.
#[derive(Clone, Copy, Debug, Eq, Hash, PartialEq)]
pub enum FaultKind {
    AliasCycle,
    ArgumentKind,
    Arity,
    ConceptCycle,
    ConfigurationKind,
    ConstantInvalidValue,
    ConstantOperandType,
    ConstantRuntime,
    ConstantUnsupported,
    Constraint,
    ConsumerCreation,
    CreateDefinition,
    Duplicate,
    DuplicateSpecialization,
    ExpansionNotPack,
    FamilyArgumentKind,
    FamilyResultSurface,
    FamilySignature,
    FamilySurface,
    IndexEmpty,
    IndexType,
    InstanceCycle,
    Internal,
    Limit,
    Member,
    Name,
    NoSpecialization,
    PackElementRuntime,
    PackElementUntyped,
    PackExpansionContext,
    PackIndex,
    PackLengthMismatch,
    PackMultiple,
    PackPattern,
    PackPosition,
    PackUnexpanded,
    SchedulerUnsupported,
    SpecializationAmbiguous,
    SpecializationArity,
    SpecializationFamily,
    SpecializationKind,
    SpecializationOwner,
    SpecializationPattern,
    TemplateRequirement,
    UnboundSpecializationParameter,
    Usage,
    Visibility,
    WorldDependency,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum AdmissionContext {
    General,
    Structural,
    Value,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum IndexOperand {
    Receiver,
    Index,
}

/// Set at formation, before any diagnostic wording is chosen.
#[derive(Clone, Copy, Debug, Eq, Hash, PartialEq)]
pub enum Detail {
    Ordinary,
    UntypedEmptyList,
}

use FaultKind::*;

impl FaultKind {
    pub fn permits_rejection(self) -> bool {
        matches!(self, Name | Member | Visibility | Arity | Constraint)
            || matches!(self, ArgumentKind | FamilyArgumentKind | FamilySignature)
            || matches!(self, NoSpecialization | TemplateRequirement)
            || matches!(
                self,
                ConstantInvalidValue | ConstantOperandType | ConstantRuntime
            )
            || matches!(self, IndexType | IndexEmpty)
            || matches!(self, PackLengthMismatch | PackIndex)
    }

    pub fn captured_admission_rejects(self) -> bool {
        matches!(
            self,
            ArgumentKind | FamilyArgumentKind | FamilySignature | ConstantOperandType | Constraint
        )
    }

    /// The subset that closes evidence during member dispatch. Other failures
    /// such as cycles can also forbid rejection at a classifying boundary.
    pub fn always_hard(self) -> bool {
        matches!(
            self,
            Internal | Limit | ConstantUnsupported | SpecializationAmbiguous
        )
    }

    pub fn admission_failure_facet(self, context: AdmissionContext) -> Facet {
        use AdmissionContext::{Structural, Value};
        match (self, context) {
            (Constraint | FamilySignature, Structural) => Facet::Member,
            (ArgumentKind | FamilyArgumentKind, _) => Facet::Kind,
            (Constraint, Value) | (FamilySignature | ConstantOperandType, _) => Facet::Type,
            _ => Facet::Value,
        }
    }

    pub fn reads_shape(self) -> bool {
        self == Arity
    }

    /// Only a range failure needs the sign. A negative index fails for any length.
    pub fn index_failure_facets(
        self,
        negative_index: impl FnOnce() -> bool,
    ) -> &'static [(IndexOperand, Facet)] {
        use IndexOperand::{Index, Receiver};
        match self {
            IndexType => &[(Index, Facet::Type)],
            ConstantOperandType => &[(Receiver, Facet::Type)],
            ConstantInvalidValue if negative_index() => &[(Index, Facet::Value)],
            ConstantInvalidValue => &[(Receiver, Facet::Shape), (Index, Facet::Value)],
            _ => &[],
        }
    }

    pub fn untyped_empty_list(self, detail: Detail) -> bool {
        self == ConstantInvalidValue && detail == Detail::UntypedEmptyList
    }

    pub fn pack_element_error_kind(self, detail: Detail) -> Self {
        if self.untyped_empty_list(detail) {
            PackElementUntyped
        } else {
            self
        }
    }

    pub fn primary_requirement_failure(self) -> bool {
        self == TemplateRequirement
    }

    pub fn family_signature_non_match(self) -> bool {
        self == FamilySignature
    }

    pub fn structural_member_non_match(self) -> bool {
        self == Member
    }

    pub fn structural_constraint_non_match(self) -> bool {
        matches!(
            self,
            Constraint | ArgumentKind | FamilyArgumentKind | ConstantOperandType
        )
    }
}

impl Fault for FaultKind {
    fn permits_rejection(&self) -> bool {
        Self::permits_rejection(*self)
    }

    fn is_limit(&self) -> bool {
        *self == Limit
    }
}

/// A local kernel error. The caller attaches source positions and dependence.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct Failure {
    pub kind: FaultKind,
    pub message: String,
}

impl Failure {
    pub fn new(kind: FaultKind, message: impl Into<String>) -> Self {
        Self {
            kind,
            message: message.into(),
        }
    }

    pub fn specialization_pattern_failure(self) -> Self {
        if self.kind == ArgumentKind {
            Self::new(
                SpecializationKind,
                "pattern changes the kind of a family parameter",
            )
        } else {
            self
        }
    }
}

pub type Result<T> = std::result::Result<T, Failure>;
