//! One owner for the diagnostic-code rule lists (causal contract section 4, ledger row
//! P3-013). D-14 and D-21 amend admission classification; other lists preserve the
//! recorded baseline. The tests at the end pin the approved lists and selectors.
use super::Failure;
use super::guard_proofs::Facet;

/// Failures that may reject a candidate when their evidence carries the current
/// immediate-context token (`Substitution::can_reject`), and that a primary guard may
/// account for (`is_primary_guard_failure`). Neither resource failures nor unsupported
/// semantic services are evidence that an authored candidate is invalid for a particular
/// supplied argument, so they are absent.
pub(super) const REJECTION_PERMISSION_CODES: [&str; 17] = [
    "E_NAME",
    "E_MEMBER",
    "E_VISIBILITY",
    "E_ARITY",
    "E_ARGUMENT_KIND",
    "E_FAMILY_ARGUMENT_KIND",
    "E_FAMILY_SIGNATURE",
    "E_CONSTRAINT",
    "E_NO_SPECIALIZATION",
    "E_TEMPLATE_REQUIREMENT",
    "E_CONSTANT_INVALID_VALUE",
    "E_CONSTANT_OPERAND_TYPE",
    "E_CONSTANT_RUNTIME",
    "E_INDEX_TYPE",
    "E_INDEX_EMPTY",
    "E_PACK_LENGTH_MISMATCH",
    "E_PACK_INDEX",
];

/// Admission failures of a deduced (captured) element that make its candidate nonviable
/// during selection (`bind_captures`). A formed default's admission failure stays hard.
pub(super) const CAPTURED_ADMISSION_REJECTION_CODES: [&str; 5] = [
    "E_ARGUMENT_KIND",
    "E_FAMILY_ARGUMENT_KIND",
    "E_FAMILY_SIGNATURE",
    "E_CONSTANT_OPERAND_TYPE",
    "E_CONSTRAINT",
];

/// Failures that are always hard: when the ordinary dispatch of a member alias fails
/// with one of them away from the access itself, the failure keeps closed evidence
/// instead of being re-derived with use evidence (`reference_segment_use`).
pub(super) const ALWAYS_HARD_CODES: [&str; 5] = [
    "E_INTERNAL",
    "E_ALIAS_LIMIT",
    "E_CONCEPT_LIMIT",
    "E_CONSTANT_UNSUPPORTED",
    "E_SPECIALIZATION_AMBIGUOUS",
];

/// The facet of the admitted argument that a failed admission read, by the failure's
/// code (`SourceBinding::admit` and `check_independent_arguments`). A code not listed
/// reads `ADMISSION_FAILURE_DEFAULT_FACET`.
pub(super) const ADMISSION_FAILURE_FACETS: [(&str, Facet); 4] = [
    ("E_ARGUMENT_KIND", Facet::Kind),
    ("E_FAMILY_ARGUMENT_KIND", Facet::Kind),
    ("E_FAMILY_SIGNATURE", Facet::Type),
    ("E_CONSTANT_OPERAND_TYPE", Facet::Type),
];
pub(super) const ADMISSION_FAILURE_DEFAULT_FACET: Facet = Facet::Value;

/// The operation producing E_CONSTRAINT matters: a module surface inspects members,
/// whereas nominal value admission inspects the formed value's type, not its payload.
#[derive(Clone, Copy)]
pub(super) enum AdmissionContext {
    General,
    Structural,
    Value,
}

/// Failures decided by a supplied sequence's length, which take that sequence's shape
/// (length) evidence: binding arity (`bind_inputs_use`) and pack builtins
/// (`pack_builtin_use`).
pub(super) const SHAPE_FAILURE_CODES: [&str; 1] = ["E_ARITY"];

/// An operand of a constant index (`index_use`).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum IndexOperand {
    Receiver,
    Index,
}

/// The operand facets that explain a failed constant index, by the failure's code
/// (`index_use`). A code not listed is closed. A range failure with a negative index
/// reads `NEGATIVE_INDEX_RANGE_FAILURE` instead.
pub(super) const INDEX_FAILURE_FACETS: [(&str, &[(IndexOperand, Facet)]); 3] = [
    ("E_INDEX_TYPE", &[(IndexOperand::Index, Facet::Type)]),
    (
        "E_CONSTANT_OPERAND_TYPE",
        &[(IndexOperand::Receiver, Facet::Type)],
    ),
    (
        "E_CONSTANT_INVALID_VALUE",
        &[
            (IndexOperand::Receiver, Facet::Shape),
            (IndexOperand::Index, Facet::Value),
        ],
    ),
];
/// A negative index is out of range whatever the receiver's length, so its range
/// failure reads only the index's value.
pub(super) const NEGATIVE_INDEX_RANGE_FAILURE: (&str, &[(IndexOperand, Facet)]) = (
    "E_CONSTANT_INVALID_VALUE",
    &[(IndexOperand::Index, Facet::Value)],
);

/// The evaluator's failure for an empty list without an expected element type, as code
/// and message (`garns_values` evaluate.rs). Six sites defer, skip or rename it by this
/// condition; it is matched here only, until it becomes a structured outcome.
pub(super) const UNTYPED_EMPTY_LIST: (&str, &str) = (
    "E_CONSTANT_INVALID_VALUE",
    "empty list requires expected element type",
);

/// A family-signature check failing with one of these codes makes a family pattern
/// variable a non-match rather than an error in the authoritative matcher.
pub(super) const FAMILY_SIGNATURE_NON_MATCH_CODES: [&str; 1] = ["E_FAMILY_SIGNATURE"];

/// In a structural module contract (`structural`), a required member whose lookup fails
/// with one of these codes is a soft non-match rather than an error.
pub(super) const STRUCTURAL_MEMBER_NON_MATCH_CODES: [&str; 1] = ["E_MEMBER"];

/// In a structural module contract (`structural`), a supplied member whose admission to
/// a required formal fails with one of these codes is a soft non-match rather than an
/// error.
pub(super) const STRUCTURAL_CONSTRAINT_NON_MATCH_CODES: [&str; 4] = [
    "E_CONSTRAINT",
    "E_ARGUMENT_KIND",
    "E_FAMILY_ARGUMENT_KIND",
    "E_CONSTANT_OPERAND_TYPE",
];

/// Every facet of an argument use. A primary fallback among several candidates keeps its
/// closed explanation only when the receiver and every supplied argument are closed in
/// all of them (`complete_application_use`).
pub(super) const ALL_FACETS: [Facet; 6] = [
    Facet::Value,
    Facet::Kind,
    Facet::Type,
    Facet::Validity,
    Facet::Shape,
    Facet::Member,
];

pub(super) fn permits_rejection(code: &str) -> bool {
    REJECTION_PERMISSION_CODES.contains(&code)
}

pub(super) fn captured_admission_rejects(code: &str) -> bool {
    CAPTURED_ADMISSION_REJECTION_CODES.contains(&code)
}

pub(super) fn always_hard(code: &str) -> bool {
    ALWAYS_HARD_CODES.contains(&code)
}

pub(super) fn admission_failure_facet(code: &str, context: AdmissionContext) -> Facet {
    // A family mismatch reached through a surface is a property of the supplied
    // module's selected member, not the signature of the module argument itself.
    if matches!(context, AdmissionContext::Structural)
        && matches!(code, "E_CONSTRAINT" | "E_FAMILY_SIGNATURE")
    {
        return Facet::Member;
    }
    if code == "E_CONSTRAINT" {
        match context {
            AdmissionContext::Value => return Facet::Type,
            AdmissionContext::General | AdmissionContext::Structural => {}
        }
    }
    ADMISSION_FAILURE_FACETS
        .iter()
        .find(|&&(listed, _)| listed == code)
        .map_or(ADMISSION_FAILURE_DEFAULT_FACET, |&(_, facet)| facet)
}

pub(super) fn reads_shape(code: &str) -> bool {
    SHAPE_FAILURE_CODES.contains(&code)
}

/// `negative_index` is asked only for a range failure.
pub(super) fn index_failure_facets(
    code: &str,
    negative_index: impl FnOnce() -> bool,
) -> &'static [(IndexOperand, Facet)] {
    let (range, negative) = NEGATIVE_INDEX_RANGE_FAILURE;
    if code == range && negative_index() {
        return negative;
    }
    INDEX_FAILURE_FACETS
        .iter()
        .find(|&&(listed, _)| listed == code)
        .map(|&(_, facets)| facets)
        .unwrap_or(&[])
}

pub(super) fn untyped_empty_list(code: &str, message: &str) -> bool {
    (code, message) == UNTYPED_EMPTY_LIST
}

pub(super) fn pack_element_error_code(code: &'static str, message: &str) -> &'static str {
    if untyped_empty_list(code, message) {
        "E_PACK_ELEMENT_UNTYPED"
    } else {
        code
    }
}

pub(super) fn primary_requirement_failure(code: &str) -> bool {
    code == "E_TEMPLATE_REQUIREMENT"
}

pub(super) fn specialization_pattern_failure(failure: Failure) -> Failure {
    if failure.code == "E_ARGUMENT_KIND" {
        Failure::new(
            "E_SPECIALIZATION_KIND",
            "pattern changes the kind of a family parameter",
        )
    } else {
        failure
    }
}

pub(super) fn family_signature_non_match(code: &str) -> bool {
    FAMILY_SIGNATURE_NON_MATCH_CODES.contains(&code)
}

pub(super) fn structural_member_non_match(code: &str) -> bool {
    STRUCTURAL_MEMBER_NON_MATCH_CODES.contains(&code)
}

pub(super) fn structural_constraint_non_match(code: &str) -> bool {
    STRUCTURAL_CONSTRAINT_NON_MATCH_CODES.contains(&code)
}

#[cfg(test)]
mod tests {
    use super::super::TermId;
    use super::super::uses::{ArgumentUse, Site, Substitution, Uses};
    use super::*;

    /// Baseline lists, with the operator-approved D-14 and D-21 amendments.
    #[test]
    fn rule_lists_match_the_approved_contract() {
        assert_eq!(
            REJECTION_PERMISSION_CODES,
            [
                "E_NAME",
                "E_MEMBER",
                "E_VISIBILITY",
                "E_ARITY",
                "E_ARGUMENT_KIND",
                "E_FAMILY_ARGUMENT_KIND",
                "E_FAMILY_SIGNATURE",
                "E_CONSTRAINT",
                "E_NO_SPECIALIZATION",
                "E_TEMPLATE_REQUIREMENT",
                "E_CONSTANT_INVALID_VALUE",
                "E_CONSTANT_OPERAND_TYPE",
                "E_CONSTANT_RUNTIME",
                "E_INDEX_TYPE",
                "E_INDEX_EMPTY",
                "E_PACK_LENGTH_MISMATCH",
                "E_PACK_INDEX",
            ]
        );
        assert_eq!(
            CAPTURED_ADMISSION_REJECTION_CODES,
            [
                "E_ARGUMENT_KIND",
                "E_FAMILY_ARGUMENT_KIND",
                "E_FAMILY_SIGNATURE",
                "E_CONSTANT_OPERAND_TYPE",
                "E_CONSTRAINT",
            ]
        );
        assert_eq!(
            ALWAYS_HARD_CODES,
            [
                "E_INTERNAL",
                "E_ALIAS_LIMIT",
                "E_CONCEPT_LIMIT",
                "E_CONSTANT_UNSUPPORTED",
                "E_SPECIALIZATION_AMBIGUOUS",
            ]
        );
        assert_eq!(
            ADMISSION_FAILURE_FACETS,
            [
                ("E_ARGUMENT_KIND", Facet::Kind),
                ("E_FAMILY_ARGUMENT_KIND", Facet::Kind),
                ("E_FAMILY_SIGNATURE", Facet::Type),
                ("E_CONSTANT_OPERAND_TYPE", Facet::Type),
            ]
        );
        assert_eq!(ADMISSION_FAILURE_DEFAULT_FACET, Facet::Value);
        assert_eq!(SHAPE_FAILURE_CODES, ["E_ARITY"]);
        let index: [(&str, &[(IndexOperand, Facet)]); 3] = [
            ("E_INDEX_TYPE", &[(IndexOperand::Index, Facet::Type)]),
            (
                "E_CONSTANT_OPERAND_TYPE",
                &[(IndexOperand::Receiver, Facet::Type)],
            ),
            (
                "E_CONSTANT_INVALID_VALUE",
                &[
                    (IndexOperand::Receiver, Facet::Shape),
                    (IndexOperand::Index, Facet::Value),
                ],
            ),
        ];
        assert_eq!(INDEX_FAILURE_FACETS, index);
        let negative: (&str, &[(IndexOperand, Facet)]) = (
            "E_CONSTANT_INVALID_VALUE",
            &[(IndexOperand::Index, Facet::Value)],
        );
        assert_eq!(NEGATIVE_INDEX_RANGE_FAILURE, negative);
        assert_eq!(
            UNTYPED_EMPTY_LIST,
            (
                "E_CONSTANT_INVALID_VALUE",
                "empty list requires expected element type"
            )
        );
        assert_eq!(FAMILY_SIGNATURE_NON_MATCH_CODES, ["E_FAMILY_SIGNATURE"]);
        assert_eq!(STRUCTURAL_MEMBER_NON_MATCH_CODES, ["E_MEMBER"]);
        assert_eq!(
            STRUCTURAL_CONSTRAINT_NON_MATCH_CODES,
            [
                "E_CONSTRAINT",
                "E_ARGUMENT_KIND",
                "E_FAMILY_ARGUMENT_KIND",
                "E_CONSTANT_OPERAND_TYPE"
            ]
        );
    }

    /// `ALL_FACETS` lists each facet once, in declaration order. A new facet makes the
    /// exhaustive match below fail to compile until the list is reviewed.
    #[test]
    fn all_facets_lists_every_facet_once() {
        fn position(facet: Facet) -> usize {
            match facet {
                Facet::Value => 0,
                Facet::Kind => 1,
                Facet::Type => 2,
                Facet::Validity => 3,
                Facet::Shape => 4,
                Facet::Member => 5,
            }
        }
        for (index, facet) in ALL_FACETS.into_iter().enumerate() {
            assert_eq!(position(facet), index, "{facet:?}");
        }
    }

    /// The predicates answer exactly from their lists.
    #[test]
    fn rule_predicates_follow_their_lists() {
        let unlisted = [
            "E_INTERNAL",
            "E_CONSTANT_UNSUPPORTED",
            "E_PACK_ELEMENT_UNTYPED",
            "",
        ];
        for code in REJECTION_PERMISSION_CODES {
            assert!(permits_rejection(code), "{code}");
        }
        for code in CAPTURED_ADMISSION_REJECTION_CODES {
            assert!(captured_admission_rejects(code), "{code}");
        }
        for code in ALWAYS_HARD_CODES {
            assert!(always_hard(code), "{code}");
            assert!(!permits_rejection(code), "{code} is hard and never rejects");
        }
        for code in unlisted {
            assert!(!permits_rejection(code), "{code}");
            assert!(!captured_admission_rejects(code), "{code}");
            assert!(!reads_shape(code), "{code}");
        }
        assert!(!always_hard("E_MEMBER"));
        assert!(!captured_admission_rejects("E_MEMBER"));
        for (code, facet) in ADMISSION_FAILURE_FACETS {
            assert_eq!(
                admission_failure_facet(code, AdmissionContext::General),
                facet,
                "{code}"
            );
        }
        assert_eq!(
            admission_failure_facet("E_CONSTRAINT", AdmissionContext::General),
            Facet::Value
        );
        assert_eq!(
            admission_failure_facet("E_CONSTRAINT", AdmissionContext::Structural),
            Facet::Member
        );
        assert_eq!(
            admission_failure_facet("E_CONSTRAINT", AdmissionContext::Value),
            Facet::Type
        );
        assert_eq!(
            admission_failure_facet("E_FAMILY_SIGNATURE", AdmissionContext::General),
            Facet::Type
        );
        assert_eq!(
            admission_failure_facet("E_FAMILY_SIGNATURE", AdmissionContext::Structural),
            Facet::Member
        );
        assert!(reads_shape("E_ARITY"));
        for (code, facets) in INDEX_FAILURE_FACETS {
            assert_eq!(index_failure_facets(code, || false), facets, "{code}");
        }
        let (range, negative) = NEGATIVE_INDEX_RANGE_FAILURE;
        assert_eq!(index_failure_facets(range, || true), negative);
        let mut asked = false;
        assert!(
            index_failure_facets("E_INDEX_TYPE", || {
                asked = true;
                true
            })
            .first()
            .is_some_and(|&(operand, _)| operand == IndexOperand::Index)
        );
        assert!(
            !asked,
            "only a range failure asks whether the index is negative"
        );
        assert!(index_failure_facets("E_ARITY", || false).is_empty());
        let (code, message) = UNTYPED_EMPTY_LIST;
        assert!(untyped_empty_list(code, message));
        assert!(!untyped_empty_list(
            code,
            "constant list index out of range"
        ));
        assert!(!untyped_empty_list("E_PACK_ELEMENT_UNTYPED", message));
        let codes = [
            "E_FAMILY_SIGNATURE",
            "E_MEMBER",
            "E_CONSTRAINT",
            "E_ARGUMENT_KIND",
            "E_INTERNAL",
            "",
        ];
        for code in codes {
            let signature = code == "E_FAMILY_SIGNATURE";
            assert_eq!(family_signature_non_match(code), signature, "{code}");
            let member = code == "E_MEMBER";
            assert_eq!(structural_member_non_match(code), member, "{code}");
            let constraint = matches!(code, "E_CONSTRAINT" | "E_ARGUMENT_KIND");
            assert_eq!(structural_constraint_non_match(code), constraint, "{code}");
        }
    }

    /// Ledger row P3-012: every facet projects its own argument-use property. Six distinct
    /// tokens make any crossed or merged mapping visible.
    #[test]
    fn each_facet_projects_its_own_argument_use_property() {
        let mut uses = Uses::default();
        let mut substitution = Substitution::default();
        let mut tokens = Vec::new();
        for _ in 0..6 {
            let token = substitution.fresh_token();
            tokens.push(uses.token(token));
        }
        for (index, token) in tokens.iter().enumerate() {
            assert!(!tokens[..index].contains(token), "tokens must be distinct");
            assert_ne!(*token, uses.closed());
        }
        let site = uses.site(Site {
            file: "/p/facets.garns".to_owned(),
            line: 1,
            column: 1,
        });
        let closed = uses.closed();
        let base = uses.argument(TermId(0), site, closed);
        let argument = ArgumentUse {
            evidence: tokens[0],
            kind_evidence: tokens[1],
            type_evidence: tokens[2],
            validity_evidence: tokens[3],
            shape_evidence: tokens[4],
            member_evidence: tokens[5],
            ..uses.get(base)
        };
        let expected = [
            (Facet::Value, tokens[0]),
            (Facet::Kind, tokens[1]),
            (Facet::Type, tokens[2]),
            (Facet::Validity, tokens[3]),
            (Facet::Shape, tokens[4]),
            (Facet::Member, tokens[5]),
        ];
        for (facet, token) in expected {
            assert_eq!(facet.project(&argument), token, "{facet:?}");
        }
    }
}
