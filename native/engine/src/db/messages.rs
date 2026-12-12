//! Shared explanations for the engine's structured diagnostics.
use garns_kernel::FaultKind;

pub fn explanation(kind: FaultKind) -> &'static str {
    match kind {
        FaultKind::AliasCycle => {
            "Resolving this alias or specialization depends on the same unresolved request."
        }
        FaultKind::ArgumentKind => "The argument kind does not match the receiving parameter.",
        FaultKind::Arity => "The number of arguments does not match the available parameters.",
        FaultKind::ConceptCycle => "This concept depends on its own unresolved result.",
        FaultKind::ConfigurationKind => "This declaration cannot be used as a configuration.",
        FaultKind::ConstantInvalidValue => "The expression does not form a valid constant here.",
        FaultKind::ConstantOperandType => "The operand type is incompatible with this operation.",
        FaultKind::ConstantRuntime => "Constant evaluation failed for these operands.",
        FaultKind::ConstantUnsupported => "The expression uses an unsupported constant operation.",
        FaultKind::Constraint => "The argument does not satisfy the parameter constraint.",
        FaultKind::ConsumerCreation => "This request cannot create an instance in a read-only context.",
        FaultKind::CreateDefinition => "The instance does not have a usable creation definition.",
        FaultKind::Duplicate => "Another declaration already uses this name.",
        FaultKind::DuplicateSpecialization => "A specialization with this pattern already exists.",
        FaultKind::ExpansionNotPack => "The expansion pattern needs a pack.",
        FaultKind::FamilyArgumentKind => "The argument has the wrong kind for this family.",
        FaultKind::FamilyResultSurface => "The family result does not expose the required members.",
        FaultKind::FamilySignature => "The supplied family's parameters do not match the required signature.",
        FaultKind::FamilySurface => "The family does not expose the required interface.",
        FaultKind::IndexEmpty => "An index expression is required inside the brackets.",
        FaultKind::IndexType => "The index must have integer type.",
        FaultKind::InstanceCycle => "Creating this instance requires the same unfinished instance.",
        FaultKind::Internal => {
            "The resolver could not complete a request because an internal invariant failed."
        }
        FaultKind::Limit => "The template depth limit was reached. Check recursion before raising the limit.",
        FaultKind::Member => "The receiver does not provide the requested member.",
        FaultKind::Name => "The identifier cannot be resolved in this scope.",
        FaultKind::NoSpecialization => "No applicable specialization or fallback was found.",
        FaultKind::PackElementRuntime => "The pack element could not be evaluated at compile time.",
        FaultKind::PackElementUntyped => "The pack element needs a concrete type.",
        FaultKind::PackExpansionContext => "A pack cannot expand at this position.",
        FaultKind::PackIndex => "The pack index must select an existing element.",
        FaultKind::PackLengthMismatch => "Packs expanded together must have the same length.",
        FaultKind::PackMultiple => "Only one pack is allowed here.",
        FaultKind::PackPattern => "This pattern cannot match the pack.",
        FaultKind::PackPosition => "The pack occurs in an invalid position.",
        FaultKind::PackUnexpanded => "This pack must be expanded or indexed.",
        FaultKind::SchedulerUnsupported => "The resolver does not support this request.",
        FaultKind::SpecializationAmbiguous => {
            "Multiple specializations match without a unique best candidate."
        }
        FaultKind::SpecializationArity => "The specialization has the wrong number of patterns.",
        FaultKind::SpecializationFamily => "The specialization needs a valid primary family.",
        FaultKind::SpecializationKind => "The specialization kind must match its primary.",
        FaultKind::SpecializationOwner => "The specialization is outside the owning scope.",
        FaultKind::SpecializationPattern => "The specialization pattern is invalid.",
        FaultKind::TemplateRequirement => "The template requirement is false for these arguments.",
        FaultKind::UnboundSpecializationParameter => {
            "The pattern does not bind this specialization parameter."
        }
        FaultKind::Usage => "The declaration cannot be used in this context.",
        FaultKind::Visibility => "This declaration is inaccessible from the requesting scope.",
        FaultKind::WorldDependency => "This dependency is unavailable in the current world.",
    }
}
