//! Phase 1.3 source audit, c9255ad5e2ee0a01e610a49c9dee29b932d5c471.
//! Each row identifies one receiving family. For envelopes this names the
//! adapter that absorbs dispatch. Dispatch then follows
//! the nested table. Output rows name the owner of the old payload. Every
//! producer has its own statically typed answer in catalogue!, even when
//! several producers used to return Output::Term, Output::Use or Output::Value.
//!
//! The provisional keys refine §2.9 where the inspected source makes additional
//! distinctions. All locations below are in resolver/src/templates.
//! - source_task.rs:64–73,379–451,614–719 distinguishes scope, registration
//!   status and pattern references. There is no Source::Pattern variant.
//!   Registration suppresses ordinary concept auto-application. Keep its view
//!   through formation, so a concrete selection there still fails before
//!   consulting a linked answer (source_uses/application.rs:450–458).
//! - source_registration.rs:36–174 queues nested declarations, records every
//!   error and returns the first. Only the all-families request performs this
//!   pass. A family request reads that answer. Its lifetime propagates. Retry
//!   must not duplicate declarations. RegisteredEntry omits repeated reporting.
//! - source_signature.rs:18–24 and source_registration.rs:130–151,188–201
//!   keep the declaration environment, signature, pattern site and default mode.
//! - source_task.rs:1075–1105 checks lexical authority for a private member.
//! - source_binding_task.rs:12–34 and source_uses/application.rs:178–196
//!   form operands and defaults before selection. Apply and Value must forward
//!   read-only restrictions. A preformed pack differs from written operands.
//! - source_uses.rs:121–139 and source_uses/description.rs:1–74 keep validation
//!   distinct from computing a value. Description returns its own typed result.
//! - source_contract.rs:54–109,151–166,235–250 keeps provisional structural
//!   pairs private. Compatible (§2.9, W2) replaces the separate map, so no
//!   Operation, Source or Output discriminant exists for it.

use garns_engine::catalogue::{
    AliasBody, Apply, Bound, Candidate, Check, Concept, Creation, Description, Member, Patterns,
    Phase, Query, Reference, Registration, Selection, Signature, Slot, Value,
};

/// A typo in a destination or a destination without a typed answer fails to compile.
fn family<Q: Query>() -> &'static str {
    std::any::type_name::<Q>()
}

#[test]
fn every_discriminant_has_exactly_one_typed_destination() {
    // Operation, lines 85–104. Source is the outer reference dispatcher.
    check(
        "Operation",
        &[
            ("Source", family::<Reference>()),
            ("Selection", family::<Selection>()),
            ("Concept", family::<Concept>()),
            ("Member", family::<Member>()),
            ("Expression", family::<Value>()),
            ("Call", family::<Value>()),
            // tasks.rs:69–88,138–201. Gate first, fall back only without a winner.
            ("EntryRequirement", family::<Selection>()),
            ("FallbackRequirement", family::<Selection>()),
            ("Candidate", family::<Candidate>()),
            ("Formal", family::<Bound>()),
            ("Slot", family::<Slot>()),
            ("Signature", family::<Signature>()),
            // tasks.rs:261–297,379–435. Replay ordinal and support mode survive.
            ("Replay", family::<Check>()),
            ("Guard", family::<Check>()),
        ],
    );
    // source_task.rs:10–24. Causal is the reference dispatcher with facets.
    check(
        "Source",
        &[
            ("Causal", family::<Reference>()),
            ("Entry", family::<Reference>()),
            ("RegisteredEntry", family::<Reference>()),
            ("Registration", family::<Registration>()),
            ("Reference", family::<Reference>()),
            ("Symbol", family::<Reference>()),
            // source_alias.rs:31–47 and source_task.rs:201–223 canonicalize
            // the declaration site and its enclosing or bound environment.
            ("Alias", family::<AliasBody>()),
            ("Creation", family::<Creation>()),
            ("Signature", family::<Signature>()),
            ("Apply", family::<Apply>()),
            ("Member", family::<Member>()),
            ("PatternArguments", family::<Patterns>()),
        ],
    );
    // Output, lines 113–127. Stage becomes a complete immutable bound frame.
    check(
        "Output",
        &[
            ("Description", family::<Description>()),
            ("Use", family::<Reference>()),
            ("Term", family::<Reference>()),
            ("Stage", family::<Bound>()),
            ("Check", family::<Check>()),
            ("Candidate", family::<Candidate>()),
            ("Requirement", family::<Selection>()),
            ("Selection", family::<Selection>()),
            ("Value", family::<Value>()),
            ("Slot", family::<Slot>()),
            ("Signature", family::<Signature>()),
        ],
    );
}

#[test]
fn nested_source_operands_and_evaluation_phases_are_accounted_for() {
    // source_uses.rs:20–34. ApplyTerm consumes the same result without a
    // caller projection. ApplyFormed includes the actual terms in the key.
    check(
        "UseOp",
        &[
            ("Reference", family::<Reference>()),
            ("Probe", family::<Reference>()),
            ("Describe", family::<Description>()),
            ("Prefix", family::<Reference>()),
            ("Replay", family::<Reference>()),
            ("Symbol", family::<Reference>()),
            ("Alias", family::<AliasBody>()),
            ("Member", family::<Member>()),
            ("Apply", family::<Apply>()),
            ("ApplyTerm", family::<Apply>()),
            ("ApplyFormed", family::<Apply>()),
            ("Form", family::<Reference>()),
        ],
    );
    // value_types.rs:7–15. Indices, names and probe mode travel on edges.
    check(
        "EvaluationOwner",
        &[
            ("Entry", Phase::Entry),
            ("Fallback", Phase::Fallback),
            ("Candidate", Phase::Candidate(0)),
            ("Concept", Phase::Concept),
            ("ConceptEntry", Phase::ConceptEntry),
            (
                "Member",
                Phase::Member {
                    name: garns_engine::catalogue::Name(0),
                    probe: true,
                },
            ),
        ],
    );
}

/// The cutover retires the producers. Keep the source-side variant names
/// independent of the typed mappings above. The Phase 5 history check
/// compares each list with its declaration in the cited pre-cutover tree.
fn check<T>(name: &str, rows: &[(&str, T)]) {
    let source = match name {
        "Operation" => "Source Selection Concept Member Expression Call EntryRequirement FallbackRequirement Candidate Formal Slot Signature Replay Guard",
        "Output" => "Description Use Term Stage Check Candidate Requirement Selection Value Slot Signature",
        "Source" => "Causal Entry RegisteredEntry Registration Reference Symbol Alias Creation Signature Apply Member PatternArguments",
        "UseOp" => "Reference Probe Describe Prefix Replay Symbol Alias Member Apply ApplyTerm ApplyFormed Form",
        "EvaluationOwner" => "Entry Fallback Candidate Concept ConceptEntry Member",
        _ => panic!("unmapped source enum {name}"),
    };
    let expected: Vec<_> = source.split_whitespace().collect();
    let mapped: Vec<_> = rows.iter().map(|row| row.0).collect();
    assert_eq!(expected, mapped, "complete, unique mapping of {name}");
}
