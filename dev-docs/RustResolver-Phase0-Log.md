# Rust resolver: Phase 0 log

Phase 0 of RustResolver-ImplementationPlan-DRAFT.md (reference fixes, report and harness
work, candidate-route inventory, baseline, freeze), 31 October 2026, in the `variadic`
lane. The operator approved the plan in full the same day. Gate 0 remediation, round 1
(1 November 2026, operator decision D-7 (a)), corrected sections 1, 3, 4, 5 and 7; each
correction is dated where it is made. Gate 0 roots (G0-n) and findings are those of
RustResolver-Gate0-Verdict.md and its two reviews; operator decisions (D-n) are recorded
in RustResolver-DecisionRequests.md.

## 1. Depth-2 member-reference error: fixed in Python

**Cause.** `templates.canonical` follows a `type` declaration to its underlying type
and guarded the walk by *declaration* uid. `C[list[list[Integer]]].R` leads to
`C[list[Integer]].R`, the same declaration `R` with other bindings, so the guard
treated it as a cycle and returned `R` unresolved. At depth 1 the next step is a
different specialization's `R`, so it worked. `representations.domain` had the same
guard on the same declared-type chain.

**Fix** (commit `6dd92bc`). Both guards use instance identity (`Ref.identity()`) and
stop on an identity repeat. `6dd92bc` also stopped every walk after 32 steps, the
alias-expansion limit. This section first called the behavior past 32 steps unchanged,
"as for alias chains"; both claims were wrong (Gate 0 Safety P2-1, and the Consistency
review's invariant analysis). Before `6dd92bc` a chain of distinct declarations was
followed to its end, bounded only by Python's recursion limit. The new bound cut it
after 32 steps: `canonical` returned the declaration it had reached, unresolved, and
`domain` reported `E_REPRESENTATION_DOMAIN` for any non-cyclic chain of 33 or more
steps. And where an alias chain past 32 steps gives `E_ALIAS_LIMIT`, these walks stopped
with no limit diagnostic.

**Correction** (Gate 0 remediation, 1 November 2026, D-7 (a); G0-2). Both guards keep
the instance-identity set and still stop on an identity repeat, but the bound now counts
only the steps whose declaration already occurred on the chain, and the walk stops when
that count reaches the limit. A chain of distinct declarations is followed to its end
again, as before `6dd92bc`; a chain that revisits one declaration resolves up to the
limit and stops one step past it with the existing outcome (unresolved in `canonical`,
`E_REPRESENTATION_DOMAIN` in `domain`). The Rust resolver replaces the bound with R4.

**Evidence.** A new test,
`test_specialization.SpecializationTests.test_declared_type_recursion_follows_instances_not_declarations`,
fails on the old code exactly at depth 2 and above, and passes with the fix. The unit
suite passes, and the report harness shows 0 differences on all 1,810 recorded calls:
no existing program recursed through declared types beyond depth 1.

**Evidence for the correction** (Python tests run on zt-magenta; the raising reviewers
verify). `test_specialization.py`: `test_distinct_declared_type_chains_are_not_capped`
and `test_representations.py`: `test_distinct_numeric_chains_are_not_capped`: a 40-step
chain of distinct declarations is accepted, and a 40-step distinct chain of declared
numeric types raises no `E_REPRESENTATION_DOMAIN` in `domain`; at 32 and 33 steps, for
both guards, distinct chains resolve, and a chain repeating one declaration resolves at
the limit and stops one step past it; the depth-2 test above still passes. The depth-2
evidence this section lacked for `domain` and for the field form (Gate 0 Consistency
P3-5) is `test_representations.py`: `test_domain_follows_instances_not_declarations` and
`test_specialization.py`: `test_declared_field_type_follows_instances`.
All four methods pass in the G6AU Python remediation overlay's Windows unit run:
794 tests, 0 failures, 0 skips. Evidence:
`target/g6au-gate0/integration/python/unit.stderr.txt`, SHA-256
`e192db1f9395edfc80a2de53de806265474289c2869763401a73b47017c74416`.
The recovered `ad0cc73` negative-control run has both Consistency P3-5 methods failing
at depth 2 (also 5 and 30): declared field `E_CONSTRAINT`, numeric domain
`E_REPRESENTATION_DOMAIN`. Four methods produced eight failing subtests; exit 1.
`python/p3-5-new-tests-at-ad0cc73.txt` under the same evidence root has SHA-256
`67f3f2101d6246692113a002e1e3585506525ff09a020819712fb6df4df2151e`.
This is recovered earlier evidence, not a fresh G6AU negative-control run. Its original
invocation was not printed, and that old checkout's tests have since been restored;
`python/recovered-negative-controls.json` records those provenance limits. The final
combined extension's harness unit run is separately recorded in the Gate 0 checkpoint.

## 2. Inheritance cycles by instance identity: Rust only (listed difference)

Implementing this in Python was not small, so per the plan it is a listed expected
difference that only the Rust resolver implements.

**What was tried.** `validate_inheritance` keyed by instance identity, the member-lookup
guard in `Resolver.members` keyed by identity instead of (declaration, name, creation
path), a bound on `contributes_storage`, and skipping dependent bases while validating a
generic definition. Terminating recursive inheritance was then accepted, including
member lookup through it. But a self-cycle and a runaway chain hit `RecursionError` or
hung inside `Ref.identity()`. That function is recursive and uncached; on these
programs identities nest inside identities and shared parts are recomputed, so the cost
explodes. Using it in hot guards is not viable in Python. All of it was reverted.

**Expected differences for the Rust resolver (R8):**

| Program shape | Python reference | Rust resolver |
|---|---|---|
| `C[N]` inherits `C[N-1]` (or a specialization does), ending at a specialization | `E_INHERITANCE_CYCLE` | accepted |
| member lookup through that chain (`x.Base`) | `E_INHERITANCE_CYCLE` ("cyclic member lookup") | resolves |
| a true cycle (`A inherits B`, `B inherits A`; `C[N] inherits C[N]`) | `E_INHERITANCE_CYCLE` | `E_INHERITANCE_CYCLE` |
| runaway growth (`C[T] inherits C[list[T]]`) | **hangs** (existing defect) | budget diagnostic `E_INHERITANCE_LIMIT` (new code, by analogy with `E_ALIAS_LIMIT` and `E_CREATION_LIMIT`) |

**Other declaration-keyed guards** found while doing this (`host_only_type`,
`Resolver.derives`, `base_entries`' `('bases', uid)` key, the member-lookup key). In the
Rust resolver every cycle check uses instance identity (R4); none of these currently
gives a wrong result in the test suite.

## 3. Report canonicalization: done differently from the plan text

The plan said work-dependent logs would be deduplicated and ordered by content *in the
report*. Tests rely on some logs' production order (`report['relation_checks'][-1]`,
`report['renamer_proposals'][0]`), so changing the report's order would break tests that
are part of the parity target. Instead:

- **In the report** (commit `e3a3472`): only `resolutions` changes, to the number of
  distinct resolved references, because a bare count of lookups can't be compared any
  other way. No test reads it.
- **In the harness:** `selection_trace`, `template_applications`, `candidate_rejections`,
  `external_bindings`, `relation_checks`, `read_dependencies` and
  `representation_checks` are compared as deduplicated, content-ordered sets. Tests
  that read one of these logs' order (for example `relation_checks[-1]`) still check it.
- **`dependent_obligations`** is compared as the exact list in report order (Gate 0
  remediation, 1 November 2026, D-7 (a); G0-4). From `e3a3472` it was one of eight
  set-compared logs, and this section said that "order that consumers rely on stays
  checked by the tests that use it". That was false for this log:
  `check --require-complete` and `analyze` emit one `E_INCOMPLETE` per obligation in
  report order, no test pinned the order of several, and a set hides a reordered or
  duplicated obligation (Gate 0 Safety P2-3). The reference records each obligation
  once, when it is first found (`resolver.py` 474), so the exact list is the contract
  (R6). The plan's canonicalization rule now says the same, for seven set-compared logs
  instead of eight. The obligation-order/count harness test and all 11 diagnostic-output
  tests pass in the focused Windows run (20 tests total, 0 failures),
  `target/g6au-gate0/harness/focused-tests.log`, SHA-256 `ddc6bcf7ccfd3d8cfde1549d4fbdd8bffeb1dc34979e2126210970c1e0f25d53`.
  The recovered baseline `2382018` diagnostic-test overlay also passes all 11 tests,
  including `test_incomplete_obligations_keep_report_order`, in 9.680 seconds:
  `target/g6au-gate0/integration/python/cli_order_test_at_2382018_overlay.txt`, SHA-256
  `fc7b1e15be2572179595083549a63775fa9a241254ee736e6ad04aa1020fd639`.
  The retained baseline checkout and its sole tracked test overlay were verified; the
  historical log does not print the original invocation. This is prior-run evidence.

## 4. Harness extension

`tools/report_harness.py` (commit `e3a3472`) now records four routes:

| Route | Entry point | Notes |
|---|---|---|
| `promoted` | `Resolver.run` | the check report |
| `analysis` | `analyze_resolved` | **previously unrecorded**: the analyzer builds its own `Resolver` and never calls `run` |
| `graph` | `from_documents` | walked through the public API classes in `resolved_graph/api.py`, after the test finishes so the walk cannot change what the test sees |
| `candidate` | `ComponentCreationPass.run` | route being retired; not part of parity |

Plus `record-corpus`, which runs every public example application in-process through
`promoted`, `analysis` and `graph`. The corpus suite itself runs `python -m garns check`
in subprocesses that in-process hooks cannot see.

**Canonical form.** To make two runs of unchanged code identical, these are
normalized:
- temporary-directory names, the member root, and the `/virtual` root (drive-dependent);
- random UUIDs and 64-hex hash IDs (alone or prefixed, as in `field:<hash>`), renumbered
  by first appearance; some of them hash temporary paths. Correction (Gate 0
  remediation, 1 November 2026, D-7 (a); G0-3): inside the order-free logs of section 3
  the numbering restarted for every entry, which this bullet did not say, so two entries
  that differed only in which instance they referenced became one set element (Gate 0
  Safety P2-2). Since the remediation, a 64-hex ID inside an order-free entry that is a
  key of the report's `relation_references` is replaced by the SHA-256 of that
  reference's identity fields (the fields that `selected` hashes, `collection_types.py`
  20-30), with paths normalized and nested IDs replaced the same way; an ID that is not
  a key is a harness error naming the field, never renumbered per entry.
  All nine harness self-tests pass in the focused Windows run, including the
  four identity-sensitivity controls above, missing/cyclic identity errors, path
  normalization, deep chains and obligation ordering. Evidence:
  `target/g6au-gate0/harness/focused-tests.log`, SHA-256 `ddc6bcf7ccfd3d8cfde1549d4fbdd8bffeb1dc34979e2126210970c1e0f25d53`.
- shared and cyclic objects, as numbered back-references.

Two defects found and fixed on the way:
- the graph adapter builds a fresh view object on every access, so views are numbered by
  their stable `identity` instead of by object;
- freed temporaries' ids were being reused, creating false back-references, so visited
  objects are kept alive.

**Sensitivity.** A one-word change to one candidate-route warning gave 19 differences.
Changing one graph property (`implementation_kind`) gave 10 graph differences and
nothing else.

## 5. Candidate-route inventory

The unit suite was run with every program given to the candidate collector captured,
together with its candidate outcome, and also run through the promoted resolver. 180
test methods ran 739 candidate-route programs (708 distinct).

| Test file | Covered | Carried over | Routes disagree |
|---|---|---|---|
| `test_concepts` | 1 | 0 | 0 |
| `test_concepts_acceptance` | 8 | 0 | 0 |
| `test_concepts_candidate` | 3 | 17 | 0 |
| `test_concepts_candidate_boundaries` | 3 | 27 | 5 |
| `test_concepts_validity` | 2 | 0 | 0 |
| `test_constant_arguments` | 6 | 0 | 0 |
| `test_creation_diagnostics` | 0 | 3 | 0 |
| `test_creation_sfinae` | 0 | 14 | 5 |
| `test_generic_declarations` | 30 | 0 | 0 |
| `test_module_collector` | 0 | 6 | 1 |
| `test_module_creation` | 0 | 18 | 2 |
| `test_module_freezing` | 0 | 1 | 0 |
| `test_native_candidate` | 0 | 3 | 0 |
| `test_static_path_admission` | 10 | 0 | 0 |
| `test_target_naming` | 5 | 0 | 1 |
| `test_template_acceptance` | 9 | 0 | 0 |
| **Total** | **77** | **89** | **14** |

- **Covered:** every program the method runs is also run, unchanged, by a promoted-route
  test.
- **Carried over:** 198 programs were only ever checked through the candidate route.
  `tests/test_candidate_carryover.py` with `tests/fixtures/candidate_carryover.json`
  now pins the promoted resolver's diagnostic codes for each. These are the parity
  target once the candidate tests are retired (Phase 7).
- **Routes disagree:** 16 programs. 10 are not rule conflicts:
  - 5 where the candidate route reports `UNSUPPORTED` (the promoted route is right);
  - 4 where the promoted route reports `E_NAME` for a predicate body such as
    `=Unknown`, which the candidate route never checks (the program is invalid; the
    promoted route is right);
  - 1 collector-only test with a missing import file.
- **Candidate-route internals** (class added 1 November 2026, Gate 0 remediation,
  D-7 (a); Gate 0 Consistency P3-3): methods that exercise candidate-route modules
  directly (their data structures, freezing, instantiation context, or the collector's
  input checks) without giving the route a source program. The capture could not see
  them, and they carry nothing over. Retired with the route.

The capture counted test IDs. The static listing at the end of this section covers every
method that imports or runs a candidate-route module, including the internals, and
reconciles the figures with the plan's.

### Open decision P0-1: five rule disagreements (six programs)

In these, the two routes implement **different language rules** (rule 1 appears in two
programs). Because the candidate
route is retired, the operator must choose which rule the Rust resolver implements. This
is needed before Phase 3 (templates) and Phase 4 (concepts), not before.

| # | Program shape | Candidate route | Promoted route (current reference) |
|---|---|---|---|
| 1 | `supports(Target[M])` where `Target[type T]` and `M` is a dependent module | failed probe: the candidate is rejected | hard `E_ARGUMENT_KIND` |
| 2 | two specializations whose dependent paths are equivalent (`X.Item` / `Y.Item`), differing in another argument (`V` / `Integer`) | ordered by the other argument: the more specific one is selected | `E_SPECIALIZATION_AMBIGUOUS` |
| 3 | a primary's `public` formal after partial specialization (`create Provider[list[Text]] as provider`, then `provider.Item`) | visible | `E_MEMBER` |
| 4 | an undeducible specialization parameter (`specialize[type X] module Choose[X.Item]`, `create Choose[Text]`) | candidate rejection; the primary is used | hard `E_UNBOUND_SPECIALIZATION_PARAMETER` |
| 5 | a type cycle (`type X = Y`, `type Y = X`, used by a field) | `CYCLE` | **accepted silently** |

Case 5 looks like a defect in the promoted route either way. Until the decision is
taken, the carry-over test pins the promoted outcomes, marked `routes_disagree`.

**Decisions (operator):**

1. **Rule 1, 31 October 2026: the promoted rule.** A probe whose failure is certain from
   declared kinds or arity, for every possible binding, is a hard error at the
   declaration (`E_ARGUMENT_KIND`, `E_ARITY`), reported even with no `create`. Only
   failures that depend on the actual arguments make a probe false and drop the
   candidate, as with `supports(M.Key)`. Same reasoning as C++: substitution failure is
   soft, but a requirement that would always fail makes the program ill-formed, and
   compilers diagnose kind and arity mismatches at the definition.
2. **Rule 2, 31 October 2026: the candidate rule.** Patterns are first-order terms; a
   dependent path such as `X.Item` is the term "member `Item` of variable `X`", so
   `X.Item` and `Y.Item` compare equal under unification and ordering proceeds on the
   remaining arguments. In the example, `Specific` is selected. C++ partial ordering
   agrees. **Listed difference:** the Python reference reports
   `E_SPECIALIZATION_AMBIGUOUS`.
3. **Rule 3, 31 October 2026: the candidate rule.** A primary's `public` formal is a
   member of every instance of the family, bound to that instance's argument, whichever
   body is selected. A selected body that also declares a member with that name is a
   duplicate-member error. **Listed difference:** the Python reference reports
   `E_MEMBER`.
4. **Rule 4, 31 October 2026: the promoted rule.** A specialization parameter that is
   not deducible (appearing only inside dependent paths such as `X.Item`) is a hard
   `E_UNBOUND_SPECIALIZATION_PARAMETER` at the declaration, as in C++ ("template
   parameters not deducible in partial specialization").
5. **Rule 5, 31 October 2026: report the cycle.** A cycle of declared types
   (`type X = Y`, `type Y = X`) is `E_ALIAS_CYCLE` at the declaration. The Python
   reference currently accepts it silently, a defect to fix in the reference.

Rules 1 and 4 share one principle: a declaration that can never apply is an error where
it is written, never a candidate that silently drops out.

### Static listing and reconciliation (1 November 2026)

Gate 0 remediation (D-7 (a); Gate 0 Consistency P3-3). The capture above saw only the
methods that gave the candidate route a source program. This listing covers every test
method that imports or runs a module of plan decision 3 (`module_collector`,
`module_creation`, `module_structures`, `scope_class`, `module_policies`, `creation_*`,
`instantiation_context`). It is read from the test sources at `521a8b0`, which equal
those at `2382018` for every file listed, so it can be repeated without the reference:

- **Imports.** `git grep -n -E 'garns\.frontend\.(module_collector|module_creation|module_structures|scope_class|module_policies|creation_[a-z_]+|instantiation_context)' 521a8b0 -- tests/`
  names 18 files. A nineteenth, `test_concepts_validity`, imports
  `tests.test_constant_arguments` and calls its `routes` helper, which runs both routes.
  The corpus and database suites import none of these modules, and no other `garns`
  module calls the candidate route (only `tools/report_harness.py` hooks it).
- **Runs.** A method runs the route when its body, or a helper it calls, uses a name
  imported from those modules. Some helpers come from other test files:
  `test_concepts_candidate_boundaries` uses `create` and `errors` of
  `test_concepts_candidate`, and once `routes` of `test_concepts_acceptance`;
  `test_generic_declarations`, `test_template_acceptance` and `test_concepts_validity`
  use `routes` of `test_constant_arguments`.
- **Classes.** Carried over and Routes disagree are the methods that the carry-over
  fixture names as `origin` (Routes disagree when one of their cases has
  `routes_disagree` at the baseline). Covered is every other method that gives the route
  a source program. Candidate-route internals is defined above. **Kept** is a method
  that does not run the route: it stays, and Phase 7 removes its file's candidate-route
  imports.

| File | Methods (test IDs) | Covered | Carried over | Routes disagree | Internals | Kept |
|---|---|---|---|---|---|---|
| `test_concepts` | 15 | 1 | 0 | 0 | 0 | 14 |
| `test_concepts_acceptance` | 8 | 8 | 0 | 0 | 0 | 0 |
| `test_concepts_candidate` | 20 | 3 | 17 | 0 | 0 | 0 |
| `test_concepts_candidate_boundaries` | 35 | 3 | 27 | 5 | 0 | 0 |
| `test_concepts_validity` | 6 | 2 | 0 | 0 | 0 | 4 |
| `test_constant_arguments` | 7 | 6 | 0 | 0 | 0 | 1 |
| `test_creation_diagnostics` | 3 | 0 | 3 | 0 | 0 | 0 |
| `test_creation_sfinae` | 19 | 0 | 14 | 5 | 0 | 0 |
| `test_generic_declarations` | 30 | 30 | 0 | 0 | 0 | 0 |
| `test_instantiation_context` | 7 | 0 | 0 | 0 | 7 | 0 |
| `test_module_collector` | 8 | 0 | 6 | 1 | 1 | 0 |
| `test_module_creation` | 20 | 0 | 18 | 2 | 0 | 0 |
| `test_module_freezing` | 6 | 0 | 1 | 0 | 5 | 0 |
| `test_module_structures` | 13 | 0 | 0 | 0 | 13 | 0 |
| `test_native_candidate` | 3 | 0 | 3 | 0 | 0 | 0 |
| `test_static_path_admission` | 7 (13) | 5 (10) | 0 | 0 | 0 | 2 (3) |
| `test_target_naming` | 9 | 5 | 0 | 1 | 0 | 3 |
| `test_template_acceptance` | 12 | 9 | 0 | 0 | 0 | 3 |
| `test_value_evaluator` | 10 | 0 | 0 | 0 | 0 | 10 |
| **Total** | **238 (244)** | **72 (77)** | **89** | **14** | **26** | **37 (38)** |

| File | Class | Methods |
|---|---|---|
| `test_concepts` | Covered | `test_nongeneric_module_guards_have_positioned_outcomes_in_both_routes` |
| `test_concepts` | Kept | `test_named_concept_and_boolean_argument`, `test_false_local_requirement_and_family_requirement`, `test_guarded_identical_patterns_filter_before_ordering`, `test_plan_c5_general_patterns_and_primary_fallback`, `test_primary_only_family_and_duplicate_clauses`, `test_supports_missing_dependent_member_and_short_circuit`, `test_supports_false_value_differs_from_evaluate_false`, `test_supports_typechecks_calls_without_evaluating_runtime_body`, `test_concept_specialization_false_does_not_retry_primary`, `test_supports_named_call_arguments_bind_by_name`, `test_guarded_full_duplicates_are_rejected_at_registration`, `test_guarded_partial_duplicates_are_alpha_and_position_independent`, `test_cycles_and_closed_errors_are_hard`, `test_generic_conditions_are_pending_until_application` |
| `test_concepts_acceptance` | Covered | `test_every_kind_true_false_local_and_pending_to_bound`, `test_every_kind_guarded_primary_full_partial_shared_owners`, `test_every_kind_family_role_and_primary_only_restriction`, `test_every_kind_different_same_pattern_guards_and_order_invariance`, `test_filtering_precedes_pattern_specificity_in_both_directions`, `test_named_concept_defaults_and_captured_forwarding_in_both_routes`, `test_direct_named_and_alias_concept_results_match`, `test_boolean_default_forwarding_and_typed_empty_lists_in_both_routes` |
| `test_concepts_candidate` | Covered | `test_missing_dependent_lookup_does_not_hide_independent_siblings`, `test_independent_operand_admission_remains_hard_in_both_orders`, `test_independent_list_conflicts_remain_hard_for_all_permutations` |
| `test_concepts_candidate` | Carried over | `test_named_and_direct_guards`, `test_primary_local_does_not_restrict_specialization`, `test_selected_false_concept_does_not_retry_primary`, `test_identical_patterns_filter_before_ordering`, `test_dependent_supports_short_circuits`, `test_concept_cycle_is_hard`, `test_member_alias_support_does_not_test_its_truth`, `test_primary_without_specializations_obeys_guard`, `test_recursive_concept_terminates_at_full_specialization`, `test_concept_default_and_captured_forwarding`, `test_needed_nondependent_concept_typo_is_hard`, `test_dependent_member_wrong_boolean_type_rejects_specialization`, `test_supports_division_checks_validity_without_constant_computation`, `test_supports_member_division_does_not_compute_operation`, `test_supports_dependent_mixed_kind_uses_active_probe_tokens`, `test_supports_independent_malformed_operands_are_hard`, `test_missing_dependent_lookup_alone_retains_primary_fallback` |
| `test_concepts_candidate_boundaries` | Covered | `test_needed_complete_callable_signature_stays_hard_before_call_mismatch`, `test_valid_callable_signature_wrong_argument_still_falls_back`, `test_receiver_evidence_does_not_soften_independent_signature_type` |
| `test_concepts_candidate_boundaries` | Carried over | `test_static_declared_function_call_and_runtime_member`, `test_call_independent_invalid_argument_stays_hard`, `test_selected_schema_body_failure_and_nested_ambiguity_are_hard`, `test_dependent_no_body_application_and_alias_preserve_fallback`, `test_probes_do_not_allocate_components_or_leak_nested_rejections`, `test_concept_partial_selection_defaults_and_unchanged_false`, `test_changing_argument_concept_recursion_is_bounded`, `test_receiver_captures_and_canonical_alias_identity`, `test_guarded_duplicate_definitions_rejected_without_family_use`, `test_accessibility_and_short_circuit_guarded_member_use`, `test_pending_capture_is_rechecked_after_concrete_binding`, `test_nontemplate_guarded_member_reference_uses_common_admission`, `test_arity_failure_depends_on_receiver_signature_not_argument_contents`, `test_application_arguments_finish_independent_validation_after_rejection`, `test_builtin_formation_uses_shared_sibling_validation`, `test_recovered_formal_keeps_later_expected_type_validation_hard`, `test_specialization_defaults_finish_independent_validation`, `test_direct_named_and_alias_wrappers_preserve_hard_failures`, `test_indirect_concept_cycle_stays_hard`, `test_rejected_outer_probe_does_not_publish_inner_application_references`, `test_repeated_concept_application_identity_keeps_use_origins`, `test_true_or_skips_wrapper_but_does_not_hide_needed_invalid_alias`, `test_specialization_patterns_do_not_hide_independent_errors`, `test_closed_full_duplicates_use_canonical_argument_identity`, `test_canonical_matching_patterns_with_distinct_guards_remain_eligible`, `test_registration_forms_closed_actuals_without_target_selection_or_effects`, `test_signature_type_formation_checks_independent_later_types` |
| `test_concepts_candidate_boundaries` | Routes disagree | `test_static_predicate_calls_validate_signature_without_body`, `test_dependent_wrong_signature_rejects_candidate`, `test_dependent_application_kind_and_arity_reject_without_allocation`, `test_callable_entity_alias_preserves_signature_and_failure_classification`, `test_registration_defers_component_dependent_full_pattern_identity` |
| `test_concepts_validity` | Covered | `test_nested_list_pending_types_refine_after_binding`, `test_nested_list_dependent_mismatch_still_falls_back` |
| `test_concepts_validity` | Kept | `test_type_entities_are_not_primitive_values`, `test_closed_invalid_operands_are_hard`, `test_division_probe_does_not_compute`, `test_dependent_invalid_expression_falls_back` |
| `test_constant_arguments` | Covered | `test_integer_and_string_constant_expressions`, `test_generic_bracket_arguments_still_parse_unambiguously`, `test_expected_types_defaults_and_dependent_constraints`, `test_typed_source_errors_in_both_consumers`, `test_shared_core_is_called_by_both_consumers`, `test_shared_pattern_and_ordering_owners` |
| `test_constant_arguments` | Kept | `test_reference_intent_and_record_use_shared_binding_owner` |
| `test_creation_diagnostics` | Carried over | `test_human_and_machine_reports_explain_every_rejected_candidate`, `test_same_source_creation_under_two_parents_does_not_mix_candidates`, `test_successful_fallback_does_not_report_rejected_candidate_as_error` |
| `test_creation_sfinae` | Carried over | `test_missing_dependent_member_rejects_candidate_and_primary_is_used`, `test_existing_public_parameter_selects_candidate_without_an_alias`, `test_private_parameter_rejects_candidate_instead_of_the_creation`, `test_no_viable_candidate_preserves_all_rejection_reasons`, `test_selected_body_failure_is_hard_and_does_not_fall_back`, `test_non_dependent_typo_is_hard`, `test_alias_definition_failure_is_outside_immediate_context`, `test_discarded_deep_lookup_does_not_publish_usage`, `test_valid_but_losing_candidate_does_not_publish_usage`, `test_bound_module_parameter_supports_dependent_public_member`, `test_member_on_non_scope_and_wrong_member_category_reject_candidates`, `test_unknown_requested_name_is_still_hard_outside_substitution`, `test_only_winning_candidate_publishes_reference_effects`, `test_public_parameter_visibility_also_applies_outside_sfinae` |
| `test_creation_sfinae` | Routes disagree | `test_undeducible_parameter_is_recorded_as_candidate_rejection`, `test_public_primary_parameter_survives_partial_specialization`, `test_equivalent_dependent_paths_allow_ordering_by_other_arguments`, `test_unsupported_candidate_syntax_is_not_silently_discarded`, `test_probe_cannot_allocate_a_not_yet_created_constant_component` |
| `test_generic_declarations` | Covered | `test_type_and_record_specializations_in_both_routes`, `test_parameterized_alias_primary_full_and_partial`, `test_module_alias_does_not_allocate_until_created`, `test_callable_alias_preserves_callee_kind`, `test_component_alias_shares_existing_allocation`, `test_alias_specialization_dependent_target_failure_uses_primary`, `test_value_alias_specialization_operand_failure_uses_primary`, `test_dependent_pattern_failure_direct_and_through_alias`, `test_dependent_value_pattern_failure_direct_and_through_alias`, `test_needed_dependent_candidate_default_rejects_candidate`, `test_unused_dependent_default_is_not_evaluated`, `test_selected_non_alias_body_failure_is_hard`, `test_no_viable_nested_selection_rejects_outer_candidate`, `test_ambiguous_nested_selection_is_hard`, `test_recursive_alias_is_a_hard_error`, `test_bad_explicit_value_does_not_reject_candidates`, `test_specialization_kind_mismatches_are_hard`, `test_captured_and_parameterized_members_retain_selected_owner`, `test_literal_only_failure_in_dependent_expression_is_hard`, `test_constant_alias_failure_forwarded_through_dependent_target_is_hard`, `test_nested_selection_dependence_does_not_escape_its_candidate`, `test_needed_candidate_defaults_use_formal_type`, `test_specialized_alias_cycles_are_typed_errors`, `test_no_viable_specialization_exposes_rejection_reason`, `test_chained_successful_lookup_preserves_causal_evidence`, `test_general_alias_publication_preserves_non_type_targets`, `test_list_expected_type_dependence_is_retained`, `test_independent_list_references_do_not_become_candidate_fallback`, `test_list_reference_validation_preserves_contextual_empty_inference`, `test_list_validation_checks_all_siblings_before_candidate_rejection` |
| `test_instantiation_context` | Candidate-route internals | `test_same_definition_distinct_creations_paths_and_frozen_inventory`, `test_unused_reports_public_fields_but_not_latent_nested_modules`, `test_call_is_not_a_required_policy_attachment`, `test_attachment_records_usage_and_satisfies_only_its_slot`, `test_missing_parameters_report_both_origins_without_allocating`, `test_path_retains_captured_bindings_and_external_targets_rejected`, `test_no_selected_body_and_duplicate_names` |
| `test_module_collector` | Carried over | `test_nested_scopes_forward_references_order_and_source_locations`, `test_module_kinds_and_exported_creation_are_preserved`, `test_visibility_modifiers_and_template_parameter_kinds_are_enums`, `test_specializations_are_collected_without_unsafe_syntactic_cache_keys`, `test_duplicate_diagnostics_preserve_both_locations_and_continue`, `test_duplicate_formals_report_instead_of_crashing_collection` |
| `test_module_collector` | Routes disagree | `test_imports_exports_and_anonymous_rules_do_not_lift_reference_names` |
| `test_module_collector` | Candidate-route internals | `test_rejects_nonpositioned_input_instead_of_inventing_locations` |
| `test_module_creation` | Carried over | `test_two_parents_create_four_children_with_identical_arguments`, `test_nested_capture_alias_resolves_per_enclosing_creation`, `test_missing_extra_wrong_kind_unknown_names_and_unused_invalid_child`, `test_default_uses_preceding_bound_formal`, `test_exact_and_partial_selection_and_no_inventory_for_unselected_body`, `test_ambiguity_retains_both_declaration_origins`, `test_owned_cycle_and_argument_changing_expansion_are_bounded`, `test_creation_and_binding_origins_include_selected_definition`, `test_qualified_record_references_allow_finite_mutual_reference_graph`, `test_qualified_private_type_is_rejected_even_in_same_source_file`, `test_owned_record_types_preserve_component_identity`, `test_module_family_parameter_creates_fresh_supplied_definitions`, `test_partial_order_prefers_exact_over_partial_and_repeated_variables_unify`, `test_successfully_terminating_argument_dependent_recursion`, `test_circular_binding_is_not_a_grounded_reference_cycle`, `test_component_to_module_projection_keeps_arguments_but_creates_fresh_child`, `test_unused_module_family_still_checks_declared_parameter_kinds`, `test_module_is_not_a_field_type_or_container_element_type` |
| `test_module_creation` | Routes disagree | `test_alias_cycle_and_forward_component_dependency_are_distinguished` (agrees since `239197f`), `test_unsupported_forms_are_errors_not_successful_silent_gaps` |
| `test_module_freezing` | Carried over | `test_collector_freezes_after_all_forward_declarations_are_present` |
| `test_module_freezing` | Candidate-route internals | `test_named_factories_link_scopes_and_hide_owner_provider`, `test_freeze_protects_definition_and_lexical_scope_containers`, `test_frozen_only_hash_uses_declaration_identity`, `test_completed_binding_cache_does_not_reuse_component_identity`, `test_environment_snapshot_is_validated_and_detached` |
| `test_module_structures` | Candidate-route internals | `test_lexical_lookup_shadowing_and_formals_are_not_body_members`, `test_enum_fields_reject_raw_string_categories`, `test_duplicate_diagnostic_retains_both_origins`, `test_world_build_and_deployment_are_module_kinds`, `test_captured_bindings_use_formal_identity_not_spelling`, `test_cache_reuses_definition_but_creations_stay_distinct`, `test_shared_components_and_finite_reference_cycles_preserve_identity`, `test_capture_and_selected_component_identity_distinguish_cache_keys`, `test_lookup_finds_template_family_then_exact_selection_finds_body`, `test_partial_selection_is_an_explicit_abc_boundary_with_request_origin`, `test_nested_record_members_preserve_scope_and_source_order`, `test_bound_member_uses_retain_owner_and_request_provenance`, `test_provenance_branches_for_creation_and_external_argument` |
| `test_native_candidate` | Carried over | `test_named_concept_and_transparent_alias`, `test_partial_selection_and_raw_selected_body`, `test_guard_roles_and_capture` |
| `test_static_path_admission` | Covered (each runs as two test IDs) | `test_field_binding_labels_reject_all_nonstatic_suffixes`, `test_alias_as_rejects_call_index_and_application`, `test_keys_dependencies_and_configuration_slots`, `test_shape_errors_are_hard_even_in_unused_generic_specializations`, `test_plain_dotted_labels_and_alias_controls` |
| `test_static_path_admission` | Kept (each runs as two test IDs, except `test_accounting_rejects_nonstatic_keys_before_extracting_names`) | `test_dynamic_lineage_remains_conservative_and_placement_wildcard_is_sibling`, `test_accounting_rejects_nonstatic_keys_before_extracting_names` |
| `test_target_naming` | Covered | `test_creator_binding_and_no_metadata_allocation_both_routes`, `test_invalid_attachments_are_resolution_errors`, `test_defaults_custom_modules_aliases_and_specializations`, `test_component_and_nonmodule_parameter_rejected`, `test_forwarded_module_parameter_both_routes` |
| `test_target_naming` | Routes disagree | `test_candidate_resource_name_binding_retains_resource_semantics_limit` |
| `test_target_naming` | Kept | `test_resource_view_preserves_owner_order_and_bindings`, `test_imported_modules_and_forwarded_scope_parameter`, `test_shared_provider_keeps_its_own_scope_across_worlds` |
| `test_template_acceptance` | Covered | `test_every_family_selects_primary_full_and_partial_through_shared_owners`, `test_exact_value_specializations_use_evaluated_identity_and_formal_context`, `test_contextual_empty_patterns_order_full_before_partial_in_both_routes`, `test_literal_lists_do_not_erase_nominal_element_types`, `test_non_deduced_value_patterns_are_ordered_by_evaluated_identity`, `test_public_documentation_examples_parse_and_resolve_together`, `test_pattern_type_context_distinguishes_substitution_from_bad_definitions`, `test_fixed_alias_patterns_receive_the_same_value_type_checks_as_literals`, `test_large_literal_and_computed_integer_values_bind_exactly_in_both_routes` |
| `test_template_acceptance` | Kept | `test_grammar_template_inventory_matches_acceptance_matrix`, `test_large_integer_identity_is_exact_recursive_and_visible_in_selected_graph`, `test_visitor_exposes_values_aliases_and_authored_requires_tree` |
| `test_value_evaluator` | Kept | `test_strings_and_parameter_lookup`, `test_exact_arithmetic`, `test_integer_literal_exceeds_host_decimal_conversion_threshold`, `test_typed_empty_and_nested_lists`, `test_failures_are_positioned_and_unsupported_operations_stay_explicit`, `test_pending_lookup_is_not_converted_to_a_value`, `test_pending_expected_type_still_checks_independent_payloads`, `test_candidate_validation_finishes_independent_siblings_in_every_context`, `test_validation_defers_only_typed_candidate_lookup_failures`, `test_validation_keeps_pending_and_inactive_candidate_evidence_distinct` |

**Reconciliation with the plan's 202 methods in 15 files** (plan section 5, Phase 0).
The plan's figures match the 15 files that import the candidate collector,
`garns.frontend.module_collector`, at module or method level, counting each
`def test…` once: 202. The listing has 238 methods in 19 files:
- those 15 files: 179 methods run the route (70 Covered, 89 Carried over, 14 Routes
  disagree, 6 internals) and 23 are Kept;
- 3 files import a candidate-route module but not the collector, 30 methods:
  `test_module_structures` (13, internals), `test_instantiation_context` (7, internals)
  and `test_value_evaluator` (10, Kept);
- `test_concepts_validity` runs the route through `test_constant_arguments`, 6 methods
  (2 Covered, 4 Kept).

The capture counted test IDs. `test_static_path_admission` runs its six shared methods
under a Python-engine and a native-engine class, so its 7 methods are 13 test IDs; the
native class runs only where the `_garns_native` wheel is installed, and it ran in the
capture. The capture's 180 IDs are the 175 methods classed Covered, Carried over or
Routes disagree, with the five shared Covered methods counted twice (77 + 89 + 14). The
26 internals methods are the 25 that Gate 0 Consistency P3-3 named (13, 7 and five in
`test_module_freezing`) and
`test_module_collector.test_rejects_nonpositioned_input_instead_of_inventing_locations`,
which gives the collector a document with no source. Retired with the candidate route:
201 methods (206 test IDs); kept: 37 methods (38 test IDs).

**Since the baseline.** `239197f` (P0-1 rule 5) made the reference report the type cycle
that `test_alias_cycle_and_forward_component_dependency_are_distinguished` carries over,
and the fixture now marks that case as agreeing. At `521a8b0` 90 methods are carried
over and 13 disagree, with 15 disagreeing programs.

**For Phase 7.** `test_value_evaluator` imports only `SubstitutionFailure` and
`SubstitutionFailureKind` from `creation_arguments`, and so does the promoted route (for
example `garns/frontend/resolver.py` line 113 and `templates.py` line 309 at `521a8b0`);
`creation_arguments` imports `module_structures`, which imports `scope_class` and
`module_policies`. Those types have to move before Phase 7 removes the candidate-route
modules.

**G6AU inventory verification, 1 November 2026.** An AST check independently matches
all 238 listed method names against the 19 current source files: 18 direct candidate
imports plus the helper-using validity file. The 15 collector-import files contain
202 methods; local unittest inheritance yields 244 IDs (the static-path file is seven
methods and 13 IDs). All 19 files are byte-identical to both `2382018` and `521a8b0`.
Fixture origins independently reproduce the baseline's 89 carried/14 disagreeing
methods and the later 90/13 split. Covered/Kept/Internals classifications were counted
from the listing, not semantically re-executed. Reproduce with
`python3 target/g6au-gate0/integration/python/check_inventory.py .`.
The script SHA-256 is `a773489d5de0c6bfa44a5c8fc0d778a6ea78fcfb5aecb7f4d0164ecd2904adbb`;
`inventory-ast-check.json` beside it is
`91435f7b10d76eb7a08855a279eb8c62d8dc21105d837ad006af2679679b74f5`.

## 6. Baseline

Recorded at lane commit `2382018` (Python 3.13.5 in the lane `.venv`, Lark 1.3.1,
native parser wheel `garns_native_parser 0.1.0`, Windows 11):

| Recording | Calls | Determinism |
|---|---|---|
| Unit suite (783 tests, 0 failures, 1 skip) | 2,285: `promoted`, `analysis`, `graph`, `candidate` | two runs identical, 0 differences |
| Corpus (13 public example applications, all `ok`) | 52: `promoted`, `analysis`, `graph` | two runs identical, 0 differences |

The recordings are not committed: they are generated output, and the frozen Python
frontend reproduces them exactly. Re-record with
`python tools/report_harness.py record OUT unit` and
`python tools/report_harness.py record-corpus OUT` at this commit. A full unit recording
takes about 4 minutes; the corpus takes about 12, most of it walking the resolved
graphs.

One more harness defect was fixed while recording: integers over 4,300 decimal digits
(used by the exact large-integer template tests) could not be serialized as decimal
JSON. They are now recorded in hex.

### Corrected-harness baseline recovered for G6AU, 1 November 2026

G0-3/G0-4 changed the digest contract, so the original recordings above are historical.
The corrected baseline was recorded twice at `23820183bd1a84035db57065aef75defcb6ac56b`
with the revised `tools/report_harness.py` overlaid (SHA-256
`2b8354ca4bef8663420dae26e00bb03c79d14d214bed3f21b7ce7107ca508d66`).
The scratch-only native extension was built from that baseline; native parsing was
forced with `GARNS_PARSER_ENGINE=native`, and the scratch extension directory was first
on `PYTHONPATH`. The reference lane's installed wheel was not replaced.

Baseline extension SHA-256:
`b6ffe3ef284b1f4c330f9d3d3499e1c977a7d125e4649383ba4fda62ca8784ac`.
Grammar fingerprint: `276b1878665ab5403dda7248695ede38373a5e0b221051cff61bc3ff59457978`;
API 2, table format 1, generator Lark 1.3.1. Host Windows 11, Python 3.13.5, Lark 1.3.1.
Commands: `python tools/report_harness.py record OUT.jsonl unit` and
`python tools/report_harness.py record-corpus OUT.jsonl`, each twice, followed by
`python tools/report_harness.py compare FIRST.jsonl SECOND.jsonl`.
The original baseline source path was `D:\projects\limbo\garns-g0rem-harness-base2`;
its recordings were under `D:\projects\limbo\garns-g0rem-harness-scratch\baseline-2382018-root`.
Both repeat comparisons have zero differences. Unit: 783 tests, 2,285 calls, 0 failures,
0 errors; corpus: 13 applications, 52 calls, all `ok`. The recordings contain all 783
unit outcomes as `ok`; this is distinct from the historical one-skip capture above.

Calls per unit route: promoted 1,313; analysis 230; graph 38; candidate 704.
Calls per corpus route: promoted 13; analysis 26; graph 13.
The sorted `(test, index, route, hash)` list digest is the call digest below.
It is SHA-256 over UTF-8 `json.dumps(rows, separators=(',', ':'))`; raised calls
without a result use null for `hash`, so this digest does not replace the full raw
exception comparison. `target/g6au-gate0/integration/recording_digests.py` reproduces
the calculation (SHA-256 `807cfceb935ebf9eeb5dca2c2afdb936e6f04ed53129c2dffac37ee4465b6249`).
All four baseline file/call digests and route/outcome counts were independently
recomputed in G6AU and matched. Raw unit
file digests differ because diagnostic preview strings retain temporary-directory
names; canonical result hashes and the full comparison are identical. The previews
are not the raw exception fields discussed in the current Gate 0 checkpoint. Raw files, metadata and compare logs are under
`target/g6au-gate0/harness/recovered-baseline/`.

| Recording | Calls | Raw file SHA-256 | Sorted call-list SHA-256 |
|---|---:|---|---|
| unit-1.jsonl | 2285 | `4068435491b7c78ddeeee307368173c7b5cc1153bd85fa23ff0a98a05df4828d` | `f5a1e41e5b545c012ae1200e7c7f41ea4d2d9166686409df5fe85386f21d7f2d` |
| unit-2.jsonl | 2285 | `fe6e6e48a956622aba17c11fcd31212ccb1cd7dcbc0800636c273b4a20dff538` | `f5a1e41e5b545c012ae1200e7c7f41ea4d2d9166686409df5fe85386f21d7f2d` |
| corpus-1.jsonl | 52 | `0c742cf451a721c23c5224e6893b2ddf5bbc1a86f98780a8f509e38f455d5158` | `2af12b5224e44d0f050bc6a80711eb5ad2024a07d1dc7c1103cb4ce51de52685` |
| corpus-2.jsonl | 52 | `0c742cf451a721c23c5224e6893b2ddf5bbc1a86f98780a8f509e38f455d5158` | `2af12b5224e44d0f050bc6a80711eb5ad2024a07d1dc7c1103cb4ce51de52685` |

The complete retained baseline tree/extension/evidence was backed up before candidate
overlay at the same source path, because truncated raw exception messages are
path-sensitive. Backup manifest SHA-256:
`142efc4bad93a8860a6d7d0e0fbdf8d28643b63f0eaf859558103c9bc2ebeb55`.
The final candidate captures and all baseline differences are reported in the current
Gate 0 checkpoint. A stable repeat is required but does not authorize an unexplained
baseline difference.

### Completed G6AU candidate captures, 1 November 2026

The frozen object is identified by the current Gate 0 checkpoint. Both final native-
forced unit runs pass 805 tests (no failures, errors or skips), with 2,395 calls each:
promoted 1,360; analysis 272; graph 59; candidate 704. Their canonical call-list digests
agree, but 21 raw GraphError exception strings retain different temporary-directory
names, so exact repeatability has **not** passed. Every result/field hash matches; the
21 exceptions have null result hashes and are compared separately. The unchanged
harness's truncation-before-normalization behavior is an open instrument finding.

The raw unit baseline comparison contains the two listed P0-1 cycle cases and four
PostgreSQL graph/analysis calls caused by CRLF baseline fixtures versus LF candidate
fixtures. Focused candidate replays with the preserved baseline bytes reproduce all
four baseline hashes exactly; both controls pass 15 tests and record 34 calls. No
span normalization or new semantic exception was added.

Two final corpus captures use the exact baseline bytes for all 201 corpus `.garns`
inputs through a read-only loader/parser provider, retaining the fixed original report
paths and frozen candidate code/extension. Each run has 349 loader reads and 349 parser
reads, all recorded. Both runs pass all 13 applications and record 52 calls (promoted
13, analysis 26, graph 13); raw files are byte-identical and the repeat comparison has
zero differences. Ten baseline analysis-call differences remain; their fields and
prior-record provenance are enumerated in the Gate 0 checkpoint and the harness packet.
No comparison failure has been converted into an allowlist entry. The interrupted
unequal-input LF corpus attempt is not counted as successful evidence.

| Recording under `target/g6au-gate0/harness/` | Calls | Raw file SHA-256 | Sorted call-list SHA-256 |
|---|---:|---|---|
| candidate-unit-1.jsonl | 2395 | `b7018ad7aca071de4510c26460199fc826d9f4a4357e42c5daae5502edf8b90c` | `ec3f7efd13de084023921bcdb31ae2c037d7a37e7e77d8c79a89183d55a88e30` |
| candidate-unit-2.jsonl | 2395 | `1ab5cc69e1e58a181ee2b28ea0e31fa0aaa23f75bc2ff07aad47869a00712e7f` | `ec3f7efd13de084023921bcdb31ae2c037d7a37e7e77d8c79a89183d55a88e30` |
| equal-input-corpus-1.jsonl | 52 | `d67b3302404364d44d0dde07e148fd7c7a0b8cbd4aa65ca465d31e42790320d2` | `01a6f59193a5d78af05f403abc7d8b7759d15a390585399307fda4417e877733` |
| equal-input-corpus-2.jsonl | 52 | `d67b3302404364d44d0dde07e148fd7c7a0b8cbd4aa65ca465d31e42790320d2` | `01a6f59193a5d78af05f403abc7d8b7759d15a390585399307fda4417e877733` |

All four candidate file/call digests and route/outcome counts were independently
recomputed using `recording_digests.py`. The full harness evidence manifest identifies
67 files (9,454,631 bytes), SHA-256
`3a2b8d1f4f68273e879e7f87d0c27752c40f929b6d6630f81ae3e8d0fa27c68e`.
`harness-summary.json` has SHA-256
`c3788753b7226dba50f4eef05a6271be97d169d55601c4fc75ccdd412834117d`.
Post-recording verification matched all 882 frozen source hashes and the release
extension. These are completed captures with explicit unresolved comparison findings,
not Gate 0 acceptance.

## 7. Freeze

From commit `e3a3472` there are no new features in the Python frontend; the baseline is
at `2382018`. Restated 1 November 2026 as paths, allowed change classes and a record of
every change since (Gate 0 remediation, D-7 (a); Gate 0 Safety P3-2 and Consistency
P3-6). The first statement limited changes "to the Phase 0 items above and to fixes
needed for the reference", and named neither Phase 1's grammar change nor its effect on
the Python frontend.

**Frozen paths:** the supported frontend as FRONTEND_STRUCTURE.md assigns it (its lines
3 and 103-121), without `backends/`, which that table calls separate:
- syntax: `garns/grammar.lark` and `garns/parser.py`, with the native parser and the CST
  views behind that row, `garns/native_parser.py` and `garns/cst.py`;
- `garns/frontend/`, every module (the table's named modules and its "other frontend
  modules");
- `garns/values/evaluator.py`;
- `garns/validator.py`.

**Allowed change classes:**
1. R8 fixes (section 1);
2. the listed report canonicalization (section 3); `e3a3472` itself made its frontend
   part, `resolutions` in `garns/frontend/resolver.py`;
3. Phase 1's D1 grammar and CST roles, with fail-closed handling in the Python frontend:
   the plan's Phase 1 applies the D1 grammar to `grammar.lark` and adds the CST roles
   `pack_parameter`, `pack_expansion` and `pack_index` and empty `bracket_arguments`, an
   exception to the freeze that the first statement omitted;
4. reference fixes the operator decided (P0-1, section 5);
5. Gate 0 corrections authorized by D-7 (a).

**Every change to the frozen paths since the freeze**, as listed by:

```
git log --oneline e3a3472..8c7585f -- garns/grammar.lark garns/parser.py garns/native_parser.py garns/cst.py garns/frontend garns/values/evaluator.py garns/validator.py
239197f Report declared-type cycles as E_ALIAS_CYCLE (P0-1 rule 5)
3e7dbbe Variadic pack grammar (D1): pack formals, expansion, pack indexing, empty brackets
```

The same two commits are the only ones since `e3a3472` that touch `garns/` at all.

| Commit | Date | Frozen paths changed | Class |
|---|---|---|---|
| `3e7dbbe` | 31 October 2026 | `garns/grammar.lark`, `garns/cst.py` | 3: the D1 grammar, and `pack_index` steps in `cst.reference_spine`. It had no fail-closed handling until the Gate 0 correction below |
| `239197f` | 31 October 2026 | `garns/frontend/semantics.py`, `garns/frontend/templates.py` | 4: P0-1 rule 5, declared-type cycles reported as `E_ALIAS_CYCLE` |
| Gate 0 remediation, round 1 (uncommitted G6AU overlay on `8c7585f`; manifest in the current Gate 0 checkpoint) | 1 November 2026 | `garns/frontend/templates.py`, `garns/frontend/representations.py`, `garns/frontend/resolver.py`, `garns/frontend/analysis.py`, `garns/frontend/semantics.py`; the shared D1 check is in `resolver.py` | 5, with 1 and 3: the chain guards of `templates.canonical` and `representations.domain` (G0-2), and the fail-closed D1 check with a default branch in the expression step loop (G0-5) |

**Check** (a checklist item at every gate rather than a unit test, because it reads git
history, which the unit suite does not assume): the command above, run with the
revision in place of `8c7585f`, lists no commit that is missing from this table.

**Interim behavior of the Python frontend on pack syntax.** The grammar is shared, so
from `3e7dbbe` the Python frontend parses D1 syntax it does not implement. Until the
Gate 0 correction it misread that syntax silently: a pack formal was dropped, because
formals are collected only as `template_parameter` nodes, and a `pack_index` step fell
through the expression step loop (Gate 0 Safety P2-4, Consistency P3-6). Since the
correction (G0-5), `check`, `analyze`, `from_documents` and `resolve_garns` report
`E_UNSUPPORTED_REFERENCE_CONTEXT` once at every `pack_parameter`, `pack_expansion` and
`pack_index` node, at that node and naming the role, and the step loop reports the same
code for any step kind it does not handle. Empty brackets (`F[]`) are not one of these
roles: the frontend treats them as an application with no arguments. This holds until
Phase 7, when the entry points use the Rust resolver. Plan open decision 4 refers here.
The forced-native `test_pack_syntax.py` suite passes all five tests with no skips,
including `test_python_frontend_rejects_every_pack_role` checking `check`, `analyze`
and `resolve_garns` at each role's line and column. Component evidence:
`target/g6au-gate0/integration/python/pack-native.stderr.txt`, SHA-256
`b876eab31179589183fbe58b9044ca0d4208ed938dcac38cf10d40beaa3db03f`.
This run used the named Python overlay and the existing parser; the final combined
candidate uses its newly built extension for the separately filed harness captures.

## 8. Findings that support the plan

- **Python identity is expensive.** `Ref.identity()` is recursive and uncached, and it
  explodes on nested and shared structure. The Rust design's interned identities (R1)
  address exactly this.
- **An existing hang:** runaway inheritance growth (`C[T] inherits C[list[T]]`) never
  finishes in Python.
- **An existing silent acceptance:** the promoted route accepts `type X = Y`,
  `type Y = X`.
