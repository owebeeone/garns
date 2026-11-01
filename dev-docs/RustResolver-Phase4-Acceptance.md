# Rust resolver Phase 4 acceptance ledger

Status: **FROZEN at Checkpoint 1, 1 November 2026, 05:21 AEDT** (operator decision in RustResolver-DecisionRequests.md; drafted in Stage 0). This ledger holds Phase 4 and the Later phases section; the Phase 3 ledger holds Gate A. G6AU D-26 adds the separately counted P4-047 and L-054 below, without changing the frozen counts. Row totals freeze at Checkpoint 1, when the operator accepts or amends owning phases and closing stages. Rows are append-only; every state change is a dated history line with evidence and authority. Owning-phase defaults follow revision 2, Stage 0 step 6; departures are stated per row.

## Totals

| Phase 4 | Rows |
|---|---|
| All | 46 |
| State: passed | 2 |
| State: failing | 2 |
| State: unimplemented | 8 |
| State: unverified | 33 |
| State: blocked | 1 |
| Closing stage later | 46 |

| Later phases | Rows |
|---|---|
| All | 53 |
| State: passed | 5 |
| State: failing | 4 |
| State: unimplemented | 19 |
| State: unverified | 20 |
| State: blocked | 5 |
| Closing stage later | 53 |

## Phase 4 rows

### P4-001: Concept-path budget diagnostic keeps E_CONCEPT_LIMIT, positioned, naming limit and option

- **Source:** RustResolver-ImplementationPlan-DRAFT.md 107-108. **Rule:** R4. **Owning phase:** 4. **Closing stage:** later.
- **Shape:** concept C[value N:Integer] = evaluate(C[N+1]) at a small limit. **Expected:** E_CONCEPT_LIMIT at the concept recursion site; message names limit and option. **Pending:** none.
- **Tests:** tests/test_concepts_boundaries.py::ConceptBoundariesTests::test_b8_cycles_limits_and_unsupported_operations_never_fallback - Python reference at depth 32.
- **State:** unverified. Code set at native/resolver/src/templates/conditions.rs:262-264; no Rust test reaches it (only listed as non-rejecting in native/resolver/tests/substitution.rs:161-178)
- **Closure:** Phase 4 direct test of code, position and message
- **History:** 2026-11-01 03:40 AEDT created as unverified (Stage 0 draft).

### P4-002: Concept recursion cycle detected by instance identity; distinct bindings still recurse

- **Source:** RustResolver-ImplementationPlan-DRAFT.md 116. **Rule:** R4. **Owning phase:** 4. **Closing stage:** later.
- **Shape:** concept Loop[value N:Integer] = evaluate(Loop[N]); Countdown[N] = evaluate(Countdown[N - 1]) with Countdown[0] specialized. **Expected:** Loop[1] is E_CONCEPT_CYCLE and a later query resolves; Countdown[8] resolves. **Pending:** none.
- **Tests:** native/resolver/tests/template_sources.rs::concepts_evaluate_specializations_defaults_and_recursive_value_arguments - asserts both outcomes.
- **State:** passed. native/resolver/tests/template_sources.rs:222-243 asserts E_CONCEPT_CYCLE, a clean later query and Countdown[8]; normal suite
- **Closure:** already passing; Phase 4 ledger confirms
- **History:** 2026-11-01 03:40 AEDT created as passed (Stage 0 draft).

### P4-003: pack_length in a family guard and a local guard

- **Source:** dev-docs/VariadicTemplates-ImplementationPlan-DRAFT.md 734; D5 252-253. **Rule:** D5 (252-253); Phase 4 conditions. **Owning phase:** 4. **Closing stage:** later.
- **Shape:** module G[...Xs] requires all evaluate(pack_length[Xs...] > 0); module L[...Xs] requires evaluate(pack_length[Xs...] > 0); direct and via a candidate probe. **Expected:** nonempty admitted; G[] E_TEMPLATE_REQUIREMENT (family requirement) and L[] E_TEMPLATE_REQUIREMENT at the application; nonviable inside a probe when caused by the substituted pack. **Pending:** a pending pack keeps the guard pending until bound, then evaluated.
- **Tests:** native/resolver/tests/data/templates/nested_probes.garns:builtin_length_nonempty (local guard via probe, admitted); native/resolver/tests/data/templates/nested_probes.garns:builtin_length_empty (local guard via probe, nonviable); native/resolver/tests/probe_sources.rs::nested_support_guards_cannot_borrow_an_unused_outer_argument (line 254, Need[] hard); native/resolver/tests/packs.rs::valid_pack_uses_are_accepted (declaration only, line 35).
- **State:** unverified. No requires all case and no direct application in the suite; scratch: G[] 'family requirement is false' 3:64, L[] 'template requirement is false' 3:119
- **Closure:** Phase 4 test for both guards, direct and through a probe, with pending recheck
- **History:** 2026-11-01 03:40 AEDT created as unverified (Stage 0 draft).

### P4-004: D5 index failures inside guards, requires all and concept clauses during substitution

- **Source:** dev-docs/VariadicTemplates-ImplementationPlan-DRAFT.md 742-743 (guard and concept contexts); D5 256-258. **Rule:** D5 (256-258); P0-1 rule 1; Phase 4 conditions and concepts. **Owning phase:** 4. **Closing stage:** later.
- **Shape:** module Need[...Xs] requires supports(Xs...[0].Key) reached via a candidate supports(Need[Ys...]); requires all and concept variants; and/or/not compositions. **Expected:** dependent failures make the enclosing candidate nonviable and closed ones stay hard, for every guard kind, concept clause and composition. **Pending:** pending pack or index keeps the condition pending until bound.
- **Tests:** native/resolver/tests/data/templates/nested_probes.garns:first_empty (local guard via probe); native/resolver/tests/data/templates/nested_probes.garns:selected_far (local guard via probe); native/resolver/tests/probe_sources.rs::nested_support_guards_cannot_borrow_an_unused_outer_argument (lines 245-252, 257-260).
- **State:** unverified. Local guards through supports probes covered; requires all, concept clauses and Boolean compositions with D5 indices not covered
- **Closure:** Phase 4 matrix test across guard kinds, concept clauses and compositions
- **History:** 2026-11-01 03:40 AEDT created as unverified (Stage 0 draft).

### P4-005: H6 requires clause: first, last and chained index

- **Source:** dev-docs/VariadicTemplates-ImplementationPlan-DRAFT.md 747-749; H6 515-517. **Rule:** H6 rules 1, 5; Phase 4 conditions. **Owning phase:** 4. **Closing stage:** later.
- **Shape:** Read as a specialization's own requires: supports(M.values[2]), supports([[M.offset], [1, 2]][0][0]), evaluate(Items[1] > 0). **Expected:** probe or evaluation succeeds on the selected element; candidate selected. **Pending:** none.
- **Tests:** native/resolver/tests/data/templates/index_probes.garns:fixed_long (last index, supports); native/resolver/tests/data/templates/index_probes.garns:literal (first index); native/resolver/tests/data/templates/index_probes.garns:matrix (chained); native/resolver/tests/data/templates/index_probes.garns:indexed (index from M); native/resolver/tests/data/templates/alias_probes.garns:indexed_alias (indexed alias in supports).
- **State:** unverified. supports mode covered by goldens; evaluate mode in a candidate requires not in the suite (scratch: L[[0, 5]] selected)
- **Closure:** Phase 4 test adding evaluate mode
- **History:** 2026-11-01 03:40 AEDT created as unverified (Stage 0 draft).

### P4-006: H6 requires clause: closed index errors are hard

- **Source:** dev-docs/VariadicTemplates-ImplementationPlan-DRAFT.md 750-752; H6 529-536. **Rule:** H6 rules 2-4, 7; Phase 4. **Owning phase:** 4. **Closing stage:** later.
- **Shape:** requires supports(M.values[-1]), M.values[true], M.values[], M.values[0, 1], [M.enabled][2]; requires evaluate([1][5] > 0). **Expected:** E_CONSTANT_INVALID_VALUE, E_INDEX_TYPE, E_INDEX_EMPTY, E_ARITY; hard, at the index. **Pending:** none.
- **Tests:** native/resolver/tests/probe_sources.rs::constant_index_failures_use_index_type_and_length_evidence (codes, supports mode).
- **State:** unverified. Codes asserted, positions not; the non-Integer case uses a Boolean, not Text; evaluate mode only in scratch (hard, 4:73)
- **Closure:** Phase 4 test: Text index, positions, evaluate mode
- **History:** 2026-11-01 03:40 AEDT created as unverified (Stage 0 draft).

### P4-007: H6 requires clause: dependent index error during candidate checking is nonviable

- **Source:** dev-docs/VariadicTemplates-ImplementationPlan-DRAFT.md 750-752; H6 542-544. **Rule:** H6 rule 7; P0-1 rule 1; Phase 4. **Owning phase:** 4. **Closing stage:** later.
- **Shape:** specialize[value Items:list[Integer]] L[Items] requires evaluate(Items[1] > 0) with L[[0]]; supports(M.values[2]) with a two-element M. **Expected:** candidate rejected, primary selected, in both modes. **Pending:** none.
- **Tests:** native/resolver/tests/data/templates/index_probes.garns:fixed_short (supports, nonviable); native/resolver/tests/data/templates/index_probes.garns:indexed_far (supports, nonviable); native/resolver/tests/data/templates/index_probes.garns:forwarded_far (alias template, nonviable).
- **State:** failing. Scratch at c46fa30: evaluate mode gives hard E_CONSTANT_INVALID_VALUE 2:78 (condition errors propagate: conditions.rs:129-140, specializations.rs:673-677); reference rejects via clauses() and resolver.error (garns/frontend/concepts.py:191-196, garns/frontend/resolver.py:110-115). supports mode nonviable per goldens
- **Closure:** Route evaluate-mode failures through can_reject; Phase 4 tests for both modes
- **History:** 2026-11-01 03:40 AEDT created as failing (Stage 0 draft).
- **History:** 2026-11-01, G6AU continuation approval: D-20 retains this evaluate-failure class and its causal rule; slice 2 must not pin the current erroneous hard result as accepted. No state change.


### P4-008: H6 requires clause: pending list and index stay pending, then resolve

- **Source:** dev-docs/VariadicTemplates-ImplementationPlan-DRAFT.md 753; H6 539-541. **Rule:** H6 rule 6; Phase 4. **Owning phase:** 4. **Closing stage:** later.
- **Shape:** module Open[value xs:list[Integer]] { R = L[xs].R } where L's candidate requires evaluate(xs[1] > 0). **Expected:** selection deferred while xs is pending; the right candidate after binding. **Pending:** deferred selection, rechecked when concrete.
- **Tests:** none yet.
- **State:** unverified. Dependent applications return the primary without checking candidates (specializations.rs:598-600); no test
- **Closure:** Phase 4 test
- **History:** 2026-11-01 03:40 AEDT created as unverified (Stage 0 draft).

### P4-009: H6 requires clause: element type checked against an expected type

- **Source:** dev-docs/VariadicTemplates-ImplementationPlan-DRAFT.md 754-755; H6 537-538. **Rule:** H6 rule 5; Phase 4. **Owning phase:** 4. **Closing stage:** later.
- **Shape:** requires evaluate(Items[0]) with Items:list[Integer]; requires supports(F[Names.values[0]]) with F[value N:Integer]. **Expected:** E_CONSTANT_OPERAND_TYPE; hard when closed, nonviable when caused by the substituted argument. **Pending:** none.
- **Tests:** native/resolver/tests/probe_sources.rs::constant_index_failures_use_index_type_and_length_evidence ([M.enabled, 1][1] + "x": operand typing, not an expected type).
- **State:** unverified. No expected-type case with an index
- **Closure:** Phase 4 test
- **History:** 2026-11-01 03:40 AEDT created as unverified (Stage 0 draft).

### P4-010: H6 requires clause: a string receiver is rejected

- **Source:** dev-docs/VariadicTemplates-ImplementationPlan-DRAFT.md 757; H6 529-530. **Rule:** H6 rule 1; Phase 4. **Owning phase:** 4. **Closing stage:** later.
- **Shape:** requires supports(M.text[0]) with M.text = "ab". **Expected:** positioned rejection (code to confirm; use path gives E_CONSTANT_OPERAND_TYPE). **Pending:** none.
- **Tests:** native/resolver/tests/probe_sources.rs::constant_index_failures_use_index_type_and_length_evidence (3[M.Missing]: Integer receiver).
- **State:** unverified. Receiver checks at index_uses.rs:75-99 and constants.rs:268-274; no string case
- **Closure:** Phase 4 test
- **History:** 2026-11-01 03:40 AEDT created as unverified (Stage 0 draft).

### P4-011: H6 guard: first, last and chained index

- **Source:** dev-docs/VariadicTemplates-ImplementationPlan-DRAFT.md 747-749; H6 515-517. **Rule:** H6 rules 1, 5; Phase 4. **Owning phase:** 4. **Closing stage:** later.
- **Shape:** Read as a primary's requires / requires all: module G[value Items:list[Integer]] requires evaluate(Items[1] > 0); requires all variant; chained M[1][0]. **Expected:** true admits; false gives E_TEMPLATE_REQUIREMENT at the application. **Pending:** none.
- **Tests:** native/resolver/tests/data/templates/nested_probes.garns:list_positive (first index, evaluate guard via probe); native/resolver/tests/data/templates/nested_probes.garns:list_negative (false guard); native/resolver/tests/data/templates/nested_probes.garns:index_valid (supports guard, last index); native/resolver/tests/probe_sources.rs::nested_support_guard_proofs_reuse_prior_results_with_linear_work (shape 4, work).
- **State:** unverified. Chained and requires all not covered; scratch: G[[0, 5]] admitted, G[[0, -5]] E_TEMPLATE_REQUIREMENT, requires all variant admitted
- **Closure:** Phase 4 test
- **History:** 2026-11-01 03:40 AEDT created as unverified (Stage 0 draft).

### P4-012: H6 guard: index errors at an explicit application are hard

- **Source:** dev-docs/VariadicTemplates-ImplementationPlan-DRAFT.md 750-752; H6 529-536. **Rule:** H6 rules 2-4, 7; Phase 4. **Owning phase:** 4. **Closing stage:** later.
- **Shape:** G[[0]] with requires evaluate(Items[1] > 0); requires all variant; Text index, xs[], xs[0, 1]. **Expected:** E_CONSTANT_INVALID_VALUE, E_INDEX_TYPE, E_INDEX_EMPTY, E_ARITY; hard. **Pending:** none.
- **Tests:** none yet.
- **State:** unverified. No test; scratch: G[[0]] and the requires all variant hard E_CONSTANT_INVALID_VALUE
- **Closure:** Phase 4 test
- **History:** 2026-11-01 03:40 AEDT created as unverified (Stage 0 draft).

### P4-013: H6 guard: dependent index error under immediate substitution is nonviable

- **Source:** dev-docs/VariadicTemplates-ImplementationPlan-DRAFT.md 750-752; H6 542-544. **Rule:** H6 rule 7; P0-1 rule 1; Phase 4. **Owning phase:** 4. **Closing stage:** later.
- **Shape:** module Need[value Items:list[Integer], value I:Integer] requires evaluate(Items[I] > 0) reached via a candidate's supports(Need[Items, I]). **Expected:** candidate rejected for out-of-range, negative or Text-typed index; xs[] and xs[0, 1] stay hard. **Pending:** none.
- **Tests:** native/resolver/tests/data/templates/nested_probes.garns:list_empty (nonviable, out of range); native/resolver/tests/data/templates/nested_probes.garns:index_far (nonviable, out of range); native/resolver/tests/data/templates/nested_probes.garns:index_wrong_type (nonviable, Boolean index).
- **State:** unverified. Out-of-range and Boolean index covered; negative only in scratch (nonviable); Text index not covered
- **Closure:** Phase 4 test
- **History:** 2026-11-01 03:40 AEDT created as unverified (Stage 0 draft).

### P4-014: H6 guard: pending list and index stay pending, then resolve

- **Source:** dev-docs/VariadicTemplates-ImplementationPlan-DRAFT.md 753; H6 539-541. **Rule:** H6 rule 6; Phase 4. **Owning phase:** 4. **Closing stage:** later.
- **Shape:** module Open[value xs:list[Integer]] { R = G[xs].R } with G's requires evaluate(xs[1] > 0). **Expected:** guard pending (requirement retained) until xs binds; then admitted or E_TEMPLATE_REQUIREMENT. **Pending:** pending requirement retained and rechecked when bound.
- **Tests:** none yet.
- **State:** unverified. Scratch: Open.R = 1 without evaluating the guard (dependent terms return the primary, specializations.rs:598-600); nothing records the pending requirement, unlike the reference obligation (garns/frontend/concepts.py:205-211)
- **Closure:** Phase 4 test and a decision on pending-guard representation
- **History:** 2026-11-01 03:40 AEDT created as unverified (Stage 0 draft).

### P4-015: H6 guard: element type checked against an expected type

- **Source:** dev-docs/VariadicTemplates-ImplementationPlan-DRAFT.md 754-755; H6 537-538. **Rule:** H6 rule 5; Phase 4. **Owning phase:** 4. **Closing stage:** later.
- **Shape:** module G[value Items:list[Integer]] requires evaluate(Items[0]). **Expected:** E_CONSTANT_OPERAND_TYPE (Boolean expected). **Pending:** none.
- **Tests:** none yet.
- **State:** unverified. No test
- **Closure:** Phase 4 test
- **History:** 2026-11-01 03:40 AEDT created as unverified (Stage 0 draft).

### P4-016: H6 guard: a string receiver is rejected

- **Source:** dev-docs/VariadicTemplates-ImplementationPlan-DRAFT.md 757; H6 529-530. **Rule:** H6 rule 1; Phase 4. **Owning phase:** 4. **Closing stage:** later.
- **Shape:** module G[value S:Text] requires evaluate(S[0] == "a"). **Expected:** positioned rejection (code to confirm). **Pending:** none.
- **Tests:** none yet.
- **State:** unverified. No test
- **Closure:** Phase 4 test
- **History:** 2026-11-01 03:40 AEDT created as unverified (Stage 0 draft).

### P4-017: H6 concept clause: first, last and chained index

- **Source:** dev-docs/VariadicTemplates-ImplementationPlan-DRAFT.md 747-749; H6 515-517. **Rule:** H6 rules 1, 5; Phase 4. **Owning phase:** 4. **Closing stage:** later.
- **Shape:** concept Pos[value Items:list[Integer]] = evaluate(Items[0] > 0); Last uses Items[1]; Chain[value M:list[list[Integer]]] uses M[1][0]. **Expected:** Pos[[1, 2]] true, Pos[[-1]] false, Last[[0, 5]] true, Chain[[[0], [3]]] true. **Pending:** none.
- **Tests:** none yet.
- **State:** unverified. No test; scratch gave true, false, true, true
- **Closure:** Phase 4 test
- **History:** 2026-11-01 03:40 AEDT created as unverified (Stage 0 draft).

### P4-018: H6 concept clause: index errors at an explicit application are hard

- **Source:** dev-docs/VariadicTemplates-ImplementationPlan-DRAFT.md 750-752; H6 529-536. **Rule:** H6 rules 2-4, 7; Phase 4. **Owning phase:** 4. **Closing stage:** later.
- **Shape:** Pos[[]]; a concept using Items["a"]; one using Items[0, 1]; one using Items[]; Last[[1]]. **Expected:** E_CONSTANT_INVALID_VALUE, E_INDEX_TYPE, E_ARITY, E_INDEX_EMPTY; hard. **Pending:** none.
- **Tests:** none yet.
- **State:** unverified. No test; scratch hard E_CONSTANT_INVALID_VALUE, E_INDEX_TYPE, E_ARITY (E_INDEX_EMPTY not tried)
- **Closure:** Phase 4 test
- **History:** 2026-11-01 03:40 AEDT created as unverified (Stage 0 draft).

### P4-019: H6 concept clause: dependent index error under immediate substitution is nonviable

- **Source:** dev-docs/VariadicTemplates-ImplementationPlan-DRAFT.md 750-752; H6 542-544. **Rule:** H6 rule 7; P0-1 rule 1; Phase 4. **Owning phase:** 4. **Closing stage:** later.
- **Shape:** concept Pos[value Items:list[Integer]] = evaluate(Items[1] > 0); specialize[value Items:list[Integer]] L[Items] requires evaluate(Pos[Items]); L[[0]]. **Expected:** candidate rejected, primary selected. **Pending:** none.
- **Tests:** none yet.
- **State:** failing. Scratch at c46fa30: hard E_CONSTANT_INVALID_VALUE 1:56 for evaluate(Pos[Items]) and for supports(Pos[Items]) and evaluate(Pos[Items]) (conditions.rs:129-140, 267-274; specializations.rs:673-677)
- **Closure:** Phase 4 fix and test
- **History:** 2026-11-01 03:40 AEDT created as failing (Stage 0 draft).

### P4-020: H6 concept clause: pending list and index stay pending, then resolve

- **Source:** dev-docs/VariadicTemplates-ImplementationPlan-DRAFT.md 753; H6 539-541. **Rule:** H6 rule 6; Phase 4. **Owning phase:** 4. **Closing stage:** later.
- **Shape:** module Open[value xs:list[Integer]] { V = Pos[xs] }; Open.V; Open[[1]].V. **Expected:** Open.V pending; Open[[1]].V true. **Pending:** pending concept value rechecked when bound.
- **Tests:** none yet.
- **State:** unverified. concept_value defers a pending condition (conditions.rs:271-274); no test
- **Closure:** Phase 4 test
- **History:** 2026-11-01 03:40 AEDT created as unverified (Stage 0 draft).

### P4-021: H6 concept clause: element type checked against an expected type

- **Source:** dev-docs/VariadicTemplates-ImplementationPlan-DRAFT.md 754-755; H6 537-538. **Rule:** H6 rule 5; Phase 4. **Owning phase:** 4. **Closing stage:** later.
- **Shape:** concept C[value Items:list[Integer]] = evaluate(Items[0]). **Expected:** E_CONSTANT_OPERAND_TYPE (Boolean expected). **Pending:** none.
- **Tests:** none yet.
- **State:** unverified. No test
- **Closure:** Phase 4 test
- **History:** 2026-11-01 03:40 AEDT created as unverified (Stage 0 draft).

### P4-022: H6 concept clause: a string receiver is rejected

- **Source:** dev-docs/VariadicTemplates-ImplementationPlan-DRAFT.md 757; H6 529-530. **Rule:** H6 rule 1; Phase 4. **Owning phase:** 4. **Closing stage:** later.
- **Shape:** concept C[value S:Text] = evaluate(S[0] == "a"). **Expected:** positioned rejection (code to confirm). **Pending:** none.
- **Tests:** none yet.
- **State:** unverified. No test
- **Closure:** Phase 4 test
- **History:** 2026-11-01 03:40 AEDT created as unverified (Stage 0 draft).

### P4-023: A supplied family's failing requires clause is still reported when the body's application is selected.

- **Source:** dev-docs/VariadicTemplates-ImplementationPlan-DRAFT.md 782; H2 422-424; section 8 853-854. **Rule:** H2 422-424; section 8. **Owning phase:** 4. **Closing stage:** later.
- **Shape:** Guarded and Takes from the seam row; Takes[Guarded].R. **Expected:** hard E_TEMPLATE_REQUIREMENT at the M[Integer] application (E_NO_SPECIALIZATION when a bodyless family has no viable candidate). **Pending:** none.
- **Tests:** native/resolver/tests/template_sources.rs::explicit_value_conditions_control_primary_and_candidate_requirements (E_TEMPLATE_REQUIREMENT for direct applications, not through a family formal).
- **State:** unverified. Completed application reaches select_body and require_clause (resolve.rs:1064-1073; specializations.rs:601, 619, 745); no test through a family formal
- **Closure:** Phase 4 source test asserting the code and position for Takes[Guarded].R
- **History:** 2026-11-01 03:40 AEDT created as unverified (Stage 0 draft).

### P4-024: Candidate-local requires; requires all only on the primary

- **Source:** dev-docs/VariadicTemplates-ImplementationPlan-DRAFT.md 850. **Rule:** section 8. **Owning phase:** 4. **Closing stage:** later.
- **Shape:** module Pick[value N:Integer] requires evaluate(N < 0); specialize[value K:Integer] module Pick[K] requires evaluate(K > 0); specialize module F[1] requires all evaluate(true) {}. **Expected:** Candidate requires filters only its candidate; requires all binds every body; requires all on a specialization is E_TEMPLATE_REQUIREMENT. **Pending:** generic condition stays pending until application.
- **Tests:** native/resolver/tests/template_sources.rs::explicit_value_conditions_control_primary_and_candidate_requirements (local and family clauses); tests/test_concepts.py::ConceptsTests::test_primary_only_family_and_duplicate_clauses (reference).
- **State:** unverified. native/resolver/tests/template_sources.rs:197-219 covers both clause roles; specialization requires all (native/resolver/src/templates/specializations.rs:143-150) has no Rust test; no pack candidate
- **Closure:** Rust tests for specialization requires all (code, position) and a pack-candidate variant
- **History:** 2026-11-01 03:40 AEDT created as unverified (Stage 0 draft).

### P4-025: Requirements filter candidates before ordering; no condition-strength ranking

- **Source:** dev-docs/VariadicTemplates-ImplementationPlan-DRAFT.md 851. **Rule:** section 8; D4. **Owning phase:** 4. **Closing stage:** later.
- **Shape:** module F[value N:Integer] {}; specialize module F[1] requires evaluate(true) {}; specialize module F[1] requires evaluate(false) {}; F[1]. **Expected:** False-guard candidate removed before ranking and the other selected; with both true, E_SPECIALIZATION_AMBIGUOUS. **Pending:** pending guard keeps the selection pending.
- **Tests:** tests/test_concepts.py::ConceptsTests::test_guarded_identical_patterns_filter_before_ordering (reference); tests/test_concepts.py::ConceptsTests::test_plan_c5_general_patterns_and_primary_fallback (reference).
- **State:** unverified. Clauses filter before rank (native/resolver/src/templates/specializations.rs:673-686); no Rust test with two guarded candidates
- **Closure:** Rust tests mirroring both reference tests, plus a pack-candidate variant
- **History:** 2026-11-01 03:40 AEDT created as unverified (Stage 0 draft).
- **History:** 2026-11-01, G6AU continuation approval: D-20(2b) is approved: unknown guards affecting selection keep it pending. Add open/true/false and cold/warm/order controls; this is a recorded baseline difference, not an amendment to rank unknown guards. No state change.


### P4-026: A supplied family's own requires is checked at selection of its application

- **Source:** dev-docs/VariadicTemplates-ImplementationPlan-DRAFT.md 853-854. **Rule:** section 8; H2. **Owning phase:** 4. **Closing stage:** later.
- **Shape:** module Guarded[type T] requires evaluate(false) {}; module Takes[module F[type T]] {public alias R = F[Integer]}; Takes[Guarded].R. **Expected:** E_TEMPLATE_REQUIREMENT at selection of F[Integer], as the reference. **Pending:** pending argument: checked when the application becomes concrete.
- **Tests:** none yet.
- **State:** unverified. select_body checks the selected family's clauses (native/resolver/src/templates/specializations.rs:601, 619, 745); no test passes a guarded family through a family formal
- **Closure:** Rust test asserting the selection-time code and position
- **History:** 2026-11-01 03:40 AEDT created as unverified (Stage 0 draft).

### P4-027: Family guards (requires all) on a variadic family

- **Source:** dev-docs/VariadicTemplates-DRAFT.md 403-404. **Rule:** Section 8 (variadic plan 850-851); draft 323-325. **Owning phase:** 4. **Closing stage:** later.
- **Shape:** Family[...Xs] requires all evaluate(pack_length[Xs...] > 0); specialize[type T] Family[T]; Family[], Family[Integer]. **Expected:** Family[] hard E_TEMPLATE_REQUIREMENT "family requirement" before selection; Family[Integer] selects the candidate. **Pending:** A pending pack length keeps the family check pending until concrete.
- **Tests:** native/resolver/tests/template_sources.rs::explicit_value_conditions_control_primary_and_candidate_requirements (scalar requires all only).
- **State:** unverified. No pack family-guard test. Scratch probe at c46fa30: E_TEMPLATE_REQUIREMENT 16:35, then the candidate
- **Closure:** Phase 4 source test with a pack family guard
- **History:** 2026-11-01 03:40 AEDT created as unverified (Stage 0 draft).

### P4-028: Local candidate guards over packs select or filter the candidate

- **Source:** dev-docs/VariadicTemplates-DRAFT.md 403-404. **Rule:** Section 8 (variadic plan 850-851); draft 323-325. **Owning phase:** 4. **Closing stage:** later.
- **Shape:** specialize[...Ys] Variadic[Ys...] requires supports(PackKey[Ys...]); Variadic[Present], [Missing], [], [Present, Present], [Integer]. **Expected:** Text for Variadic[Present]; Integer (primary) for the others. **Pending:** none.
- **Tests:** native/resolver/tests/data/templates/argument_probes.garns:pack_present (true guard); native/resolver/tests/data/templates/argument_probes.garns:pack_missing (false guard); native/resolver/tests/data/templates/argument_probes.garns:pack_empty (empty pack, false); native/resolver/tests/data/templates/nested_probes.garns:builtin_length_empty (pack_length guard false).
- **State:** passed. argument_probes.expected:12-16 and nested_probes.expected:34-35 asserted by template_goldens.rs:57 in the normal suite
- **Closure:** Already passed
- **History:** 2026-11-01 03:40 AEDT created as passed (Stage 0 draft).

### P4-029: Concept forwarding: packs forwarded into concepts directly and through aliases

- **Source:** dev-docs/VariadicTemplates-DRAFT.md 403-404. **Rule:** Draft 323; section 8 (variadic plan 850-851). **Owning phase:** 4. **Closing stage:** later.
- **Shape:** concept NonEmpty[...Xs] = evaluate(pack_length[Xs...] > 0); alias ViaAlias[...Xs] = NonEmpty[Xs...]; UsesC[...Xs] requires evaluate(ViaAlias[Xs...]); UsesC[Integer], UsesC[]. **Expected:** UsesC[Integer] accepted; UsesC[] E_TEMPLATE_REQUIREMENT; NonEmpty[Integer, Text] true, NonEmpty[] false. **Pending:** A concept over an unbound pack stays pending.
- **Tests:** native/resolver/tests/template_sources.rs::concepts_evaluate_specializations_defaults_and_recursive_value_arguments (scalar concepts only).
- **State:** unverified. No pack concept in tree. Scratch probe at c46fa30: ok, E_TEMPLATE_REQUIREMENT, true, false
- **Closure:** Phase 4 source test of pack concept forwarding
- **History:** 2026-11-01 03:40 AEDT created as unverified (Stage 0 draft).

### P4-030: False and pending guard outcomes with packs

- **Source:** dev-docs/VariadicTemplates-DRAFT.md 403-404. **Rule:** Section 8 (variadic plan 850-851); draft 93-95, 333-334. **Owning phase:** 4. **Closing stage:** later.
- **Shape:** OpenGuard[...Xs] { R = Local[Xs...].R } with Local guarded by evaluate(pack_length[Ys...] > 1); specialize concept Flag[] = evaluate(false); OpenGuard.R, OpenGuard[Integer, Text].R, Local[Integer].R, UsesF[]. **Expected:** False guard filters to the primary; a selected false concept stays false, no primary retry; OpenGuard.R pending, then the candidate when bound. **Pending:** Pending guard stays pending, never true, false or empty; rechecked when Xs binds.
- **Tests:** native/resolver/tests/data/templates/argument_probes.garns:pack_empty (false guard, empty pack); native/resolver/tests/probe_sources.rs::evaluated_primary_guards_keep_closed_false_conditions_hard (scalar false guards); native/resolver/tests/template_sources.rs::dependent_applications_defer_selection_until_the_enclosing_formals_are_bound (pending selection, no guard).
- **State:** unverified. False with packs asserted; pending guard recheck and false pack concept absent. Scratch probe at c46fa30: pending Member, then candidate; E_TEMPLATE_REQUIREMENT for UsesF[]
- **Closure:** Phase 4 source test of pending guard recheck and false pack concept
- **History:** 2026-11-01 03:40 AEDT created as unverified (Stage 0 draft).

### P4-031: Selected-body errors after a true guard stay hard

- **Source:** dev-docs/VariadicTemplates-DRAFT.md 403-404. **Rule:** Section 8 barrier (variadic plan 847-849). **Owning phase:** 4. **Closing stage:** later.
- **Shape:** specialize[...Ys] Selected[Ys...] requires evaluate(pack_length[Ys...] > 0) { Bad = Missing.Key }; Selected[Integer].Bad. **Expected:** Hard E_MEMBER at Missing.Key; no fallback to the primary. **Pending:** none.
- **Tests:** native/resolver/tests/template_sources.rs::a_selected_body_error_never_falls_back_to_the_primary_body (unguarded scalar control).
- **State:** unverified. No guarded variadic body-error test. Scratch probe at c46fa30: E_MEMBER 14:142
- **Closure:** Phase 4 source test
- **History:** 2026-11-01 03:40 AEDT created as unverified (Stage 0 draft).

### P4-032: No condition-strength ordering between equal patterns with different guards

- **Source:** dev-docs/VariadicTemplates-DRAFT.md 403-404. **Rule:** Section 8 (variadic plan 850-851); D4 (variadic plan 207-209). **Owning phase:** 4. **Closing stage:** later.
- **Shape:** Equal[...Xs] with [Ys...] requires evaluate(pack_length[Ys...] > 0) and [Zs...] requires the same and evaluate(true); Equal[Integer]. **Expected:** E_SPECIALIZATION_AMBIGUOUS, not a duplicate; no strength or source-order tiebreak. **Pending:** none.
- **Tests:** native/resolver/tests/template_sources.rs::duplicate_guard_renaming_uses_pattern_order_instead_of_formal_declaration_order (different guards not duplicates; registration only).
- **State:** unverified. No ambiguity test with guarded equal patterns. Scratch probe at c46fa30: E_SPECIALIZATION_AMBIGUOUS 20:33
- **Closure:** Phase 4 source test in both declaration orders
- **History:** 2026-11-01 03:40 AEDT created as unverified (Stage 0 draft).

### P4-033: Inside guard probes, dependent failure never hides an independent invalid element or default

- **Source:** dev-docs/VariadicTemplates-DRAFT.md 405-406. **Rule:** Draft 329-332; section 8 (variadic plan 847-849); P0-1 rule 1. **Owning phase:** 4. **Closing stage:** later.
- **Shape:** requires supports(Pair[M.Missing, Unknown]) and supports(Pair[Unknown, M.Missing]) with alias Pair[type X, type Y] = X; alias Pair[type X, type Y = Unknown] as Pair[M.Missing]; operand lists. **Expected:** Independent hard diagnostic (E_NAME, E_CONSTANT_OPERAND_TYPE or E_ARGUMENT_KIND) in both orders; the guard never turns false silently. **Pending:** none.
- **Tests:** native/resolver/tests/probe_sources.rs::alias_template_failure_cannot_hide_an_independent_later_argument (later element and zip); native/resolver/tests/template_sources.rs::validity_checks_independent_siblings_after_a_dependent_lookup_failure (operands, both orders); native/resolver/tests/probe_sources.rs::alias_value_failures_do_not_hide_independent_operand_errors (operands, both orders); native/values/tests/evaluation.rs::dependent_failure_does_not_hide_independent_invalid_siblings (evaluator).
- **State:** unverified. Later elements and operands asserted; an earlier element and an alias-template default are not. Scratch probe at c46fa30: invalid default gives E_NAME 2:29. Recovery skips defaults whose prefix failed (source_binding.rs:469-471)
- **Closure:** Phase 4 tests for an earlier element and an invalid default, both orders
- **History:** 2026-11-01 03:40 AEDT created as unverified (Stage 0 draft).

### P4-034: D5 indexing and builtins inside concept and condition contexts, as Phase 4 integration tests.

- **Source:** dev-docs/RustResolver-Phase3-Log.md 280. **Rule:** D5. **Owning phase:** 4. **Closing stage:** later.
- **Shape:** module NeedFirst[...Xs] requires supports(Xs...[0].Key) {}; concept Some[...Xs] = evaluate(pack_length[Xs...] > 0). **Expected:** Dependent index or range failure rejects; closed index type stays hard; pack_length usable in guards and concept clauses.. **Pending:** pending pack keeps the condition pending.
- **Tests:** native/resolver/tests/data/templates/nested_probes.garns:first_present, selected_far, builtin_length_nonempty - guard outcomes only; native/resolver/tests/probe_sources.rs::causal_pack_indices_form_one_pattern_element_and_preserve_the_work_bound - work bound; native/resolver/tests/probe_sources.rs::constant_index_failures_use_index_type_and_length_evidence - hard codes in probes.
- **State:** unverified. Guard outcomes without positions; no concept-clause case (nested_probes.garns:17-20, 113-126).
- **Closure:** Phase 4 ledger tests per context with closed counterparts and positions, passing.
- **History:** 2026-11-01 03:40 AEDT created as unverified (Stage 0 draft).

### P4-035: supports(...) under NOT in causal guards, with exact successful-validity proofs.

- **Source:** dev-docs/RustResolver-Phase4-Log.md 419-421, 505-507. **Rule:** section 8; P0-1 rule 1. **Owning phase:** 4. **Closing stage:** later.
- **Shape:** specialize[module M] module C[M] requires not supports(M.Key) {}; C[HasKey], C[Missing], and the same module written closed. **Expected:** Dependent validity decides the guard and may reject; closed written operands stay hard; matches the reference's can_reject decisions.. **Pending:** pending operand keeps the guard pending.
- **Tests:** none yet.
- **State:** unimplemented. guard_proof_supported refuses NOT over supports (guard_uses.rs:159-163); primary failures keep the closed original (guard_uses.rs:327-339); selected guards E_CONSTANT_UNSUPPORTED (capture_uses.rs:270-283).
- **Closure:** Phase 4 direct tests for primary and candidate guards with dependent and closed operands, passing.
- **History:** 2026-11-01 03:40 AEDT created as unimplemented (Stage 0 draft).

### P4-036: Mixed supports and evaluate IMPLIES guards in the causal guard service.

- **Source:** dev-docs/RustResolver-Phase4-Log.md 419-421, 505-507. **Rule:** section 8. **Owning phase:** 4. **Closing stage:** later.
- **Shape:** specialize[module M, value N:Integer] module C[M, N] requires supports(M.Key) implies evaluate(N > 0) {}. **Expected:** Shared Boolean schedule with exact operand causes; dependent false rejects; closed failure stays hard.. **Pending:** pending operand keeps the guard pending.
- **Tests:** native/resolver/tests/data/templates/argument_probes.garns:guard_implies_false, guard_implies_true - evaluate-only IMPLIES; native/values/tests/evaluation.rs::flat_boolean_precedence_and_short_circuit_match_the_reference - ordinary precedence.
- **State:** unimplemented. Any implies token in a support guard is unsupported (guard_uses.rs:165-167).
- **Closure:** Phase 4 direct tests, dependent and closed, primary and candidate guards, passing.
- **History:** 2026-11-01 03:40 AEDT created as unimplemented (Stage 0 draft).

### P4-037: Recursive concepts: memoized recursion, cycles, depth budget, forwarding and probe contexts.

- **Source:** dev-docs/RustResolver-Phase3-Log.md 322-324. **Rule:** other: plan Phase 4 (258-261). **Owning phase:** 4. **Closing stage:** later.
- **Shape:** concept Countdown[value N:Integer] = evaluate(Countdown[N - 1]); specialize concept Countdown[0] = evaluate(true); used in requires and inside supports. **Expected:** Correct value; E_CONCEPT_CYCLE on self-cycle; positioned E_CONCEPT_LIMIT at the budget; body barrier inside probes.. **Pending:** dependent argument keeps the concept value pending.
- **Tests:** native/resolver/tests/template_sources.rs::concepts_evaluate_specializations_defaults_and_recursive_value_arguments - Countdown[8] and E_CONCEPT_CYCLE.
- **State:** unverified. No E_CONCEPT_LIMIT test (conditions.rs:262-265); no pack-forwarding or probe-context recursive concept.
- **Closure:** Phase 4 tests for limit, forwarding and probe contexts, passing.
- **History:** 2026-11-01 03:40 AEDT created as unverified (Stage 0 draft).

### P4-038: Selection causes among guarded candidates inside causal contexts.

- **Source:** dev-docs/RustResolver-Phase4-Log.md 505-506, 538. **Rule:** section 8. **Owning phase:** 4. **Closing stage:** later.
- **Shape:** specialize[module M] module Sel[M] requires supports(M.Key) { public alias Key = M.Key }; outer requires supports(Sel[X].Key). **Expected:** Guard proof joins the selection causes; dependent guard rejects; closed failure stays hard.. **Pending:** pending selected guard keeps the outer probe pending.
- **Tests:** native/resolver/tests/probe_sources.rs::evaluated_primary_guards_keep_closed_false_conditions_hard - primary guards only.
- **State:** unimplemented. E_CONSTANT_UNSUPPORTED at capture_uses.rs:276 and 302; guarded-selection paths lack acceptance cases (Phase3-Log.md:254-258).
- **Closure:** Phase 4 tests for successful, false and pending selected guards with closed counterparts, passing; Phase 3 seam: the guard-decision record row.
- **History:** 2026-11-01 03:40 AEDT created as unimplemented (Stage 0 draft).

### P4-039: Selection causes when several candidates are registered and a specialization wins, in causal contexts.

- **Source:** dev-docs/RustResolver-Phase4-Log.md 505-506, 538. **Rule:** section 8. **Owning phase:** 4. **Closing stage:** later.
- **Shape:** module Sel[...Xs] with two specializations; outer requires supports(Sel[M, Integer].Key) selecting one. **Expected:** Causes from every candidate's authoritative decision; an unused supplied sibling never softens a closed failure.. **Pending:** none.
- **Tests:** native/resolver/tests/template_sources.rs::source_specialization_ordering_and_ambiguity_follow_sequence_subsumption - ordinary outcomes only.
- **State:** unimplemented. capture_recipe rejects any registry with more than one candidate (capture_uses.rs:34-38); distinct from P3-001 primary fallback.
- **Closure:** Phase 4 tests over permuted candidate sets, passing; Phase 3 seam: Stage 3 slice 1, closure case 1, P3-001.
- **History:** 2026-11-01 03:40 AEDT created as unimplemented (Stage 0 draft).

### P4-040: Structural admission proofs for selected candidates with structural or constrained formals.

- **Source:** dev-docs/RustResolver-Phase4-Log.md 506, 538-539. **Rule:** H2; D8. **Owning phase:** 4. **Closing stage:** later.
- **Shape:** module Need[module D:Interface.Surface] {}; specialize[module M] module Sel[M] { public alias R = Need[M] } inside supports(Sel[X].R). **Expected:** Dependent missing member rejects with member-specific evidence; closed stays hard.. **Pending:** none.
- **Tests:** native/resolver/tests/template_sources.rs::module_surface_admission_checks_public_members_and_family_signatures - ordinary outcomes; native/resolver/tests/template_sources.rs::structural_surface_work_scales_with_members_and_reuses_completed_proofs - work only.
- **State:** unimplemented. E_CONSTANT_UNSUPPORTED at capture_uses.rs:211 and 87, 172, 316; member requirements need the condition evaluator (admission.rs:255-260).
- **Closure:** Phase 4 dependent and closed tests, passing; Phase 3 seam: the 279 causal admission row.
- **History:** 2026-11-01 03:40 AEDT created as unimplemented (Stage 0 draft).

### P4-041: Family result-surface proofs in causal paths.

- **Source:** dev-docs/RustResolver-Phase4-Log.md 281-282, 506, 538-539. **Rule:** H2. **Owning phase:** 4. **Closing stage:** later.
- **Shape:** module Takes[module M[type V = Integer]:Shape[V].Surface] { public alias R = M[] } inside supports(Takes[F].R). **Expected:** Dependent E_FAMILY_RESULT_SURFACE rejects with proof-specific structural evidence; closed stays hard.. **Pending:** none.
- **Tests:** native/resolver/tests/template_sources.rs::family_result_surfaces_bind_the_formals_completed_arguments_including_packs - ordinary E_FAMILY_RESULT_SURFACE.
- **State:** unimplemented. Result-surface failures take closed evidence (family_uses.rs:56-60, 186-189).
- **Closure:** Phase 4 dependent and closed tests, passing; Phase 3 seam: the 279 causal admission row.
- **History:** 2026-11-01 03:40 AEDT created as unimplemented (Stage 0 draft).
- **History:** 2026-11-01, G6AU continuation approval: D-14 approves a dependent immediate result-contract mismatch rejecting when permitted. A reached selected-body error and any unsupported service stay hard; full implementation remains Phase 4. No state change.


### P4-042: Symbolic pending use packs and selections in causal guard proofs.

- **Source:** dev-docs/RustResolver-Phase4-Log.md 283-284, 507. **Rule:** D6. **Owning phase:** 4. **Closing stage:** later.
- **Shape:** specialize[...Ys] module P[Ys...] requires supports(Open[Ys...].R) where the expansion, completion or index length is pending. **Expected:** Probe stays pending with symbolic use packs, then rechecks with exact causes when concrete.. **Pending:** pending until concrete; recheck.
- **Tests:** none yet.
- **State:** unimplemented. E_CONSTANT_UNSUPPORTED at expansion_uses.rs:97, family_uses.rs:80, pack_index_uses.rs:69, pack_builtin_uses.rs:150, capture_uses.rs:302.
- **Closure:** Phase 4 pending-then-concrete probe tests, passing; Phase 3 seam: the 281 pending use-pack row.
- **History:** 2026-11-01 03:40 AEDT created as unimplemented (Stage 0 draft).

### P4-043: Guard-proof recipe eligibility total over InputPath forms, or a documented R1 exception with growth test.

- **Source:** dev-docs/RustResolver-ConvergenceReview-20261101.md 442-449. **Rule:** R1. **Owning phase:** 4. **Closing stage:** later.
- **Shape:** guard chain G0..Gn forwarding each term form: constants, nominal, applications, packs, lists, captured owners, family views, pending terms. **Expected:** Work within 4.5x and time within 6x per fourfold size for every form (plan 46-63, 79-82).. **Pending:** none.
- **Tests:** native/resolver/tests/probe_sources.rs::nested_support_guard_proofs_reuse_prior_results_with_linear_work - five shapes at 256/1,024.
- **State:** unverified. Eligibility enumerated (guard_projection.rs:407-440; guard_proofs.rs:92-108); other forms replay per caller; no filed exception.
- **Closure:** Total eligibility or a filed exception, with a passing growth test per remaining form.
- **History:** 2026-11-01 03:40 AEDT created as unverified (Stage 0 draft).

### P4-044: Observable speculative effects roll back exactly or remain immutable committed facts.

- **Source:** dev-docs/RustResolver-Phase4-Log.md 143-144, 508. **Rule:** other: plan 177-178. **Owning phase:** 4. **Closing stage:** later.
- **Shape:** candidate rejected after its probe formed sub-results and log entries, followed by a committed selection. **Expected:** Per D-2: reports list only committed selections, or transactional logs roll back exactly.. **Pending:** none.
- **Tests:** none yet.
- **State:** blocked. Blocked by D-2 (filed 1 Nov, undecided); no journal; Session.queries keeps rejected candidates' sub-results (resolve.rs:243-252); second review P2-2.
- **Closure:** D-2 decided, then tests for the chosen mechanism pass.
- **History:** 2026-11-01 03:40 AEDT created as blocked (Stage 0 draft).

### P4-045: Non-deduced selected checks project replay causes in causal contexts.

- **Source:** dev-docs/RustResolver-Phase4-Log.md 538. **Rule:** D4 (226-229); P0-1 rule 4. **Owning phase:** 4. **Closing stage:** later.
- **Shape:** specialize[value X:Integer] module Choose[X, X + 1] selected inside supports(Choose[N, M].Key). **Expected:** Dependent replay mismatch rejects with its inputs; closed stays hard.. **Pending:** pending replay stays pending.
- **Tests:** native/resolver/tests/template_sources.rs::value_specialization_patterns_evaluate_literals_and_replay_nondeduced_expressions - ordinary outcomes; native/resolver/tests/template_sources.rs::dependent_paths_replay_after_deduction_and_order_under_alpha_unification - ordinary outcomes; native/resolver/tests/data/templates/alias_patterns.garns:member_match, member_miss, successor_match, successor_miss - ordinary outcomes.
- **State:** unimplemented. capture_patterns.rs:136 reports non-deduced selected checks need replay-use recipes.
- **Closure:** Phase 4 dependent, closed and pending tests, passing; Phase 3 seam: Stage 3 slice 3, closure case 5 (D-3).
- **History:** 2026-11-01 03:40 AEDT created as unimplemented (Stage 0 draft).

### P4-046: Nested constructor and higher-order capture projections in causal selections.

- **Source:** dev-docs/RustResolver-Phase4-Log.md 505. **Rule:** section 8; D6. **Owning phase:** 4. **Closing stage:** later.
- **Shape:** specialize[module X] module Unwrap[Holder[X]] { public alias Key = X.Key } inside supports(Unwrap[Holder[M]].Key). **Expected:** Missing member through a captured constructor argument rejects only when dependent; closed stays hard; shared subtrees walked once.. **Pending:** none.
- **Tests:** native/resolver/tests/data/templates/nested_probes.garns:constructor_present, constructor_missing, higher_present, higher_missing, type_constructor_present, type_constructor_missing - soft outcomes only; native/resolver/tests/probe_sources.rs::shared_constructor_capture_patterns_do_not_rescan_a_deep_alias_for_each_argument - work.
- **State:** unverified. No closed-hard counterpart or positions; single-candidate only (capture_uses.rs:34-38).
- **Closure:** Phase 4 tests with closed counterparts and positions, passing; Phase 3 seam: Stage 3 closure case 4.
- **History:** 2026-11-01 03:40 AEDT created as unverified (Stage 0 draft).

## Later phases

Rows owned by Phases 1, 5, 6, 7 or Gate C; Phase 2 rows are in the Phase 3 ledger because Gate A covers Phases 2 and 3. Phase 1 rows record grammar evidence already delivered at Gate 0.

### L-001: Existing language (R3): existing tests pass except listed categories; 0 harness differences except R8

- **Source:** RustResolver-ImplementationPlan-DRAFT.md 284-285. **Rule:** R3. **Owning phase:** Gate C. **Closing stage:** later.
- **Shape:** baseline unit suite and 13-app corpus through Rust-backed entry points; report_harness.py compare against baseline 2382018. **Expected:** all tests pass except listed categories; 0 differences except listed R8/P0-1 differences. **Pending:** none.
- **Tests:** tests/test_candidate_carryover.py::CandidateCarryoverTests::test_carried_programs_keep_their_promoted_outcome - parity target for 198 carried-over programs, Python route only.
- **State:** failing. Interim replay of promoted-route resolutions: 39/1,701 differ, incl. 3 current-phase defects, queries 1780, 17036, 17056 (RustResolver-Phase3-Log.md:299-311); harness cannot record Rust before Phase 6 (ConvergenceReview-20261101.md:309-310)
- **Closure:** R3 test-suite row and harness-compare row both passed on the Rust route at Gate C
- **History:** 2026-11-01 03:40 AEDT created as failing (Stage 0 draft).

### L-002: Variadic (R7): every variadic plan section 5 test (5.1-5.8) passes in the single route

- **Source:** RustResolver-ImplementationPlan-DRAFT.md 286-287. **Rule:** R7. **Owning phase:** Gate C. **Closing stage:** later.
- **Shape:** VariadicTemplates-ImplementationPlan-DRAFT.md 688-805 cases run through the Rust resolver. **Expected:** every 5.1-5.8 constituent row passed (variadic plan 683: every draft case required). **Pending:** constituent rows carry their pending and recheck behavior.
- **Tests:** native/resolver/tests/template_goldens.rs::reviewed_template_examples_match_their_expected_results - routine 5.2/5.3/5.6 examples only.
- **State:** failing. F1 and F3 accept invalid variadic programs (P3-001, P3-003); E_PACK_ELEMENT_RUNTIME emitted nowhere (5.4; ConvergenceReview-20261101.md:465-470); guard cases need Phase 4, Pack views and template_requirements Phase 6
- **Closure:** every constituent 5.1-5.8 row passed, or later-phase by dated operator decision, at Gate C
- **History:** 2026-11-01 03:40 AEDT created as failing (Stage 0 draft).

### L-003: Complexity (R2): every R2 dimension with work counters and wall-clock backstop

- **Source:** RustResolver-ImplementationPlan-DRAFT.md 288-289. **Rule:** R2. **Owning phase:** Gate C. **Closing stage:** later.
- **Shape:** each R2 table dimension (plan 69-77) scaled alone at its listed sizes. **Expected:** counters at most 4.5x and best time at most 6x per 4x size; exceptions at tested growth; normal suite. **Pending:** none.
- **Tests:** native/resolver/tests/declarations.rs::declarations_in_a_program_cost_linear_work - counters plus clock pattern; native/resolver/tests/templates.rs::ordering_counts_the_documented_quadratic_matching_candidate_exception - exception growth.
- **State:** failing. F2 (P3-002): 4x formals give 16x causal steps (ConvergenceReview-2026-11-01.md:115-121); zipped 100/400 and creations untested; several dimension tests lack the clock
- **Closure:** every R2 dimension row of this source passed (Phase 3 rows at Gate A, creations at Phase 5)
- **History:** 2026-11-01 03:40 AEDT created as failing (Stage 0 draft).

### L-004: Depth (R4): every recursion path at 2/40/1,000/65,536; 65,537 budget diagnostic; usage errors; no abort

- **Source:** RustResolver-ImplementationPlan-DRAFT.md 290-291. **Rule:** R4. **Owning phase:** Gate C. **Closing stage:** later.
- **Shape:** template, concept, creation and inheritance paths at 2, 40, 1,000, 65,536 and 65,537 levels; CLI depth 0, -1, x. **Expected:** success to 65,536; positioned per-path budget diagnostic at 65,537; usage error before input; no abort. **Pending:** none.
- **Tests:** native/resolver/tests/prototype.rs::counted_alias_chain_resolves_at_every_depth - prototype only, depths up to 1,000; native/resolver/tests/prototype.rs::depth_limit_reports_the_budget_diagnostic_instead_of_overflowing - prototype only, limit 100.
- **State:** blocked. Needs Phase 6 option, Phase 4 concept and Phase 5 creation/inheritance paths; no production path tested at 65,536 (ConvergenceReview-20261101.md:472-478)
- **Closure:** all R4 rows passed, Phase 3 seam rows through the Stage 7 depth protocol
- **History:** 2026-11-01 03:40 AEDT created as blocked (Stage 0 draft).

### L-005: Determinism (R5): two runs of the full suite give identical harness recordings

- **Source:** RustResolver-ImplementationPlan-DRAFT.md 292. **Rule:** R5. **Owning phase:** Gate C. **Closing stage:** later.
- **Shape:** report_harness.py record unit and record-corpus twice on the Rust route. **Expected:** 0 differences between the two recordings. **Pending:** none.
- **Tests:** none yet.
- **State:** blocked. Harness cannot record Rust before Phase 6 entry points (ConvergenceReview-20261101.md:309-310); Python baseline was two-run identical (RustResolver-Phase0-Log.md:195-198)
- **Closure:** two identical Rust-route recordings with hashes at Gate C
- **History:** 2026-11-01 03:40 AEDT created as blocked (Stage 0 draft).

### L-006: Robustness (R8): no panic or crash reaches Python on any test or corpus input

- **Source:** RustResolver-ImplementationPlan-DRAFT.md 293. **Rule:** R8. **Owning phase:** Gate C. **Closing stage:** later.
- **Shape:** full unit suite and corpus through Rust-backed Python entry points. **Expected:** no abort or escaped panic; unexpected failures become E_INTERNAL. **Pending:** none.
- **Tests:** tests/test_diagnostic_output.py::DiagnosticOutputTests::test_unexpected_validator_failure_is_machine_readable - E_INTERNAL contract, Python route.
- **State:** blocked. Template resolver not bound to Python (native/parser/src/lib.rs:183-186 binds only the prototype); panic mapping in native/resolver/src/stack.rs:23-35 untested
- **Closure:** Gate C full-suite run with no crash, and the R8 boundary row passed
- **History:** 2026-11-01 03:40 AEDT created as blocked (Stage 0 draft).

### L-007: Creations in a program at 1,024 and 4,096 (split: creation is Phase 5)

- **Source:** RustResolver-ImplementationPlan-DRAFT.md 73. **Rule:** R2. **Owning phase:** 5. **Closing stage:** later.
- **Shape:** n create statements of distinct instances, n=1,024/4,096. **Expected:** work at most 4.5x; time at most 6x. **Pending:** none.
- **Tests:** none yet.
- **State:** unimplemented. create is not resolved by native/resolver/src/templates (only the creation-path interner, templates/model.rs:543-546); Phase 5 per plan 263-266
- **Closure:** Phase 5 creation scale test
- **History:** 2026-11-01 03:40 AEDT created as unimplemented (Stage 0 draft).

### L-008: All existing tests pass unchanged except retired candidate-route, old depth-limit and R8 categories

- **Source:** RustResolver-ImplementationPlan-DRAFT.md 89-91. **Rule:** R3. **Owning phase:** Gate C. **Closing stage:** later.
- **Shape:** baseline unit suite (783 tests at 2382018) through Rust-backed entry points. **Expected:** all pass except listed categories; old-limit tests pass with a small --max-template-depth. **Pending:** none.
- **Tests:** tests/test_candidate_carryover.py::CandidateCarryoverTests::test_carried_programs_keep_their_promoted_outcome - promoted codes for 198 carried-over programs; tests/test_concepts_boundaries.py::ConceptBoundariesTests::test_b8_cycles_limits_and_unsupported_operations_never_fallback - pins old concept limit; tests/test_composition_revision.py::CompositionRevisionTests::test_growing_owned_arguments_hit_an_explicit_checking_limit - pins old creation limit.
- **State:** blocked. Needs Phase 6 entry points and depth option, then Phase 7 switch-over; CLI still Python (RustResolver-Phase3-Log.md:33)
- **Closure:** Gate C suite run on the Rust route
- **History:** 2026-11-01 03:40 AEDT created as blocked (Stage 0 draft).

### L-009: report_harness.py compare: 0 differences on promoted calls, graph walks and analyzer reports except R8

- **Source:** RustResolver-ImplementationPlan-DRAFT.md 92-97. **Rule:** R3. **Owning phase:** Gate C. **Closing stage:** later.
- **Shape:** report_harness.py record unit and record-corpus on the Rust route against baseline (2,285 unit, 52 corpus calls). **Expected:** 0 differences except listed R8/P0-1 differences (RustResolver-Phase0-Log.md:41-48, 168-178). **Pending:** none.
- **Tests:** native/resolver/tests/template_parity.rs::native_replay_preserves_the_query_denominator_and_emits_bound_identities - interim replay instrument only; native/resolver/tests/template_parity.rs::replay_separates_existing_setup_errors_from_diagnostics_added_by_a_query - interim setup-diagnostic split.
- **State:** failing. Interim replay of promoted-route resolutions: 39/1,701 differ, incl. 3 current-phase defects (RustResolver-Phase3-Log.md:299-311); the harness itself cannot record Rust before Phase 6
- **Closure:** Gate C compare with no unlisted difference; interim Stage 6 denominators tracked separately
- **History:** 2026-11-01 03:40 AEDT created as failing (Stage 0 draft).

### L-010: Variadic is additive: no existing test or corpus program uses packs, F[], family defaults or constant indexing

- **Source:** RustResolver-ImplementationPlan-DRAFT.md 99-100. **Rule:** R3; D1. **Owning phase:** 1. **Closing stage:** later.
- **Shape:** search of baseline tests and corpus for ..., F[], family-formal defaults and constant indexing. **Expected:** no occurrence; 0 harness differences after the D1 grammar. **Pending:** none.
- **Tests:** none yet.
- **State:** unverified. Checked 31 Oct 2026 (plan 99-100); 0 harness differences after D1 (RustResolver-Gate0-Checkpoint.md:43-47); no recorded search command or suite test; Gate 0 review outstanding
- **Closure:** record the search commands and results at baseline 2382018 in the Stage 0 inventory
- **History:** 2026-11-01 03:40 AEDT created as unverified (Stage 0 draft).

### L-011: module C[module Maker[]] {} remains a parse error

- **Source:** RustResolver-ImplementationPlan-DRAFT.md 100-101. **Rule:** R3; D1. **Owning phase:** 1. **Closing stage:** later.
- **Shape:** module C[module Maker[]] {}. **Expected:** parse error (empty formal header) in Lark and native parsers. **Pending:** none.
- **Tests:** tests/test_pack_syntax.py::PackSyntaxTests::test_rejected_forms_are_parse_errors - empty formal header case; tests/test_parser.py::GrammarTests::test_specialization_and_family_syntax - Lark rejection; tests/test_pack_syntax.py::PackSyntaxTests::test_native_parser_matches_python_on_every_form - native parity, skipped without the wheel.
- **State:** passed. tests/test_pack_syntax.py:41 and tests/test_parser.py:59 assert the rejection; recorded passing (RustResolver-Gate0-Checkpoint.md:43-45); no Rust-side test through garns_syntax
- **Closure:** already passing as Phase 1 evidence; Gate 0 review pending
- **History:** 2026-11-01 03:40 AEDT created as passed (Stage 0 draft).

### L-012: --max-template-depth N (default 65,536) on parse, check, analyze; max_template_depth keyword on entry points

- **Source:** RustResolver-ImplementationPlan-DRAFT.md 104-106. **Rule:** R4. **Owning phase:** 6. **Closing stage:** later.
- **Shape:** python -m garns check --max-template-depth 40 a.garns; resolve_garns(documents, max_template_depth=40). **Expected:** option and keyword accepted; default 65,536 applied. **Pending:** none.
- **Tests:** none yet.
- **State:** unimplemented. No option or keyword in garns/ at c46fa30 (git grep max.template.depth: none); Session takes max_depth (native/resolver/src/templates/resolve.rs:135) without an entry point
- **Closure:** Phase 6 CLI and keyword tests
- **History:** 2026-11-01 03:40 AEDT created as unimplemented (Stage 0 draft).

### L-013: The one setting replaces alias and concept limits (32) and the owned-creation limit (12)

- **Source:** RustResolver-ImplementationPlan-DRAFT.md 106-107. **Rule:** R4. **Owning phase:** 6. **Closing stage:** later.
- **Shape:** alias chain of 33, concept recursion of 33 and owned creation of 13 levels at the default setting. **Expected:** all accepted; limited only by --max-template-depth. **Pending:** none.
- **Tests:** native/resolver/tests/probe_sources.rs::causal_selected_peeling_shares_capture_tails_and_keeps_linear_work - alias recursion to 1,024 on one budget.
- **State:** unimplemented. Rust alias and concept paths share one budget (native/resolver/src/templates/model.rs:619-631; conditions.rs:262-264); creation absent (Phase 5); no setting exposed; reference limits garns/frontend/composition.py:117, 205 and concepts.py:227
- **Closure:** Phase 6 entry-point tests at 33/13 levels, after Phase 5 creation
- **History:** 2026-11-01 03:40 AEDT created as unimplemented (Stage 0 draft).

### L-014: Owned-creation budget diagnostic keeps E_CREATION_LIMIT, positioned, naming limit and option

- **Source:** RustResolver-ImplementationPlan-DRAFT.md 107-108. **Rule:** R4. **Owning phase:** 5. **Closing stage:** later.
- **Shape:** module Grow[type T] {create Grow[list[T]] as child} create Grow[Text] as root at a small limit. **Expected:** E_CREATION_LIMIT at the creation site; message names limit and option. **Pending:** none.
- **Tests:** tests/test_composition_revision.py::CompositionRevisionTests::test_growing_owned_arguments_hit_an_explicit_checking_limit - Python reference at depth 12.
- **State:** unimplemented. Owned creation not implemented in native/resolver (Phase 5, plan 263-266)
- **Closure:** Phase 5 direct test
- **History:** 2026-11-01 03:40 AEDT created as unimplemented (Stage 0 draft).

### L-015: Inheritance recursion gets the new E_INHERITANCE_LIMIT budget diagnostic

- **Source:** RustResolver-ImplementationPlan-DRAFT.md 108-109. **Rule:** R4; R8. **Owning phase:** 5. **Closing stage:** later.
- **Shape:** C[T] inherits C[list[T]] (runaway growth). **Expected:** E_INHERITANCE_LIMIT positioned at the recursion site, naming limit and option. **Pending:** none.
- **Tests:** none yet.
- **State:** unimplemented. No inheritance in native/resolver/src/templates; code absent from native/ at c46fa30; listed in RustResolver-Phase0-Log.md:48
- **Closure:** Phase 5 direct test
- **History:** 2026-11-01 03:40 AEDT created as unimplemented (Stage 0 draft).

### L-016: Zero, negative or non-integer depth values are usage errors before input is read

- **Source:** RustResolver-ImplementationPlan-DRAFT.md 109-110. **Rule:** R4. **Owning phase:** 6. **Closing stage:** later.
- **Shape:** --max-template-depth 0, -1, x and 1.5 with a missing input file. **Expected:** usage error before input is read (existing CLI usage code is E_CLI, status 2). **Pending:** none.
- **Tests:** tests/test_diagnostic_output.py::DiagnosticOutputTests::test_usage_limits_and_missing_files_obey_machine_format - existing usage-before-input pattern (--timeout 0).
- **State:** unimplemented. No CLI option; library Store::new(0) returns E_USAGE (native/resolver/src/templates/model.rs:245-251), untested and unlike the CLI code E_CLI (garns/diagnostics.py:162)
- **Closure:** Phase 6 CLI tests for each bad value
- **History:** 2026-11-01 03:40 AEDT created as unimplemented (Stage 0 draft).

### L-017: Stack overflow impossible by construction; a test drives every recursion path to the limit

- **Source:** RustResolver-ImplementationPlan-DRAFT.md 114-115. **Rule:** R4. **Owning phase:** Gate C. **Closing stage:** later.
- **Shape:** every recursion path (template, concept, creation, inheritance) driven to the limit in the normal suite. **Expected:** each path reaches the limit with its budget diagnostic; no abort. **Pending:** none.
- **Tests:** none yet.
- **State:** blocked. Concept, creation and inheritance paths need Phases 4-5; reachable template paths also lack limit tests (Phase 3 R2 depth and R4 counter rows)
- **Closure:** normal-suite limit test per path at Gate C
- **History:** 2026-11-01 03:40 AEDT created as blocked (Stage 0 draft).

### L-018: Resolved-graph API classes implemented by an adapter over the Rust results

- **Source:** RustResolver-ImplementationPlan-DRAFT.md 124-126. **Rule:** R6. **Owning phase:** 6. **Closing stage:** later.
- **Shape:** public-API walk of ResolvedGraph, World, Declaration, Expression, Requirement, TargetAttachment for a Rust-resolved program. **Expected:** canonical graph walk equal to baseline (report_harness.py graph route). **Pending:** none.
- **Tests:** none yet.
- **State:** unimplemented. No adapter: native/resolver/src/templates/parity.rs:1-2 is a replay adapter, not the public graph; native/parser/src/lib.rs:183-186 binds only the prototype
- **Closure:** Phase 6 graph-walk parity
- **History:** 2026-11-01 03:40 AEDT created as unimplemented (Stage 0 draft).

### L-019: resolve_garns, from_documents, validator, analyzer and report schema garns.frontend.v1 kept

- **Source:** RustResolver-ImplementationPlan-DRAFT.md 127-128. **Rule:** R6. **Owning phase:** 6. **Closing stage:** later.
- **Shape:** each entry point called on a program through the Rust route. **Expected:** same results and garns.frontend.v1 report as baseline. **Pending:** none.
- **Tests:** none yet.
- **State:** unimplemented. Entry points run the Python resolver (RustResolver-Phase3-Log.md:33); no Rust binding (native/parser/src/lib.rs:183-186)
- **Closure:** Phase 6 entry-point parity
- **History:** 2026-11-01 03:40 AEDT created as unimplemented (Stage 0 draft).

### L-020: Python entry points keep names and call shapes, including Resolver(documents).run(), so the harness records Rust

- **Source:** RustResolver-ImplementationPlan-DRAFT.md 129-131. **Rule:** R6. **Owning phase:** 6. **Closing stage:** later.
- **Shape:** Resolver(documents).run() and harness recording on the Rust route without harness changes. **Expected:** same names and call shapes; tools/report_harness.py unchanged. **Pending:** none.
- **Tests:** none yet.
- **State:** unimplemented. No Rust-backed facade; Resolver used at garns/frontend/analysis.py:95 is Python
- **Closure:** Phase 6 facade recorded by the unchanged harness
- **History:** 2026-11-01 03:40 AEDT created as unimplemented (Stage 0 draft).

### L-021: Expression syntax the backends walk kept: boolean_chain, reference_spine, ExpressionVisitor

- **Source:** RustResolver-ImplementationPlan-DRAFT.md 132-133. **Rule:** R6. **Owning phase:** 6. **Closing stage:** later.
- **Shape:** PostgreSQL probe lowering expressions of a Rust-resolved graph. **Expected:** same expression views and lowering as baseline. **Pending:** none.
- **Tests:** tests/test_postgresql_probe.py::ProbeTests::test_flat_boolean_chain_lowers_without_artificial_source_nesting - Python route; tests/test_postgresql_probe.py::ProbeTests::test_native_boolean_chain_preserves_sql_precedence - Python route.
- **State:** unimplemented. Graph expression views are Phase 6 (plan 269); no Rust graph adapter
- **Closure:** Phase 6 probe tests on the Rust route
- **History:** 2026-11-01 03:40 AEDT created as unimplemented (Stage 0 draft).

### L-022: Diagnostic codes, messages, positions and order kept

- **Source:** RustResolver-ImplementationPlan-DRAFT.md 134. **Rule:** R6. **Owning phase:** 6. **Closing stage:** later.
- **Shape:** report diagnostics for baseline programs on the Rust route. **Expected:** same code, message, file/line/column and report order as baseline. **Pending:** none.
- **Tests:** tests/test_diagnostic_output.py::DiagnosticOutputTests::test_semantic_errors_are_jsonl_without_plain_text_status - Python route format; native/resolver/tests/template_parity.rs::replay_separates_existing_setup_errors_from_diagnostics_added_by_a_query - replay codes only.
- **State:** unimplemented. No Rust report; template diagnostics carry code and position (native/resolver/src/templates/resolve.rs:176-187); no-match text lacks reasons (specializations.rs:735-743), a separate Phase 6 row per R2 instructions Stage 0 step 5
- **Closure:** Phase 6 report diagnostic parity
- **History:** 2026-11-01 03:40 AEDT created as unimplemented (Stage 0 draft).
- **History:** 2026-11-01, G6AU continuation approval: D-23 adopts one final first-provenance anchor and notes rule for scalar and captured actuals. Stage 3 preserves origins; this Phase 6 row closes complete positioning and rendering. D-21 removes only the redundant family-mismatch E_CONSTRAINT diagnostic, with D-14 still governing causal rejection. No state change.


### L-023: Inheritance cycles by instance identity: terminating recursion accepted; true repeat E_INHERITANCE_CYCLE

- **Source:** RustResolver-ImplementationPlan-DRAFT.md 142-143. **Rule:** R8. **Owning phase:** 5. **Closing stage:** later.
- **Shape:** C[N] inherits C[N-1] ending at a specialization; x.Base lookup; A inherits B inherits A; C[N] inherits C[N]. **Expected:** accepted; resolves; E_INHERITANCE_CYCLE; E_INHERITANCE_CYCLE (listed differences RustResolver-Phase0-Log.md:43-48). **Pending:** none.
- **Tests:** none yet.
- **State:** unimplemented. Inheritance not implemented in native/resolver/src/templates; Phase 5 (plan 263-266)
- **Closure:** Phase 5 tests for the four listed shapes
- **History:** 2026-11-01 03:40 AEDT created as unimplemented (Stage 0 draft).

### L-024: No crash: a panic never escapes to Python; it becomes E_INTERNAL; overflow prevented by R4

- **Source:** RustResolver-ImplementationPlan-DRAFT.md 144-146. **Rule:** R8. **Owning phase:** 6. **Closing stage:** later.
- **Shape:** panic injected in the resolver thread under a Python entry point. **Expected:** E_INTERNAL diagnostic; the process continues. **Pending:** none.
- **Tests:** tests/test_diagnostic_output.py::DiagnosticOutputTests::test_unexpected_validator_failure_is_machine_readable - Python validator E_INTERNAL contract.
- **State:** unimplemented. Template resolver not bound to Python (native/parser/src/lib.rs:183-186); native/resolver/src/stack.rs:23-35 maps a thread panic to an E_INTERNAL string, untested
- **Closure:** Phase 6 boundary test with an injected panic
- **History:** 2026-11-01 03:40 AEDT created as unimplemented (Stage 0 draft).

### L-025: Accepted form: F[] (empty bracket_arguments)

- **Source:** dev-docs/VariadicTemplates-ImplementationPlan-DRAFT.md 691. **Rule:** D1. **Owning phase:** 1. **Closing stage:** later.
- **Shape:** module U { alias A = F[]; }. **Expected:** Parses with one empty bracket_arguments; native CST equals Lark CST. **Pending:** none.
- **Tests:** tests/test_pack_syntax.py::PackSyntaxTests::test_accepted_forms_produce_their_roles - 'empty application' (line 25), role bracket_arguments; tests/test_pack_syntax.py::PackSyntaxTests::test_native_parser_matches_python_on_every_form - native CST equals Lark (skipped without the wheel); native/resolver/tests/data/templates/expansions.garns:empty - native parser accepts Outer[].Inner[] in the Rust suite.
- **State:** passed. tests/test_pack_syntax.py:25,75-78,85-89; run recorded at RustResolver-Gate0-Checkpoint.md:43-47 (Windows lane); the Mac checkout cannot run the reference (R2 line 47)
- **Closure:** Recorded Gate 0 run of the role and parity assertions
- **History:** 2026-11-01 03:40 AEDT created as passed (Stage 0 draft).

### L-026: Accepted form: [...Args] pack-formal headers

- **Source:** dev-docs/VariadicTemplates-ImplementationPlan-DRAFT.md 692. **Rule:** D1. **Owning phase:** 1. **Closing stage:** later.
- **Shape:** module Pairs[...Args]; specialize[...A, ...B] module F[Tuple[A...], Tuple[B...]] {}. **Expected:** pack_parameter for each pack formal; '[...' lexes as '[' then ELLIPSIS, never '...['; CSTs equal. **Pending:** none.
- **Tests:** tests/test_pack_syntax.py::PackSyntaxTests::test_accepted_forms_produce_their_roles - 'pack formal' (13), 'specialization with packs' (27-30), 'several packs in a specialization header' (31-34); tests/test_pack_syntax.py::PackSyntaxTests::test_native_parser_matches_python_on_every_form - parity on the same sources; native/resolver/tests/packs.rs::valid_pack_uses_are_accepted - native parse of pack headers, no diagnostics.
- **State:** passed. tests/test_pack_syntax.py:13,27-34,75-89; RustResolver-Gate0-Checkpoint.md:43-47; native/resolver/tests/packs.rs:29-50
- **Closure:** Recorded Gate 0 run of the role and parity assertions
- **History:** 2026-11-01 03:40 AEDT created as passed (Stage 0 draft).

### L-027: Accepted spellings Args..., ... Args, Args ..., Args...] (whitespace around the ellipsis is trivia)

- **Source:** dev-docs/VariadicTemplates-ImplementationPlan-DRAFT.md 693. **Rule:** D1. **Owning phase:** 1. **Closing stage:** later.
- **Shape:** F[Args...]; F[Args ...]; module F[... Args];. **Expected:** All parse; spaced forms give the same roles as unspaced ones; CSTs equal. **Pending:** none.
- **Tests:** tests/test_pack_syntax.py::PackSyntaxTests::test_accepted_forms_produce_their_roles - 'expansion' (15) covers Args... and Args...]; 'spaced ellipsis is trivia' (21) covers Args ...; tests/test_pack_syntax.py::PackSyntaxTests::test_native_parser_matches_python_on_every_form - parity for those sources.
- **State:** unverified. No '... Args' case in tests/test_pack_syntax.py:12-37 or any native/*/tests file (grep); RustResolver-Gate0-Checkpoint.md:43-44 claims every new form
- **Closure:** Role and parity case 'module F[... Args];' passes on the A-3 reference host (editing tests/ is outside the R2 change list)
- **History:** 2026-11-01 03:40 AEDT created as unverified (Stage 0 draft).

### L-028: Accepted form: Args...[0] in an argument list and in an evaluate(...) expression

- **Source:** dev-docs/VariadicTemplates-ImplementationPlan-DRAFT.md 694. **Rule:** D1. **Owning phase:** 1. **Closing stage:** later.
- **Shape:** F[Args...[0]]; module F[...Args] requires evaluate(Args...[0] == 1) {}. **Expected:** pack_index role in both positions; CSTs equal. **Pending:** none.
- **Tests:** tests/test_pack_syntax.py::PackSyntaxTests::test_accepted_forms_produce_their_roles - 'pack index in an expression' (23-24); 'pack index' (22) is an alias right-hand side, not an argument list; native/resolver/tests/packs.rs::valid_pack_uses_are_accepted - Use[Rest...[0]] accepted by the native parser, no role check.
- **State:** unverified. No role or parity case for the argument-list position (tests/test_pack_syntax.py:22-24); native acceptance only at native/resolver/tests/packs.rs:33
- **Closure:** Role and parity case 'F[Args...[0]]' passes
- **History:** 2026-11-01 03:40 AEDT created as unverified (Stage 0 draft).

### L-029: Accepted form: Box[Args]...[0]

- **Source:** dev-docs/VariadicTemplates-ImplementationPlan-DRAFT.md 695. **Rule:** D1. **Owning phase:** 1. **Closing stage:** later.
- **Shape:** F[Box[Args]...[0]]. **Expected:** pack_index over the elementwise pattern Box[Args]; CSTs equal. **Pending:** none.
- **Tests:** native/resolver/tests/packs.rs::valid_pack_uses_are_accepted - Use[Box[Rest]...[0]] accepted natively, no role check; native/resolver/tests/template_sources.rs::source_pack_indexing_builtins_and_elementwise_indexing_share_identities - Box[Args]...[1].Item resolves (native only).
- **State:** unverified. No Python role or parity case (tests/test_pack_syntax.py:12-37); native acceptance only (native/resolver/tests/packs.rs:33; template_sources.rs:551)
- **Closure:** Role and parity case 'F[Box[Args]...[0]]' passes
- **History:** 2026-11-01 03:40 AEDT created as unverified (Stage 0 draft).

### L-030: Accepted forms: C[N > 0] inside an expansion pattern, and A / Args...

- **Source:** dev-docs/VariadicTemplates-ImplementationPlan-DRAFT.md 696. **Rule:** D1. **Owning phase:** 1. **Closing stage:** later.
- **Shape:** F[C[N > 0]...]; F[A / Args...]. **Expected:** Both parse without grouping; pack_expansion spans the whole argument (A / Args); CSTs equal. **Pending:** none.
- **Tests:** tests/test_pack_syntax.py::PackSyntaxTests::test_accepted_forms_produce_their_roles - 'union pattern' (20) only; native/resolver/tests/packs.rs::valid_pack_uses_are_accepted - Tuple[A / Rest...] accepted natively.
- **State:** unverified. No C[N > 0]... case in tests/ or native/*/tests (grep); the union form is covered at tests/test_pack_syntax.py:20 and native/resolver/tests/packs.rs:33
- **Closure:** Role and parity case 'F[C[N > 0]...]' passes
- **History:** 2026-11-01 03:40 AEDT created as unverified (Stage 0 draft).

### L-031: Unaffected forms: M.enabled next to Args..., and .* wildcard suffixes

- **Source:** dev-docs/VariadicTemplates-ImplementationPlan-DRAFT.md 697. **Rule:** D1. **Owning phase:** 1. **Closing stage:** later.
- **Shape:** module U { alias A = F[M.enabled, Args...]; } deployment D {authority Zones.Eu for app.*}. **Expected:** M.enabled stays a member step and .* stays WILDCARD_SUFFIX next to ELLIPSIS; CSTs equal. **Pending:** none.
- **Tests:** tests/test_static_path_admission.py::StaticPathCases::test_dynamic_lineage_remains_conservative_and_placement_wildcard_is_sibling - .* in both routes, with no pack nearby.
- **State:** unverified. No source combines M.enabled or .* with Args...; the existing-form evidence is 0 harness differences (RustResolver-Gate0-Checkpoint.md:45-47); '.*' exists only as the placement_path WILDCARD_SUFFIX (garns/grammar.lark:309,786), not in imports (19-20)
- **Closure:** Role and parity cases that mix M.enabled and .* with Args... pass
- **History:** 2026-11-01 03:40 AEDT created as unverified (Stage 0 draft).

### L-032: Typed[[]] and nested list literals [[1, 2]] still parse as before

- **Source:** dev-docs/VariadicTemplates-ImplementationPlan-DRAFT.md 698. **Rule:** D1. **Owning phase:** 1. **Closing stage:** later.
- **Shape:** module U { alias A = Typed[[]]; } alias B = [[1, 2]]. **Expected:** Typed applied to an empty list (one bracket_arguments); nested lists remain list literals. **Pending:** none.
- **Tests:** tests/test_pack_syntax.py::PackSyntaxTests::test_accepted_forms_produce_their_roles - 'empty list argument' (26), one bracket_arguments; tests/test_pack_syntax.py::PackSyntaxTests::test_native_parser_matches_python_on_every_form - parity for Typed[[]]; native/resolver/tests/data/templates/index_probes.garns:matrix - native nested literal [[M.offset], [1, 2]] evaluates (Text); tests/test_concepts_validity.py::PromotedValidityTests::test_nested_list_pending_types_refine_after_binding - Python nested list literals.
- **State:** passed. tests/test_pack_syntax.py:26,75-89; index_probes.garns:15 with index_probes.expected:8; 0 harness differences after the grammar change (RustResolver-Gate0-Checkpoint.md:45-47)
- **Closure:** Recorded Gate 0 role, parity and harness results
- **History:** 2026-11-01 03:40 AEDT created as passed (Stage 0 draft).

### L-033: Parse errors: spaced Args... [0], and ... in a call, list literal or record body

- **Source:** dev-docs/VariadicTemplates-ImplementationPlan-DRAFT.md 699-700. **Rule:** D1; section 3; section 7. **Owning phase:** 1. **Closing stage:** later.
- **Shape:** alias A = Args... [0]; F[Args... [0]]; f(x...); [x...]; record R {Args...}. **Expected:** A positioned parse error in both parsers for each form (plan 564-565, 834-836). **Pending:** none.
- **Tests:** tests/test_pack_syntax.py::PackSyntaxTests::test_rejected_forms_are_parse_errors - lines 40 and 42-44: spaced ...[, call, list literal, expression; tests/test_pack_syntax.py::PackSyntaxTests::test_native_parser_matches_python_on_every_form - native raises NativeSyntaxError.
- **State:** unverified. No record-body case (tests/test_pack_syntax.py:39-45); the tests use assertRaises only and check no error offsets (80-83, 90-92)
- **Closure:** A record-body case is added and error offsets are asserted in both parsers
- **History:** 2026-11-01 03:40 AEDT created as unverified (Stage 0 draft).

### L-034: Strict conflict-free grammar; byte-identical Python/native CST

- **Source:** dev-docs/VariadicTemplates-ImplementationPlan-DRAFT.md 703. **Rule:** D1. **Owning phase:** 1. **Closing stage:** later.
- **Shape:** garns/grammar.lark built strictly; the ACCEPTED and REJECTED sources of tests/test_pack_syntax.py. **Expected:** Zero LALR conflicts; native CST equals Lark CST; both parsers reject the same forms. **Pending:** none.
- **Tests:** tests/test_parser_normalization.py::ParserNormalizationTests::test_explicit_boundary_and_strict_grammar_conflicts - strict construction raises on a collision; tests/test_pack_syntax.py::PackSyntaxTests::test_native_parser_matches_python_on_every_form - parity on every listed D1 form; tests/test_native_parser.py::InstalledNativeTests::test_complete_document_parity_and_rejection - document parity.
- **State:** passed. Strict analysis on every parser build (garns/parser.py:70-74) and table export (tools/generate_native_parser.py:84-98); 0 conflicts, 1,375 rules, 2,936 states (RustResolver-Gate0-Checkpoint.md:43-47)
- **Closure:** Recorded Gate 0 strict build and parity run; forms missing from the parity set are tracked in their own rows
- **History:** 2026-11-01 03:40 AEDT created as passed (Stage 0 draft).

### L-035: Graph Pack view through Declaration.bindings and Declaration.arguments for concrete packs.

- **Source:** dev-docs/VariadicTemplates-ImplementationPlan-DRAFT.md 764; D6 291-302. **Rule:** D6; R6. **Owning phase:** 6. **Closing stage:** later.
- **Shape:** module Tuple[...Xs]{} create Tuple[Integer, Text] as t; create Tuple[] as e; walk the resolved graph. **Expected:** t.bindings pairs Xs with a Pack view (kind 'pack', elements with constant_value, length 2); one arguments entry per primary formal; e has length 0; nothing invented or truncated. **Pending:** none: pending packs never reach the graph (D6 291-292).
- **Tests:** none yet.
- **State:** unimplemented. No Pack view in garns/resolved_graph/api.py at c46fa30 (Declaration.bindings 49, arguments 63); no Rust graph adapter under native/ (Rust plan Phase 6, 268-271)
- **Closure:** Phase 6 adapter test walking the shape through the public API classes and asserting the Pack view fields
- **History:** 2026-11-01 03:40 AEDT created as unimplemented (Stage 0 draft).

### L-036: template_requirements reconstruction on variadic specializations.

- **Source:** dev-docs/VariadicTemplates-ImplementationPlan-DRAFT.md 764-765; variadic plan 669-670. **Rule:** D6; R6. **Owning phase:** 6. **Closing stage:** later.
- **Shape:** module Count[...Xs]; specialize[type H, ...T] module Count[H, T...] requires evaluate(pack_length[T...] >= 0){}; create Count[Integer, Text] as c. **Expected:** c.template_requirements gives family then local requirement views in checking order, with H and the T pack bound. **Pending:** none.
- **Tests:** none yet.
- **State:** unimplemented. api.py:52-55 defaults to (); only the Python adapter implements it (adapter.py:63); no Rust graph adapter at c46fa30
- **Closure:** Phase 6 adapter test asserting the requirement views and their pack bindings
- **History:** 2026-11-01 03:40 AEDT created as unimplemented (Stage 0 draft).

### L-037: Database-free suite and template acceptance suite unchanged except listed, reasoned expectation updates

- **Source:** dev-docs/VariadicTemplates-ImplementationPlan-DRAFT.md 808-809. **Rule:** R3. **Owning phase:** Gate C. **Closing stage:** later.
- **Shape:** python tools/run_tests.py and tests/test_template_acceptance.py through the Rust entry points. **Expected:** All pass; every changed expectation listed with its reason (R8, P0-1, retired candidate route, depth pins). **Pending:** none.
- **Tests:** tools/run_tests.py (database-free suite, Python); tests/test_template_acceptance.py (template acceptance suite named at TEMPLATES.md:243-244).
- **State:** unverified. Entry points still run the Python resolver; switch-over is Phase 7 (dev-docs/RustResolver-ImplementationPlan-DRAFT.md:273-275); suites recorded only at the Phase 0 baseline (dev-docs/RustResolver-Gate0-Checkpoint.md:36-39)
- **Closure:** Gate C run of both suites on the Rust entry points with a listed-difference file and no unlisted change
- **History:** 2026-11-01 03:40 AEDT created as unverified (Stage 0 draft).

### L-038: Misplaced ... and a spaced ... [ are parse errors with the existing positioned syntax diagnostics

- **Source:** dev-docs/VariadicTemplates-ImplementationPlan-DRAFT.md 564-565. **Rule:** section 3; D1. **Owning phase:** 1. **Closing stage:** later. Departs from default: Not in defaults; grammar is plan Phase 1 (plan 224-229), like 5.1.
- **Shape:** f(x...); [x...]; evaluate(x... == 1); record body field x...; Args... [0]. **Expected:** Positioned syntax diagnostic, the same in Python and native parsers. **Pending:** none.
- **Tests:** tests/test_pack_syntax.py::PackSyntaxTests::test_rejected_forms_are_parse_errors (raises); tests/test_pack_syntax.py::PackSyntaxTests::test_native_parser_matches_python_on_every_form (native raises).
- **State:** unverified. REJECTED (tests/test_pack_syntax.py:39-45) has no record-body form; tests assert only that parsing raises (tests/test_pack_syntax.py:80-92), not the position
- **Closure:** native/resolver test (like native/resolver/tests/packs.rs:85-91) asserting a positioned syntax error for every shape
- **History:** 2026-11-01 03:40 AEDT created as unverified (Stage 0 draft).

### L-039: Expansion outside bracket arguments (calls, list literals, bodies, expressions) is a parse error

- **Source:** dev-docs/VariadicTemplates-ImplementationPlan-DRAFT.md 834. **Rule:** section 7; D1. **Owning phase:** 1. **Closing stage:** later. Departs from default: Not in defaults; grammar is plan Phase 1 (plan 224-229), like 5.1.
- **Shape:** f(x...); [x...]; record R { x... }; evaluate(x... == 1). **Expected:** Positioned parse error in Python and native parsers. **Pending:** none.
- **Tests:** tests/test_pack_syntax.py::PackSyntaxTests::test_rejected_forms_are_parse_errors (call, list literal, expression); tests/test_pack_syntax.py::PackSyntaxTests::test_native_parser_matches_python_on_every_form (native).
- **State:** unverified. REJECTED (tests/test_pack_syntax.py:39-45) has no body form; tests assert only that parsing raises
- **Closure:** native/resolver test asserting a positioned syntax error in each context, including a record body
- **History:** 2026-11-01 03:40 AEDT created as unverified (Stage 0 draft).

### L-040: Whitespace inside ...[ is a parse error

- **Source:** dev-docs/VariadicTemplates-ImplementationPlan-DRAFT.md 836. **Rule:** section 7; D1. **Owning phase:** 1. **Closing stage:** later. Departs from default: Not in defaults; grammar is plan Phase 1 (plan 224-229), like 5.1.
- **Shape:** module U { alias A = Args... [0]; }. **Expected:** Positioned parse error in both parsers; Args...[0] is the only spelling. **Pending:** none.
- **Tests:** tests/test_pack_syntax.py::PackSyntaxTests::test_rejected_forms_are_parse_errors (raises); tests/test_pack_syntax.py::PackSyntaxTests::test_native_parser_matches_python_on_every_form (native raises).
- **State:** unverified. Listed in REJECTED (tests/test_pack_syntax.py:40); position not asserted
- **Closure:** Assert the syntax diagnostic position in a native/resolver test
- **History:** 2026-11-01 03:40 AEDT created as unverified (Stage 0 draft).

### L-041: Fold expressions have no syntax and give an ordinary parse error

- **Source:** dev-docs/VariadicTemplates-ImplementationPlan-DRAFT.md 837. **Rule:** section 7; D5. **Owning phase:** 1. **Closing stage:** later. Departs from default: Not in defaults; grammar is plan Phase 1 (plan 224-229), like 5.1.
- **Shape:** module F[...Xs] requires evaluate((Xs + ...) > 0) {}. **Expected:** Ordinary positioned parse error; no fold node. **Pending:** none.
- **Tests:** tests/test_pack_syntax.py::PackSyntaxTests::test_rejected_forms_are_parse_errors (nearest: x... in an expression).
- **State:** unverified. No fold-shaped source in REJECTED (tests/test_pack_syntax.py:39-45)
- **Closure:** Positioned syntax-error test for fold shapes
- **History:** 2026-11-01 03:40 AEDT created as unverified (Stage 0 draft).

### L-042: Runtime variadic functions or predicates and packs in function parameters have no syntax

- **Source:** dev-docs/VariadicTemplates-ImplementationPlan-DRAFT.md 838. **Rule:** section 7. **Owning phase:** 1. **Closing stage:** later. Departs from default: Not in defaults; grammar is plan Phase 1 (plan 224-229), like 5.1.
- **Shape:** module U { predicate P(...xs:Integer) = true }. **Expected:** Positioned parse error; functions gain no template headers. **Pending:** none.
- **Tests:** tests/test_pack_syntax.py::PackSyntaxTests::test_rejected_forms_are_parse_errors (nearest: x... in call arguments).
- **State:** unverified. REJECTED covers a call argument f(x...) but no parameter-list pack (tests/test_pack_syntax.py:42)
- **Closure:** Positioned syntax-error test for a pack in a predicate or function parameter list
- **History:** 2026-11-01 03:40 AEDT created as unverified (Stage 0 draft).

### L-043: Named template arguments and skip markers have no syntax

- **Source:** dev-docs/VariadicTemplates-ImplementationPlan-DRAFT.md 839. **Rule:** section 7; D2. **Owning phase:** 1. **Closing stage:** later. Departs from default: Not in defaults; grammar is plan Phase 1 (plan 224-229), like 5.1.
- **Shape:** F[B = Text]; F[, Integer]. **Expected:** Positioned parse errors; binding stays positional (VariadicTemplates-DRAFT.md 251-254). **Pending:** none.
- **Tests:** none yet.
- **State:** unverified. No test of either form in tests/test_pack_syntax.py or native/resolver/tests
- **Closure:** Positioned syntax-error tests for both forms
- **History:** 2026-11-01 03:40 AEDT created as unverified (Stage 0 draft).

### L-044: Qualifier or type-ascription syntax does not exist (D7)

- **Source:** dev-docs/VariadicTemplates-ImplementationPlan-DRAFT.md 840. **Rule:** section 7; D7. **Owning phase:** 1. **Closing stage:** later. Departs from default: Not in defaults; grammar is plan Phase 1 (plan 224-229), like 5.1.
- **Shape:** module Pack[...Xs] {}; Pack[[] : list[Integer]]. **Expected:** Positioned parse error; Typed[[]].V is the supported spelling. **Pending:** none.
- **Tests:** native/resolver/tests/template_sources.rs::a_pack_capture_cannot_infer_an_empty_list_type_from_a_later_consumer (untyped [] errors).
- **State:** unverified. No ascription-shaped parse test; the related semantic test covers only the untyped element (native/resolver/tests/template_sources.rs:440-451)
- **Closure:** Positioned syntax-error test for an ascription shape
- **History:** 2026-11-01 03:40 AEDT created as unverified (Stage 0 draft).

### L-045: Separate creations stay separate instances

- **Source:** dev-docs/VariadicTemplates-ImplementationPlan-DRAFT.md 855. **Rule:** section 8. **Owning phase:** 5. **Closing stage:** later. Departs from default: Not in defaults; create is plan Phase 5 (plan 263-266).
- **Shape:** module Use[type V] {}; create Use[Integer] as a; create Use[Integer] as b. **Expected:** Two distinct instances (creation path in identity, Rust plan 168-171); one instance reached twice compares equal. **Pending:** none.
- **Tests:** native/resolver/tests/templates.rs::instance_identity_includes_creation_surface_and_role_owner (kernel key); native/resolver/tests/prototype.rs::equal_instances_share_one_identity (prototype merges two creations; not production).
- **State:** unverified. Only the kernel key test (native/resolver/tests/templates.rs:443-470); source create is Phase 5; the Gate 0 prototype asserts one instance for two creations (native/resolver/tests/prototype.rs:91-102)
- **Closure:** Phase 5 source test with two creations giving distinct instance identities
- **History:** 2026-11-01 03:40 AEDT created as unverified (Stage 0 draft).

### L-046: Separate creations of one pack application stay separate instances

- **Source:** dev-docs/VariadicTemplates-DRAFT.md 407-408. **Rule:** Section 8 (variadic plan 855); Rust plan 168-171. **Owning phase:** 5. **Closing stage:** later. Departs from default: Defaults silent; Rust plan 263-266 assigns create to Phase 5.
- **Shape:** create Arguments[Integer, "x"] as a; create Arguments[Integer, "x"] as b. **Expected:** Two instances with distinct creation paths sharing the applied definition. **Pending:** none.
- **Tests:** native/resolver/tests/templates.rs::instance_identity_includes_creation_surface_and_role_owner (kernel identity key only).
- **State:** unimplemented. No create resolution: Store::instance and Store::creation have no production callers (templates/model.rs:529, 544 at c46fa30); create_decl is only collected (declarations/syntax.rs:19)
- **Closure:** Phase 5 source test with two creations
- **History:** 2026-11-01 03:40 AEDT created as unimplemented (Stage 0 draft).

### L-047: Strict conflict-free grammar for the pack syntax

- **Source:** dev-docs/VariadicTemplates-DRAFT.md 409-410. **Rule:** D1 (variadic plan 111-113); 5.1 (variadic plan 703). **Owning phase:** 1. **Closing stage:** later.
- **Shape:** garns/grammar.lark with the D1 rules, generated by tools/generate_native_parser.py under strict LALR. **Expected:** Zero LALR conflicts; strict Python make_parser; native table regenerated. **Pending:** none.
- **Tests:** tests/test_parser_normalization.py::ParserNormalizationTests::test_explicit_boundary_and_strict_grammar_conflicts (strict mode rejects a conflicting grammar); tests/test_pack_syntax.py::PackSyntaxTests::test_accepted_forms_produce_their_roles (real grammar builds and parses pack forms).
- **State:** unverified. Gate 0 recorded strict LALR, zero conflicts, 1,375 rules, 2,936 states (RustResolver-Gate0-Checkpoint.md:43-47); Python evidence, no Rust test; Gate 0 review running
- **Closure:** Gate 0 verdict accepting the Phase 1 grammar evidence
- **History:** 2026-11-01 03:40 AEDT created as unverified (Stage 0 draft).

### L-048: Matching Python/native CST documents and syntax diagnostics for pack forms

- **Source:** dev-docs/VariadicTemplates-DRAFT.md 409-410. **Rule:** D1; 5.1 (variadic plan 703). **Owning phase:** 1. **Closing stage:** later.
- **Shape:** ACCEPTED and REJECTED forms of tests/test_pack_syntax.py through Lark and the native parser. **Expected:** Byte-identical documents; each rejected form fails in both parsers at the same position. **Pending:** none.
- **Tests:** tests/test_pack_syntax.py::PackSyntaxTests::test_native_parser_matches_python_on_every_form (documents equal; native raises on rejected forms); tests/test_native_parser.py::InstalledNativeTests::test_native_fingerprint_and_error_positions (positions, non-pack sources).
- **State:** unverified. Rejected pack forms compare only that both raise, not positions (tests/test_pack_syntax.py:86-92); skipped without the native wheel; Gate 0 recorded the pass (RustResolver-Gate0-Checkpoint.md:43-47). Semantic parity for existing programs is R3
- **Closure:** Python test comparing rejected-form positions in both parsers, run on the reference host
- **History:** 2026-11-01 03:40 AEDT created as unverified (Stage 0 draft).

### L-049: Positioned parse errors for invalid ellipsis placement

- **Source:** dev-docs/VariadicTemplates-DRAFT.md 409-410. **Rule:** D1 (variadic plan 81-92); section 7 (variadic plan 834, 836); 5.1 (variadic plan 699-700). **Owning phase:** 1. **Closing stage:** later.
- **Shape:** f(x...), [x...], evaluate(x... == 1), Args... [0], and ... in a record body. **Expected:** Positioned syntax error at the offending token in both parsers. **Pending:** none.
- **Tests:** tests/test_pack_syntax.py::PackSyntaxTests::test_rejected_forms_are_parse_errors (failure only); native/resolver/tests/packs.rs::a_pack_default_is_a_parse_error (pack default, no position).
- **State:** unverified. Positions not asserted; record-body case missing from REJECTED (tests/test_pack_syntax.py:39-45)
- **Closure:** Tests asserting each position, record body included
- **History:** 2026-11-01 03:40 AEDT created as unverified (Stage 0 draft).

### L-050: Grammar: [] for one-argument type_arguments; Args... beside M.enabled/./whitespace/closing delimiters; strict LALR, native/Python CST parity

- **Source:** dev-docs/VariadicTemplates-DRAFT.md 438-440. **Rule:** D1 (variadic plan 5.1). **Owning phase:** 1. **Closing stage:** later.
- **Shape:** F[]; F[M.enabled, Args...]; F[Args..., M.enabled]; F[Args...].enabled; F[Args ...]; module F[... Args]; Args...[0].enabled; Args... [0] rejected. **Expected:** Each accepted form has its CST roles and a byte-identical native/Lark CST; Args... [0] is a positioned parse error; the grammar builds strictly with zero conflicts. **Pending:** none.
- **Tests:** tests/test_pack_syntax.py::PackSyntaxTests::test_accepted_forms_produce_their_roles - F[], Args..., Args ...; no M.enabled-adjacent or '... Args' form; tests/test_pack_syntax.py::PackSyntaxTests::test_rejected_forms_are_parse_errors - Args... [0], empty formal header; tests/test_pack_syntax.py::PackSyntaxTests::test_native_parser_matches_python_on_every_form - CST parity; skipped without the native wheel; tests/test_parser_normalization.py::ParserNormalizationTests::test_explicit_boundary_and_strict_grammar_conflicts - strict collision check on a toy grammar; native/resolver/tests/packs.rs::valid_pack_uses_are_accepted - native parser accepts pack forms.
- **State:** unverified. ACCEPTED list tests/test_pack_syntax.py:12-37 lacks M.enabled-adjacent and '... Args' forms (variadic plan 693, 697); strict LALR enforced at garns/parser.py:69-74 and tools/generate_native_parser.py:89-99; RustResolver-Gate0-Checkpoint.md 43-47 records zero conflicts and parity on Windows. No Lark in this checkout (R2 47). Scratch native parse probe accepts every form and rejects Args... [0].
- **Closure:** Add the missing forms to test_pack_syntax.py and run it with the native wheel on the A-3 reference host, recording the pass and the table's conflict count.
- **History:** 2026-11-01 03:40 AEDT created as unverified (Stage 0 draft).

### L-051: Public Pack graph views from bindings and arguments.

- **Source:** dev-docs/RustResolver-Phase3-Log.md 281. **Rule:** D6. **Owning phase:** 6. **Closing stage:** later.
- **Shape:** module Tuple[...Xs] {} create Tuple[Integer, Text] as t; inspect t Declaration.bindings and arguments. **Expected:** Pack view with kind pack, ordered elements and length; one entry per primary formal (D6 291-302).. **Pending:** pending packs never reach the graph.
- **Tests:** none yet.
- **State:** unimplemented. No graph adapter or Pack view in native/ (Phase 6, plan 268-271); hold Phase3-Log.md:288-289.
- **Closure:** Phase 6 graph tests for Pack views, passing.
- **History:** 2026-11-01 03:40 AEDT created as unimplemented (Stage 0 draft).

### L-052: Ownership-dependent services used by template results (owned creation, roles, components).

- **Source:** dev-docs/RustResolver-Phase3-Log.md 281. **Rule:** other: plan Phase 5 (263-266). **Owning phase:** 5. **Closing stage:** later.
- **Shape:** template results through component or surface constraints and owner-specific IdentityRole constraints. **Expected:** Reference identities for owner-specific results.. **Pending:** none.
- **Tests:** none yet.
- **State:** unimplemented. Later-phase replay rows are unavailable or E_MEMBER (Phase3-Log.md:305-307); no Phase 5 service in native/resolver.
- **Closure:** Phase 5 ledger rows pass.
- **History:** 2026-11-01 03:40 AEDT created as unimplemented (Stage 0 draft).
- **History:** 2026-11-01, G6AU continuation approval: D-26 assigns the component/projection subcases of P3-211 here, still open. Require direct scalar-versus-captured tests once these services exist; retain exact replay record IDs and the remaining Gate A subcases. No state change.


### L-053: 'no matching implementation' message text carries the rejection reasons as the reference joins them

- **Source:** dev-docs/RustResolver-ImplementationPlan-DRAFT.md R3 87-101; R6 134. **Rule:** R3, R6. **Owning phase:** 6. **Closing stage:** later. Departs from default: Phase 3 if the operator moves it at Checkpoint 1.
- **Shape:** a declaration-only family whose candidates all reject. **Expected:** E_NO_SPECIALIZATION 'no matching implementation for F: reason; reason' (specialization.py:401-406). **Pending:** none.
- **Tests:** none yet.
- **State:** unimplemented. Rust message omits the reasons (specializations.rs:735-743)
- **Closure:** the Phase 6 report and diagnostic comparison shows no message difference
- **History:** 2026-11-01 03:40 AEDT created as unimplemented (Stage 0 draft).
- **History:** 2026-11-01, G6AU continuation approval: D-19 includes the case with registered specializations all rejected and a false primary requirement; retain its reason in Phase 3 and render compatible text here. The primary-only requirement case is unchanged. No state change.




## Added obligations under D-26, 1 November 2026

These are **added rows**, not progress against the frozen populations: Phase 4 remains 46 frozen plus 1 added (47 current); Later phases remain 53 frozen plus 1 added (54 current). Both added rows are unimplemented and close later. No frozen row has been marked passed or removed. Existing L-052 owns the component/projection subcases without an added row.

### P4-047: Callable-signature support deferred from the Phase 3 expression seam

- **Source and authority:** D-26(a), approved in G6AU 1 November 2026; T-S16; RustResolver implementation plan Phase 4. **Owning phase:** 4. **Closing stage:** later.
- **Shape and expected:** `supports(call)` uses callable signature typing and preserves hard/soft/pending behavior and independent validation; unknown arguments recheck when concrete.
- **State:** unimplemented; no completion claimed by the phase assignment.
- **Evidence inventory:** `target/rust-takeover-01a19126/g6au-decision-evidence/d26-call-argument-observations.tsv` lists 39 observed true permission events/records, not the complete callable-query population. Stage 5 must list every affected accepted-record index and service before reporting it as deferred. Keep the 458-record inventory and its predicates unchanged.
- **Closure:** direct callable-support source cases and the affected contextual records match the approved expectation or a named approved difference. P3-162/P3-215's supported scalar/pack-element checks remain Gate A.
- **History:** 2026-11-01 added by operator decision D-26, unimplemented.

### L-054: Inherited member ambiguity deferred from P3-203

- **Source and authority:** D-26(a), approved in G6AU 1 November 2026; P3-203/T-L104; plan Phase 5 inheritance. **Owning phase:** 5. **Closing stage:** later.
- **Shape and expected:** two inherited members with no unique selection give the required positioned ambiguity diagnostic and related origins; unambiguous inherited access succeeds.
- **State:** unimplemented; the inheritance service is absent from the current resolver.
- **Closure:** direct inherited-ambiguity and unambiguous controls once inheritance exists, plus exact affected replay record IDs. P3-203's lexical shadowing and declaration/import duplicate checks remain Gate A.
- **History:** 2026-11-01 added by operator decision D-26, unimplemented.
