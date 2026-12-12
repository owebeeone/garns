use garns_kernel::dependence::{Db, Facet, Failure as Cause, Fault, InputPath};
use garns_kernel::faults::{
    AdmissionContext::*, Detail::*, Failure, FaultKind, FaultKind::*, IndexOperand::*,
};

#[test]
fn rejection_depends_on_the_operation() {
    let kinds = [ArgumentKind, FamilyArgumentKind];
    let captured = [FamilySignature, ConstantOperandType, Constraint];
    for k in kinds.into_iter().chain(captured) {
        assert!(Fault::permits_rejection(&k));
        assert!(k.captured_admission_rejects());
        assert_eq!(k.family_signature_non_match(), k == FamilySignature);
        assert_eq!(k.structural_constraint_non_match(), k != FamilySignature);
    }
    let lookup = [Name, Member, Visibility, Arity];
    let values = [ConstantInvalidValue, ConstantRuntime, IndexType, IndexEmpty];
    let other = [
        NoSpecialization,
        TemplateRequirement,
        PackLengthMismatch,
        PackIndex,
    ];
    for k in [lookup, values, other].into_iter().flatten() {
        assert!(k.permits_rejection());
        assert!(!k.captured_admission_rejects());
        assert_eq!(k.structural_member_non_match(), k == Member);
        assert_eq!(k.reads_shape(), k == Arity);
        assert_eq!(k.primary_requirement_failure(), k == TemplateRequirement);
    }
    let hard = [Internal, Limit, ConstantUnsupported];
    for k in hard.into_iter().chain([SpecializationAmbiguous]) {
        assert!(k.always_hard() && !k.permits_rejection());
    }
}

#[test]
fn ownership_cannot_soften_a_runtime_pack_element_or_hide_a_later_limit() {
    let mut db = Db::default();
    let path = db.path(InputPath::Root(1));
    let dep = db.atom(path, Facet::Value);
    let member = Cause::one(Member, dep);
    assert!(db.classify(&member, &[1]).soft);
    let limit = Cause::one(Limit, dep);
    let cycles = [AliasCycle, ConceptCycle, InstanceCycle];
    let packs = [PackElementRuntime, PackElementUntyped, SchedulerUnsupported];
    for kind in cycles.into_iter().chain(packs) {
        let hard = Cause::one(kind, dep);
        assert!(!hard.has_limit());
        let failure = db.and(&hard, &limit);
        assert!(failure.has_limit());
        let result = db.classify(&failure, &[1]);
        assert!(!result.soft);
        assert_eq!(result.fault, kind);
    }
}

#[test]
fn structural_and_scalar_checks_read_distinct_properties() {
    for (kind, expected) in [
        (Constraint, [Facet::Value, Facet::Member, Facet::Type]),
        (FamilySignature, [Facet::Type, Facet::Member, Facet::Type]),
        (ArgumentKind, [Facet::Kind; 3]),
        (FamilyArgumentKind, [Facet::Kind; 3]),
        (ConstantOperandType, [Facet::Type; 3]),
        (ConstantRuntime, [Facet::Value; 3]),
    ] {
        let actual = [General, Structural, Value].map(|c| kind.admission_failure_facet(c));
        assert_eq!(actual, expected);
    }
    let facets = |k: FaultKind| k.index_failure_facets(|| panic!("unexpected index read"));
    let range = |negative| ConstantInvalidValue.index_failure_facets(|| negative);
    assert_eq!(facets(IndexType), [(Index, Facet::Type)]);
    assert_eq!(facets(ConstantOperandType), [(Receiver, Facet::Type)]);
    assert_eq!(range(true), [(Index, Facet::Value)]);
    assert_eq!(
        range(false),
        [(Receiver, Facet::Shape), (Index, Facet::Value)]
    );
    assert!(facets(Arity).is_empty());
}

#[test]
fn rewrites_require_the_right_structured_input() {
    let element = FaultKind::pack_element_error_kind;
    let invalid = ConstantInvalidValue;
    assert_eq!(element(invalid, UntypedEmptyList), PackElementUntyped);
    assert_eq!(element(invalid, Ordinary), invalid);
    assert_eq!(element(Member, UntypedEmptyList), Member);
    let pattern = |k| Failure::new(k, "a").specialization_pattern_failure().kind;
    assert_eq!(pattern(ArgumentKind), SpecializationKind);
    assert_eq!(pattern(FamilyArgumentKind), FamilyArgumentKind);
}
