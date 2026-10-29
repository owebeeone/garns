# Concepts acceptance coverage

Implementation evidence map, 29 October 2026. [Gate B](Concepts-GateB-Verdict.md)
has dual GO at workspace `e5a037b8442ca07c16b494bfd03ad6e4dfd9c4f8` /
member `fe0f9f3f6d0d9f853f04a3c946acea459edca84a`. It accepts cross-kind
integration and the failure, identity and isolation boundaries below. Gate C's
public graph, AST-preservation and final compatibility checks are now accepted
at the exact tuple in [the final verdict](Concepts-GateC-Verdict.md).
Exact tests identify the minimum contract; aggregate counts do not replace them.

## Cross-route breadth

`tests/test_concepts_acceptance.py` runs actual positioned parser CST through
`Resolver.run` and `collect_modules` then `create_components`. Its families are
module, world, build, deployment, type, intent, record, trait, value, recipe read,
recipe mutate, profile, alias and concept. Existing definition tails are retained.

| New test | Required behavior |
|---|---|
| `test_every_kind_true_false_local_and_pending_to_bound` | Each kind: positive/zero bound local guard plus generic-only pending declaration |
| `test_every_kind_guarded_primary_full_partial_shared_owners` | Each kind: guarded primary/full/partial application, promoted selection offsets, both-route calls into shared bind_formals/match_pattern/most_specific |
| `test_every_kind_family_role_and_primary_only_restriction` | Each kind: primary local false does not reject full specialization; family false rejects it; specialization family clause diagnoses |
| `test_every_kind_different_same_pattern_guards_and_order_invariance` | Each kind: positive/negative guarded identical patterns, primary zero fallback, reversed declarations and alpha-renamed formals |
| `test_boolean_default_forwarding_and_typed_empty_lists_in_both_routes` | Boolean defaults/arguments, forwarded Boolean, typed empty Boolean lists and mixed-list rejection; concrete values inspected in both representations |
| `test_direct_named_and_alias_concept_results_match` | Direct/named/alias check agrees for present/missing dependent member |

## Minimum-case map

All A1–D7 rows below are **Gate B verified** behavior, with the named fixtures
and the gate's independent reports as evidence. This does not pre-accept Gate C
or claim runtime execution. New final-phase evidence is listed separately.

| ID | Evidence | Status / remaining condition |
|---|---|---|
| A1 | `test_boolean_values.test_immutable_strict_payload_and_kind_identity` | Gate B verified: immutable true/false, payload rejection and Boolean/Integer identity separation |
| A2 | `test_concepts_acceptance.test_boolean_default_forwarding_and_typed_empty_lists_in_both_routes`; `test_boolean_values.test_boolean_types_and_recursive_lists` | Gate B verified |
| A3 | `test_boolean_values.test_literals_comparisons_and_logic`, `test_no_truthiness_or_comparison_coercion` | Gate B verified |
| A4 | `test_concepts.test_supports_false_value_differs_from_evaluate_false`; candidate `test_member_alias_support_does_not_test_its_truth` | Gate B verified |
| A5 | Same explicit true/false member fixtures as A4; `test_concept_conditions.test_supports_false_value_is_distinct_from_evaluated_false` | Gate B verified |
| A6 | `test_concepts.test_supports_typechecks_calls_without_evaluating_runtime_body`; `test_concepts_candidate_boundaries.test_static_declared_function_call_and_runtime_member` | Gate B verified: supports succeeds while evaluate of runtime call diagnoses in both routes |
| A7 | `test_concepts.test_supports_missing_dependent_member_and_short_circuit`; candidate boundary `test_accessibility_and_short_circuit_guarded_member_use`; shared `test_boolean_composition_shortcircuits_all_resolver_callbacks` | Gate B verified |
| A8 | Promoted `test_a8_true_or_skips_rhs_but_needed_bad_declaration_remains_hard`; candidate `test_true_or_skips_wrapper_but_does_not_hide_needed_invalid_alias`; shared callback suppression | Gate B verified: direct/named/alias RHS is skipped, while independently needed bad aliases remain hard |
| A9 | `test_concepts.test_generic_conditions_are_pending_until_application`; acceptance `test_every_kind_true_false_local_and_pending_to_bound`; validity `test_nested_list_pending_types_refine_after_binding`; candidate boundary `test_pending_capture_is_rechecked_after_concrete_binding` | Gate B verified |
| B1 | Promoted boundary `test_b1_accessibility_and_missing_member_reject_only_dependent_probe`; candidate boundary accessibility/short-circuit | Gate B verified: public/private/missing, positioned candidate rejection |
| B2 | Promoted boundary substituted application kind/arity plus component count; candidate boundary kind/arity and `test_probes_do_not_allocate_components_or_leak_nested_rejections` instrumentation | Gate B verified: correct/invalid formation and no probe component allocation |
| B3 | Promoted `test_b2_b3_substituted_application_kinds_arity_and_entity_alias_parity` compares direct/alias applied Ref identity; candidate `test_callable_entity_alias_preserves_signature_and_failure_classification`, `test_dependent_no_body_application_and_alias_preserve_fallback`; `test_generic_declarations.test_general_alias_publication_preserves_non_type_targets` compares canonical alias targets | Gate B verified: identity, successful validity and dependent/hard classification have explicit assertions across these cases |
| B4 | Promoted boundary named signature bindings and existing named-call checks; candidate `test_needed_complete_callable_signature_stays_hard_before_call_mismatch`, `test_valid_callable_signature_wrong_argument_still_falls_back`, `test_signature_type_formation_checks_independent_later_types`, `test_receiver_evidence_does_not_soften_independent_signature_type`; selected-world promoted signature regression | Gate B verified: all required parameter/return types checked before positional/named/arity rejection; independent malformed signatures remain hard |
| B5 | Promoted `test_b5_independent_bad_definitions_and_alias_constants_stay_hard`, `test_b5_template_argument_validation_finishes_independent_siblings`, `test_deduced_candidate_defaults_validate_independent_later_defaults`; candidate `test_application_arguments_finish_independent_validation_after_rejection`, `test_builtin_formation_uses_shared_sibling_validation`, `test_recovered_formal_keeps_later_expected_type_validation_hard`, `test_specialization_defaults_finish_independent_validation` | Gate B verified: explicit/extra/default/builtin/recovered-dependent slots finish independent validation; no unrelated fallback permission |
| B6 | Promoted boundary `test_b6_nested_no_viable_selection_is_local_substitution_failure`; candidate boundary `test_dependent_no_body_application_and_alias_preserve_fallback` | Gate B verified: direct/alias nested formation rejection preserves primary fallback |
| B7 | Promoted boundary `test_b7_nested_ambiguity_and_selected_body_are_hard`; candidate boundary `test_selected_schema_body_failure_and_nested_ambiguity_are_hard` | Gate B verified: hard diagnostic with no candidate fallback; named-wrapper repetition remains under D1 |
| B8 | Promoted boundary direct/indirect/changing recursion, configured limit and unsupported operation; candidate changing-argument limit plus existing direct-cycle/unsupported tests | Gate B verified for cycles/budget/unsupported classes; see D5 for the indirect candidate cycle fixture |
| B9 | Promoted `test_b9_rejected_probes_restore_caches_observers_and_allocations`, `test_losing_alias_candidate_does_not_publish_its_concept_target`; candidate `test_probes_do_not_allocate_components_or_leak_nested_rejections`, `test_rejected_outer_probe_does_not_publish_inner_application_references` | Gate B verified: rejected outer guard, ordinary later application, single reference publication, allocation/cache/observer cleanup and restored contexts |
| C1 | `test_concepts.test_false_local_requirement_and_family_requirement`; candidate `test_primary_local_does_not_restrict_specialization`; acceptance `test_every_kind_family_role_and_primary_only_restriction` | Gate B verified |
| C2 | Same three family-role fixtures as C1 explicitly reject a matching specialization through primary family admission | Gate B verified |
| C3 | Acceptance `test_every_kind_family_role_and_primary_only_restriction`; shared `test_family_and_local_checks_are_scheduled_independently` | Gate B verified |
| C4 | `test_concepts.test_primary_only_family_and_duplicate_clauses`; acceptance `test_every_kind_family_role_and_primary_only_restriction` | Gate B verified |
| C5 | `test_concepts.test_plan_c5_general_patterns_and_primary_fallback`; acceptance `test_every_kind_different_same_pattern_guards_and_order_invariance`; candidate `test_identical_patterns_filter_before_ordering` | Gate B verified |
| C6 | `test_concepts.test_guarded_identical_patterns_filter_before_ordering`; candidate `test_identical_patterns_filter_before_ordering` | Gate B verified: overlapping true same-pattern guards diagnose ambiguity |
| C7 | New `test_filtering_precedes_pattern_specificity_in_both_directions`, checking selected source in both routes | Gate B verified |
| C8 | Acceptance `test_every_kind_different_same_pattern_guards_and_order_invariance` | Gate B verified: all-kind declaration reversal and alpha-renamed formals |
| D1 | Promoted `test_d1_inline_named_alias_parity_for_pending_success_and_failure`, `test_d1_wrapper_parity_for_needed_hard_boundary_classes`; candidate `test_direct_named_and_alias_wrappers_preserve_hard_failures`; cross-route `test_direct_named_and_alias_concept_results_match` | Gate B verified: pending/present/missing plus independent invalid constant, nested ambiguity and selected-body errors through direct/named/alias forms |
| D2 | Acceptance `test_every_kind_guarded_primary_full_partial_shared_owners`; promoted boundary `test_d2_d3_concept_primary_full_and_partial_share_selection`; candidate boundary `test_concept_partial_selection_defaults_and_unchanged_false` | Gate B verified |
| D3 | `test_concepts.test_concept_specialization_false_does_not_retry_primary`; candidate `test_selected_false_concept_does_not_retry_primary`; D2 boundary cases | Gate B verified |
| D4 | New cross-route `test_named_concept_defaults_and_captured_forwarding_in_both_routes`, positive/negative capture | Gate B verified |
| D5 | Promoted `test_b8_cycles_limits_and_unsupported_operations_never_fallback`, `test_d5_finite_recursive_concept_specialization_terminates`; candidate `test_indirect_concept_cycle_stays_hard`, `test_changing_argument_concept_recursion_is_bounded`, existing `test_concept_cycle_is_hard` and `test_recursive_concept_terminates_at_full_specialization` | Gate B verified: direct/indirect/changing-argument failure and finite specialized termination |
| D6 | Promoted `test_d6_same_named_instances_keep_boolean_binding_and_method_receiver_edges`, `test_selected_guards_publish_receiver_specific_compiletime_evidence`; candidate `test_receiver_captures_and_canonical_alias_identity` plus rejected/ordinary reference-publication fixture | Gate B verified: distinct bindings/results, receiver-specific compile-time evidence and separate promoted runtime receiver-use edges; standalone runtime-body limits remain explicit |
| D7 | Promoted `test_d7_canonical_concept_identity_and_per_use_provenance`; candidate `test_repeated_concept_application_identity_keeps_use_origins` | Gate B verified: C<2> and C<1+1> have equal applied identity/key and distinct authored per-use provenance/SourceSpan |

## Entry points and limits

The new breadth matrix proves binding/selection in both representation APIs when
passing. It does not certify runtime body execution. Syntax-only evidence lives
in `test_concepts_parser`; mode/probe service evidence lives in
`test_concept_conditions` and `test_expression_probe`. Their green status cannot
substitute for route-level tests for concrete binding and failure behavior.

The five subprocess fixtures in `test_concepts_entrypoints` cover actual parse
CST output, check true/false named guards with machine diagnostics, generic
pending check versus require-complete exit 3, selected-world analyze true/false
guards, and an unselected invalid guarded generic outside the selected closure.
Promoted accepted-condition observer events (`condition`, `condition_reference`,
`concept_application`) provide receiver-specific **compile-time** evidence. The
boundary fixture proves rejected guard events are absent while selected true
receiver events are retained. These events are not runtime method-use edges.
The separate promoted D6 analyze fixture executes semantic analysis of
`one.worker.ping()` and asserts the runtime signature edge belongs to `one`,
with no edge for `two`, while their concept results differ. Candidate capture
identity evidence does not by itself establish runtime receiver graph support.

Full public graph exposure, authored runtime predicate/casing/structured-path
preservation and unaffected PostgreSQL probe remain final acceptance obligations. Existing general template and
reference tests establish baseline mechanisms; they do not automatically close
concept-specific behavior. No live database test is required for this feature.

## Verified execution and remaining acceptance

Gate B's corrected tuple received independent Code and State GO after one
callable-signature remediation. Both reviewers ran 120 concepts tests plus shared
call-binding and argument-scheduling suites. State additionally recorded 42
independent route/scenario observations; Code ran the twelve-test template
acceptance suite. See the [verdict](Concepts-GateB-Verdict.md) and verbatim reports
for exact commands, revisions and observations.

The source owners' final focused evidence included candidate concepts,
all-kind acceptance, creation SFINAE, generic/constant arguments, shared validity
and call scheduling. The candidate's remediation run passed 155 tests and its
latest boundary run passed 35 methods. These are supporting source-owner results,
not additional independent review runs.

Documentation checks on the Gate C working tree: each of the two new concepts
blocks in `TEMPLATES.md` independently returned exit 0 from both `python -B -m
garns parse` and `check`; the inline header-guard/value-predicate example also
returned check exit 0 when used in a concrete alias fixture. The concatenated
public examples passed both representation routes and the bounded-parser test
(two test methods in 5.826 seconds). These checks validate the published examples,
not strict completion of every open generic definition.

Historical pre-Gate-C obligations were settled public graph/visitor and authored-AST tests,
a rerun of the complete database-free suite, and explicit corpus compatibility.
The pre-remediation 680-test unit run is historical compatibility evidence only.
The earlier corpus attempt stopped at a Windows native-path/POSIX-manifest
comparison before syntax admission; it must not be reported as a corpus pass.
Final counts and skips are now filed in the settled Gate C checkpoint/verdict.
No live database operation is required.

## Additional integration evidence

Method names below belong to `test_concepts_boundaries` (promoted) or
`test_concepts_candidate_boundaries` (candidate), unless a file is explicit.

| Contract | Exact fixtures / observation |
|---|---|
| Multi-slot failure scheduling | Promoted `test_b5_template_argument_validation_finishes_independent_siblings` and `test_deduced_candidate_defaults_validate_independent_later_defaults`; candidate `test_application_arguments_finish_independent_validation_after_rejection`, `test_builtin_formation_uses_shared_sibling_validation`, `test_recovered_formal_keeps_later_expected_type_validation_hard`, `test_specialization_defaults_finish_independent_validation`, `test_specialization_patterns_do_not_hide_independent_errors`. Unknown/invalid later actual/default/pattern slots stay hard after earlier permitted dependent rejection; reversed orders and dependent-only fallback controls are explicit. |
| Registration identity without speculative selection | Candidate `test_closed_full_duplicates_use_canonical_argument_identity`, `test_canonical_matching_patterns_with_distinct_guards_remain_eligible`, `test_registration_forms_closed_actuals_without_target_selection_or_effects`, `test_registration_defers_component_dependent_full_pattern_identity`. Equivalent closed actuals detect duplicates, distinct guards still filter, and registration neither selects the target family nor publishes references or creates components. |
| Practical parser compatibility | `test_parser_normalization.test_exact_public_template_examples_parse_with_bounded_forest`, `test_normalized_reference_shapes_preserve_tokens_and_positions`, `test_real_ambiguity_remains_an_error`; formerly stalled public template examples now complete, source tokens/positions remain intact, and genuinely different comparison/application parses still require explicit boundaries. |

All minimum behavior rows have executable evidence and accepted Gate B scope.
The final-phase obligations above are now recorded in the accepted Gate C verdict.


## Gate C accepted native integration

The final candidate uses direct CST v2 from one LALR grammar and optional Rust
runtime, with Python/Lark fallback only on native unavailability. Gate B's old
Earley ambiguity behavior is historical; explicit application syntax and the
new CST are operator-authorized amendments, documented in LALR-CST-Contract.md.
Current parser fixtures are test_native_reference_shapes_preserve_tokens_and_positions
and test_explicit_boundary_and_strict_grammar_conflicts, rather than the former
normalization/ambiguous-forest fixtures named in the historical table above.

Graph tests verify authored syntax and role-specific requirements, direct and
aliased concept/call links, runtime-body exclusion, read-only views, canonical
bindings, original nested list-item reference spans and causal receiver tokens.
PostgreSQL probe goldens remain unchanged. The actual 201-schema corpus syntax
and complete Python/native document parity checks pass. Compiler and default
analysis pass on 12/13 applications; TenantMind's independently reproduced
baseline failure and unrelated TacticalRMM evidence debt remain explicit in
Concepts-CorpusBaselineFindings.md. This is not a strict full-corpus GO claim.

The Gate C review brief records current source scope, operator amendments and
verification limits. Final evidence: 769 unit tests OK with one existing Windows
privilege skip; both focused round-1 reviewers GO. See the Gate C checkpoint and
verdict for the accepted tuple and explicit corpus limitations.
