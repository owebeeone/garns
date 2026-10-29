# Concepts acceptance coverage

Gate B evidence map, 29 October 2026. Gate A has dual GO; that acceptance
covers shared values, conditions/probes and the first module/concept adapters.
This document maps implementation-plan minimum cases to executable evidence and
records remaining acceptance gaps. An existing fixture means an identified test,
not a claim that an unexecuted current-tree suite passed.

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

Initial breadth execution exposed promoted guard traversal gaps outside the first
module/concept adapters. Those failures were reported to the promoted owner;
no unsupported diagnostic is accepted as a passing negative guard test. The corrected
breadth outcome is recorded below.

## Minimum-case map

Status labels: **fixture** means concrete existing executable evidence;
**partial** means the named fixture covers only part of the exact minimum;
**gap** means no sufficient concepts-specific acceptance fixture identified;
**pending** means a new correction/fixture has not reached verified evidence.
Gate C must close partial/gap/pending entries or state an explicit unaccepted scope.

| ID | Evidence | Status / remaining condition |
|---|---|---|
| A1 | `test_boolean_values.test_immutable_strict_payload_and_kind_identity` | fixture: immutable true/false, payload rejection and Boolean/Integer identity separation |
| A2 | `test_concepts_acceptance.test_boolean_default_forwarding_and_typed_empty_lists_in_both_routes`; `test_boolean_values.test_boolean_types_and_recursive_lists` | fixture |
| A3 | `test_boolean_values.test_literals_comparisons_and_logic`, `test_no_truthiness_or_comparison_coercion` | fixture |
| A4 | `test_concepts.test_supports_false_value_differs_from_evaluate_false`; candidate `test_member_alias_support_does_not_test_its_truth` | fixture |
| A5 | Same explicit true/false member fixtures as A4; `test_concept_conditions.test_supports_false_value_is_distinct_from_evaluated_false` | fixture |
| A6 | `test_concepts.test_supports_typechecks_calls_without_evaluating_runtime_body`; `test_concepts_candidate_boundaries.test_static_declared_function_call_and_runtime_member` | fixture: supports succeeds while evaluate of runtime call diagnoses in both routes |
| A7 | `test_concepts.test_supports_missing_dependent_member_and_short_circuit`; candidate boundary `test_accessibility_and_short_circuit_guarded_member_use`; shared `test_boolean_composition_shortcircuits_all_resolver_callbacks` | fixture |
| A8 | Promoted `test_a8_true_or_skips_rhs_but_needed_bad_declaration_remains_hard`; candidate `test_true_or_skips_wrapper_but_does_not_hide_needed_invalid_alias`; shared callback suppression | fixture: direct/named/alias RHS is skipped, while independently needed bad aliases remain hard |
| A9 | `test_concepts.test_generic_conditions_are_pending_until_application`; acceptance `test_every_kind_true_false_local_and_pending_to_bound`; validity `test_nested_list_pending_types_refine_after_binding`; candidate boundary `test_pending_capture_is_rechecked_after_concrete_binding` | fixture |
| B1 | Promoted boundary `test_b1_accessibility_and_missing_member_reject_only_dependent_probe`; candidate boundary accessibility/short-circuit | fixture: public/private/missing, positioned candidate rejection |
| B2 | Promoted boundary substituted application kind/arity plus component count; candidate boundary kind/arity and `test_probes_do_not_allocate_components_or_leak_nested_rejections` instrumentation | fixture: correct/invalid formation and no probe component allocation |
| B3 | Promoted `test_b2_b3_substituted_application_kinds_arity_and_entity_alias_parity` compares direct/alias applied Ref identity; candidate `test_callable_entity_alias_preserves_signature_and_failure_classification`, `test_dependent_no_body_application_and_alias_preserve_fallback`; `test_generic_declarations.test_general_alias_publication_preserves_non_type_targets` compares canonical alias targets | fixture: identity, successful validity and dependent/hard classification have explicit assertions across these cases |
| B4 | Promoted boundary named signature bindings and existing test_concepts named-call checks; candidate boundary predicate/function signature fixtures | fixture |
| B5 | Promoted `test_b5_independent_bad_definitions_and_alias_constants_stay_hard`, `test_b5_template_argument_validation_finishes_independent_siblings`, `test_deduced_candidate_defaults_validate_independent_later_defaults`; candidate `test_application_arguments_finish_independent_validation_after_rejection`, `test_builtin_formation_uses_shared_sibling_validation`, `test_recovered_formal_keeps_later_expected_type_validation_hard`, `test_specialization_defaults_finish_independent_validation` | fixture: explicit/extra/default/builtin/recovered-dependent slots finish independent validation; no unrelated fallback permission |
| B6 | Promoted boundary `test_b6_nested_no_viable_selection_is_local_substitution_failure`; candidate boundary `test_dependent_no_body_application_and_alias_preserve_fallback` | fixture: direct/alias nested formation rejection preserves primary fallback |
| B7 | Promoted boundary `test_b7_nested_ambiguity_and_selected_body_are_hard`; candidate boundary `test_selected_schema_body_failure_and_nested_ambiguity_are_hard` | fixture: hard diagnostic with no candidate fallback; named-wrapper repetition remains under D1 |
| B8 | Promoted boundary direct/indirect/changing recursion, configured limit and unsupported operation; candidate changing-argument limit plus existing direct-cycle/unsupported tests | fixture for cycles/budget/unsupported classes; see D5 for the indirect candidate cycle fixture |
| B9 | Promoted `test_b9_rejected_probes_restore_caches_observers_and_allocations`, `test_losing_alias_candidate_does_not_publish_its_concept_target`; candidate `test_probes_do_not_allocate_components_or_leak_nested_rejections`, `test_rejected_outer_probe_does_not_publish_inner_application_references` | fixture: rejected outer guard, ordinary later application, single reference publication, allocation/cache/observer cleanup and restored contexts |
| C1 | `test_concepts.test_false_local_requirement_and_family_requirement`; candidate `test_primary_local_does_not_restrict_specialization`; acceptance `test_every_kind_family_role_and_primary_only_restriction` | fixture |
| C2 | Same three family-role fixtures as C1 explicitly reject a matching specialization through primary family admission | fixture |
| C3 | Acceptance `test_every_kind_family_role_and_primary_only_restriction`; shared `test_family_and_local_checks_are_scheduled_independently` | fixture |
| C4 | `test_concepts.test_primary_only_family_and_duplicate_clauses`; acceptance `test_every_kind_family_role_and_primary_only_restriction` | fixture |
| C5 | `test_concepts.test_plan_c5_general_patterns_and_primary_fallback`; acceptance `test_every_kind_different_same_pattern_guards_and_order_invariance`; candidate `test_identical_patterns_filter_before_ordering` | fixture |
| C6 | `test_concepts.test_guarded_identical_patterns_filter_before_ordering`; candidate `test_identical_patterns_filter_before_ordering` | fixture: overlapping true same-pattern guards diagnose ambiguity |
| C7 | New `test_filtering_precedes_pattern_specificity_in_both_directions`, checking selected source in both routes | fixture |
| C8 | Acceptance `test_every_kind_different_same_pattern_guards_and_order_invariance` | fixture: all-kind declaration reversal and alpha-renamed formals |
| D1 | Promoted `test_d1_inline_named_alias_parity_for_pending_success_and_failure`, `test_d1_wrapper_parity_for_needed_hard_boundary_classes`; candidate `test_direct_named_and_alias_wrappers_preserve_hard_failures`; cross-route `test_direct_named_and_alias_concept_results_match` | fixture: pending/present/missing plus independent invalid constant, nested ambiguity and selected-body errors through direct/named/alias forms |
| D2 | Acceptance `test_every_kind_guarded_primary_full_partial_shared_owners`; promoted boundary `test_d2_d3_concept_primary_full_and_partial_share_selection`; candidate boundary `test_concept_partial_selection_defaults_and_unchanged_false` | fixture |
| D3 | `test_concepts.test_concept_specialization_false_does_not_retry_primary`; candidate `test_selected_false_concept_does_not_retry_primary`; D2 boundary cases | fixture |
| D4 | New cross-route `test_named_concept_defaults_and_captured_forwarding_in_both_routes`, positive/negative capture | fixture |
| D5 | Promoted `test_b8_cycles_limits_and_unsupported_operations_never_fallback`, `test_d5_finite_recursive_concept_specialization_terminates`; candidate `test_indirect_concept_cycle_stays_hard`, `test_changing_argument_concept_recursion_is_bounded`, existing `test_concept_cycle_is_hard` and `test_recursive_concept_terminates_at_full_specialization` | fixture: direct/indirect/changing-argument failure and finite specialized termination |
| D6 | Promoted `test_d6_same_named_instances_keep_boolean_binding_and_method_receiver_edges`, `test_selected_guards_publish_receiver_specific_compiletime_evidence`; candidate `test_receiver_captures_and_canonical_alias_identity` plus rejected/ordinary reference-publication fixture | fixture: distinct bindings/results, receiver-specific compile-time evidence and separate promoted runtime receiver-use edges; standalone runtime-body limits remain explicit |
| D7 | Promoted `test_d7_canonical_concept_identity_and_per_use_provenance`; candidate `test_repeated_concept_application_identity_keeps_use_origins` | fixture: C<2> and C<1+1> have equal applied identity/key and distinct authored per-use provenance/SourceSpan |

## Entry points and limits

The new breadth matrix proves binding/selection in both representation APIs when
passing. It does not certify runtime body execution. Syntax-only evidence lives
in `test_concepts_parser`; mode/probe service evidence lives in
`test_concept_conditions` and `test_expression_probe`. Their green status cannot
substitute for route-level tests where the table marks a gap.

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

## Recorded execution

- Initial new breadth run: 5 test methods, 85 failing subcases in 25.666 seconds;
  findings primarily promoted guard traversal gaps, plus two fixture issues
  corrected locally (generic-only source and selecting a concrete forwarded
  component instead of its generic pending companion).
- Corrected Boolean and basic direct/named/alias parity tests:
  `..\.venv\Scripts\python.exe -B -m unittest tests.test_concepts_acceptance.ConceptsAcceptanceTests.test_boolean_default_forwarding_and_typed_empty_lists_in_both_routes tests.test_concepts_acceptance.ConceptsAcceptanceTests.test_direct_named_and_alias_concept_results_match`
  - 2 tests passed in 2.805 seconds.
- Corrected breadth suite: `..\.venv\Scripts\python.exe -B -m unittest tests.test_concepts_acceptance`
  - 6 tests passed in 26.938 seconds, after promoted owner correction.
- Added specificity-reversal and captured/defaulted concept parity fixtures:
  their two focused test methods passed in 2.638 seconds.
- Final expanded breadth suite:
  `..\.venv\Scripts\python.exe -B -m unittest tests.test_concepts_acceptance`
  - 8 tests passed in 26.207 seconds, covering the 14-kind cross-route
  breadth matrix plus shared deep cases. No complete Gate B or Gate C acceptance
  is asserted here.

- Entry-point suite: `..\.venv\Scripts\python.exe -B -m unittest tests.test_concepts_entrypoints`
  - 5 tests passed in 29.151 seconds after the promoted owner repaired guard
  obligation records for the existing validator diagnostic contract.
- Parser normalization regression and parser compatibility:
  `..\.venv\Scripts\python.exe -B -m unittest tests.test_parser_normalization tests.test_concepts_parser tests.test_parser`
  - 26 tests passed in 31.535 seconds. The exact 1,296-byte concatenated public
  TEMPLATES examples previously stalled in raw Lark ambiguity expansion; local
  canonical ambiguity construction reduced the in-memory raw stage to 0.331
  seconds and post-normalization to 0.00062 seconds. Genuine operator ambiguity
  still raises the positioned parser error. The previously stalled semantic
  `test_template_acceptance.TemplateAcceptanceTests.test_public_documentation_examples_parse_and_resolve_together`
  passed independently in 2.400 seconds through both representation routes.

## Additional integration evidence

Method names below belong to `test_concepts_boundaries` (promoted) or
`test_concepts_candidate_boundaries` (candidate), unless a file is explicit.

| Contract | Exact fixtures / observation |
|---|---|
| Multi-slot failure scheduling | Promoted `test_b5_template_argument_validation_finishes_independent_siblings` and `test_deduced_candidate_defaults_validate_independent_later_defaults`; candidate `test_application_arguments_finish_independent_validation_after_rejection`, `test_builtin_formation_uses_shared_sibling_validation`, `test_recovered_formal_keeps_later_expected_type_validation_hard`, `test_specialization_defaults_finish_independent_validation`, `test_specialization_patterns_do_not_hide_independent_errors`. Unknown/invalid later actual/default/pattern slots stay hard after earlier permitted dependent rejection; reversed orders and dependent-only fallback controls are explicit. |
| Registration identity without speculative selection | Candidate `test_closed_full_duplicates_use_canonical_argument_identity`, `test_canonical_matching_patterns_with_distinct_guards_remain_eligible`, `test_registration_forms_closed_actuals_without_target_selection_or_effects`, `test_registration_defers_component_dependent_full_pattern_identity`. Equivalent closed actuals detect duplicates, distinct guards still filter, and registration neither selects the target family nor publishes references or creates components. |
| Practical parser compatibility | `test_parser_normalization.test_exact_public_template_examples_parse_with_bounded_forest`, `test_normalized_reference_shapes_preserve_tokens_and_positions`, `test_real_ambiguity_remains_an_error`; formerly stalled public template examples now complete, source tokens/positions remain intact, and genuinely different comparison/application parses still require explicit boundaries. |

## Boundary-suite evidence provenance

Both source owners stopped at Gate B readiness. The promoted owner reports its
final 20 boundary methods passing; its earlier combined evidence was 118 concept
checks plus 22 reference and 9 target-naming tests. The candidate owner reports
135 passing tests across candidate concepts, its final 31 boundary methods,
all-kind acceptance, creation SFINAE, module creation, generic declarations and
constant arguments. These are source-owner supplied results, not additional runs
by this document editor. Exact fixtures above identify the behavior independently
of those totals; counts do not substitute for their assertions.

All A1-D7 minimum behavior rows now have identified executable fixture evidence.
This is a coverage inventory and Gate B readiness record, not an independent
GO verdict. Public graph API exposure, final documentation and the strict final
full regression remain Gate C obligations; the lane owner's current composite
run must be recorded with its actual final result rather than inferred here.
