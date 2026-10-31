# Rust resolver Phase 3 acceptance ledger

Status: **FROZEN at Checkpoint 1, 1 November 2026, 05:21 AEDT** (operator decision in RustResolver-DecisionRequests.md; drafted in Stage 0). This ledger holds every Gate A row: Phase 3 rows and the Phase 2 declaration-time rows (owning phase 2). Row totals freeze at Checkpoint 1, when the operator accepts or amends owning phases and closing stages. Rows are append-only; every state change is a dated history line with evidence and authority. Owning-phase defaults follow revision 2, Stage 0 step 6; departures are stated per row.

## Totals

| Phase 3 | Rows |
|---|---|
| All | 242 |
| State: passed | 33 |
| State: failing | 21 |
| State: unimplemented | 35 |
| State: unverified | 152 |
| State: blocked | 1 |
| Closing stage 2 | 4 |
| Closing stage 3 | 28 |
| Closing stage 4 | 2 |
| Closing stage 5 | 1 |
| Closing stage 6 | 206 |
| Closing stage later | 1 |

## Seeding sources

| Source | Items in source | Rows drafted | Unmapped items |
|---|---|---|---|
| Plan section 6 and R1-R8 | 41 | 50 | R2 line 82 (wall clock at most 6x per 4x): not a separate behavior; folded into the expected value and state of every R2 dimension row; R2 lines 83-84 (documented exception tested against its expected growth): folded into the R2 matching-specializations row and the R1 pairwise-ambiguity row; R2 line 85 (R2 tests run in the normal suite): folded into every R2 row; at c46fa30 no test is #[ignore] (export run: 140 passed, 0 ignored) |
| Variadic plan 5.1 and 5.2 | 20 | 31 | none |
| Variadic plan 5.3 and 5.4 (with H6) | 21 | 59 | none |
| Variadic plan 5.5 and 5.6 (with H1, H2) | 26 | 37 | D4 ordering table rows (plan 212-220, 7 rows): no rows drafted here and not counted in items_in_source; they are already the 5.3 item at plan 722 ('The seven D4 table rows'), owned by the 5.3 source.; Coverage note, not a 5.5/5.6 item: H2 result contracts (plan 418-420) have no 5.5/5.6 bullet, but Stage 6 names them; existing test native/resolver/tests/template_sources.rs::family_result_surfaces_bind_the_formals_completed_arguments_including_packs. The assembler should confirm another seed covers them. |
| Variadic plan 5.7-5.9, sections 3, 7 and 8 | 41 | 51 | 5.7 line 790 (the depth setting and its general tests belong to Rust plan R4) is a scope pointer, not an acceptance item, and is not counted; R4 depth rows come from Rust plan section 6 |
| Draft minimum acceptance examples | 11 | 41 | none |
| Draft amendment-specific closure cases | 10 | 10 | none |
| Hold assessment and Phase 4 remaining work | 24 | 47 | Phase4-Log.md 508, the remaining definition/body/rollback/adapter/depth work. Definition-time validation maps to the 275 and 278 rows, and rollback has its own row. Body barriers are Stage 3 closure case 7. The graph adapter and CLI are Phase 6, and production depth is R4/Stage 7; both are seeded from plan section 6. No separate row was made here. |

Drafting notes, as each drafter reported its reading of the source:

- **Plan section 6 and R1-R8:** RustResolver-ImplementationPlan-DRAFT.md section 6 Acceptance (282-293) with R1 (46-63), R2 (65-85), R3 (87-101), R4 (103-116), R5 (118-121), R6 (123-134), R8 (139-146); code and tests read at member commit c46fa30 (git archive export; suite run on that export: 140 passed, 0 ignored, 1 Nov 2026)
- **Variadic plan 5.1 and 5.2:** /Volumes/projects/limbo/garns-wz/garns/dev-docs/VariadicTemplates-ImplementationPlan-DRAFT.md sections 5.1 Grammar (688-703) and 5.2 Expansion (705-718), read with D1 (57-113) and D3 (132-166). 20 leaf bullets counted; the container bullets at 690 and 712 are headers covered by their sub-bullets. D3's receiver and parse-error restrictions are mapped to the 5.2:713-715 and 5.1:699-700 rows instead of being repeated. Code read from the working tree, which matches c46fa30 for native/, tools/ and tests/ (git diff --stat c46fa30 is empty). The untracked native/resolver/tests/reproductions.rs is not cited. No tests were run.
- **Variadic plan 5.3 and 5.4 (with H6):** dev-docs/VariadicTemplates-ImplementationPlan-DRAFT.md section 5.3 Ordering (720-730) and 5.4 Indexing and builtins (732-758), read with D4 (168-229), D5 (231-264), H6 (508-555). Item count 21 = 5 bullets (5.3) + 10 top-level bullets (5.4) + 6 H6 sub-bullets (749-757). H6 is split into 5 contexts x 6 case groups. 'Requires clause' is read as a specialization's own requires; 'guard' as a primary's requires / requires all. Scratch probes (not in repo) built against a git-archive snapshot of c46fa30: /private/tmp/claude-501/-Volumes-projects-limbo-garns-wz/21c7da24-f4c0-46fc-a29c-eb0ec52aada9/scratchpad/probe/src/main.rs, results /private/tmp/claude-501/-Volumes-projects-limbo-garns-wz/21c7da24-f4c0-46fc-a29c-eb0ec52aada9/scratchpad/probe-c46-results.txt
- **Variadic plan 5.5 and 5.6 (with H1, H2):** dev-docs/VariadicTemplates-ImplementationPlan-DRAFT.md sections 5.5 (760-765) and 5.6 (767-786), read with D6 (266-302), D7 (304-312), D8 (314-326), H1 (328-352) and the H2 worked-outcome table (429-443); code and tests read at member commit c46fa30 (git archive snapshot, no #[ignore] in the tree)
- **Variadic plan 5.7-5.9, sections 3, 7 and 8:** dev-docs/VariadicTemplates-ImplementationPlan-DRAFT.md: 5.7 Limits (788-796), 5.8 Elaboration seam (798-804), 5.9 Regression (806-809), section 3 diagnostics (557-573), section 7 excluded-by-design forms (824-841), section 8 unchanged behavior (843-855)
- **Draft minimum acceptance examples:** dev-docs/VariadicTemplates-DRAFT.md "Minimum acceptance examples" (lines 392-411)
- **Draft amendment-specific closure cases:** dev-docs/VariadicTemplates-DRAFT.md lines 413-440, "Amendment-specific closure cases"
- **Hold assessment and Phase 4 remaining work:** Hold assessment in dev-docs/RustResolver-Phase3-Log.md: map 273-281 (one row per remaining-evidence clause), E_PACK_DEFAULT 289-291, defects 301-302, projection gaps 303-304, setup programs 313-315. Phase 4 remaining work in dev-docs/RustResolver-Phase4-Log.md (505-509, 538-540, with 281-286 and 419-421), and second review P2-1 in dev-docs/RustResolver-ConvergenceReview-20261101.md 442-449. Items counted: 7 map rows, 3 defect queries, 2 projection rows, 1 setup set, 1 E_PACK_DEFAULT, 10 Phase 4 items. Read at c46fa30 with git show and git grep; replay evidence from target/rust-takeover-01a19126.

Rows are counted across both ledgers. Reserved rows come from the targeted review and revision 2: P3-001 to P3-003 (F1-F3), P3-004 to P3-010 (the Stage 3 closure cases), P3-011 to P3-013 (Stage 2 deliverables) and P3-014 (Stage 5 contextual replay).

## Rows

### P3-001: F1: a provably inapplicable candidate must not soften an independent E_MEMBER

- **Source:** dev-docs/RustResolver-ConvergenceReview-2026-11-01.md 52-90. **Rule:** P0-1 rule 1; causal principle. **Owning phase:** 3. **Closing stage:** 3.
- **Shape:** Choose[Present] with a supports(Selected[Integer, M].Key) guard and two inapplicable Selected candidates. **Expected:** hard E_MEMBER 'Selected has no member Key' at 6:43 in every candidate order. **Pending:** none.
- **Tests:** native/resolver/tests/reproductions.rs::f1_inapplicable_candidates_cannot_soften_an_independent_member_error (held behind #[ignore]).
- **State:** failing. reproduced 03:12: the two-candidate variant resolves
- **Closure:** the test passes un-ignored in the normal suite
- **History:** 2026-11-01 03:40 AEDT created as failing (Stage 0 draft). 2026-11-01 06:17 AEDT note, no state change: the closure must also un-ignore the five held-back P3-001 tests in tests/reproductions.rs (D3, P13A, P17b, R1, program 451) and add one for P17 (E_ARGUMENT_KIND 7:59), per both Stages 2-4 re-reviews; un-ignoring the F1 test alone does not close it.
- **History:** 2026-11-01, G6AU continuation approval: D-12 decided; Final closure restores all six held correctness tests and adds P17; acceptance of containment does not close this row.
- **History:** 2026-11-01, G6AU-S3-1 implementation checkpoint: The slice 1 candidate restores the six formerly ignored correctness tests in native/resolver/tests/reproductions.rs (F1, D3, P13A, P17b, R1 and program 451) as normal tests and adds p3_001_p17_later_independent_kind_error_stays_hard. All pass in the final affected-suite run. Parent review and the covered contextual comparison remain open, so this is implementation evidence, not acceptance closure. Acceptance state unchanged.


### P3-002: F2: first lookups of distinct earlier defaults stay linear

- **Source:** dev-docs/RustResolver-ConvergenceReview-2026-11-01.md 92-133. **Rule:** R1, R2. **Owning phase:** 3. **Closing stage:** 4.
- **Shape:** F2 generator: Target with n A-defaults and n B-defaults naming distinct A formals, inside supports(Target[]). **Expected:** causal and semantic lookup work within 4.5x per fourfold increase. **Pending:** none.
- **Tests:** native/resolver/tests/reproductions.rs::f2_distinct_earlier_defaults_keep_causal_lookup_linear (held behind #[ignore]).
- **State:** passed. tests/reproductions.rs::f2_distinct_earlier_defaults_keep_causal_lookup_linear and tests/environments.rs pass in the normal suite; semantic, causal and retained work 3.96-4.00x per fourfold increase.
- **Closure:** the test passes un-ignored in the normal suite, with semantic lookup counted too
- **History:** 2026-11-01 03:40 AEDT created as failing (Stage 0 draft). 2026-11-01 06:17 AEDT failing to passed: tests/reproductions.rs::f2_distinct_earlier_defaults_keep_causal_lookup_linear and tests/environments.rs pass in the normal suite; semantic, causal and retained work 3.96-4.00x per fourfold increase; accepted at garns 0676d3c after RustResolver-Stages2-4-ReviewCode-1.md and RustResolver-Stages2-4-ReviewState-1.md both reported GO (fresh reviewers, round 2); lane-owner clean-snapshot check 165 passed, 0 failed, replay byte-identical; authority: revision 2 Stage 4 exit evidence.

### P3-003: F3: a fixed family-signature decision is type evidence, not value evidence

- **Source:** dev-docs/RustResolver-ConvergenceReview-2026-11-01.md 135-172. **Rule:** P0-1 rule 1; facet projection. **Owning phase:** 3. **Closing stage:** 2.
- **Shape:** Choose[Box] with supports(Selected[F].Key) where Selected's only candidate takes module G[type T]. **Expected:** hard E_MEMBER. **Pending:** none.
- **Tests:** native/resolver/tests/reproductions.rs::f3_fixed_family_signature_keeps_the_missing_member_hard (held behind #[ignore]).
- **State:** passed. tests/reproductions.rs::f3_fixed_family_signature_keeps_the_missing_member_hard passes in the normal suite.
- **Closure:** the test passes un-ignored in the normal suite
- **History:** 2026-11-01 03:40 AEDT created as failing (Stage 0 draft). 2026-11-01 06:17 AEDT failing to passed: tests/reproductions.rs::f3_fixed_family_signature_keeps_the_missing_member_hard passes in the normal suite; accepted at garns 0676d3c after RustResolver-Stages2-4-ReviewCode-1.md and RustResolver-Stages2-4-ReviewState-1.md both reported GO (fresh reviewers, round 2); lane-owner clean-snapshot check 165 passed, 0 failed, replay byte-identical; authority: revision 2 Stage 2 exit evidence.
- **History:** 2026-11-01, G6AU continuation approval: D-14 decided; Apply the qualified approved ruling(s) to the expectation and closure test; earlier source observations remain historical. No test result or state change is implied.


### P3-004: No candidates, one rejection, several rejections, one viable, several viable with a unique winner, ambiguity, no implementation

- **Source:** dev-docs/RustResolver-ContinuationInstructions-PROPOSED-2026-11-01-R2.md Stage 3 closure case 1. **Rule:** causal principle; R2 Stage 3. **Owning phase:** 3. **Closing stage:** 3.
- **Shape:** Stage 3 slice 1 closure program, written with the slice. **Expected:** decision record and hard/soft classification as stated. **Pending:** as stated.
- **Tests:** none yet.
- **State:** unimplemented. Stage 3 not started
- **Closure:** Stage 3 slice 1 test passes in the normal suite
- **History:** 2026-11-01 03:40 AEDT created as unimplemented (Stage 0 draft).
- **History:** 2026-11-01, G6AU continuation approval: D-19 decided; Apply the qualified approved ruling(s) to the expectation and closure test; earlier source observations remain historical. No test result or state change is implied.
- **History:** 2026-11-01, G6AU-S3-1 implementation checkpoint: New native/resolver/tests/selection_records.rs::p3_004_selection_outcomes_do_not_depend_on_candidate_order covers the slice 1 outcomes; p3_004_rejection_record_construction_and_projection_have_linear_work measures 64/256 inapplicable candidates. Matching unit tests retain decisive properties, repeated capture sites, shared tails, hard failures and one semantic traversal. Slice 3 primary-requirement/guard details, parent review and contextual comparison remain. Acceptance state unchanged.


### P3-005: Decisive supplied input versus decisive closed input with an unused supplied sibling; fixed declared type or signature versus varying value

- **Source:** dev-docs/RustResolver-ContinuationInstructions-PROPOSED-2026-11-01-R2.md Stage 3 closure case 2. **Rule:** causal principle; R2 Stage 3. **Owning phase:** 3. **Closing stage:** 3.
- **Shape:** Stage 3 slice 1 closure program, written with the slice. **Expected:** decision record and hard/soft classification as stated. **Pending:** as stated.
- **Tests:** none yet.
- **State:** unimplemented. Stage 3 not started
- **Closure:** Stage 3 slice 1 test passes in the normal suite
- **History:** 2026-11-01 03:40 AEDT created as unimplemented (Stage 0 draft).
- **History:** 2026-11-01, G6AU-S3-1 implementation checkpoint: New native/resolver/tests/selection_records.rs::p3_005_one_semantic_selection_preserves_each_callers_failure_boundary and matching::recorded_failure_keeps_only_the_decisive_input_property pass in the slice 1 candidate. They are evidence for the current subset, not closure of later default/admission/guard proof cases. Acceptance state unchanged.


### P3-006: Adding, removing or reordering an inapplicable candidate, or replacing an unused argument, changes no unrelated hard or soft classification

- **Source:** dev-docs/RustResolver-ContinuationInstructions-PROPOSED-2026-11-01-R2.md Stage 3 closure case 3. **Rule:** causal principle; R2 Stage 3. **Owning phase:** 3. **Closing stage:** 3.
- **Shape:** Stage 3 slice 1 closure program, written with the slice. **Expected:** decision record and hard/soft classification as stated. **Pending:** as stated.
- **Tests:** none yet.
- **State:** unimplemented. Stage 3 not started
- **Closure:** Stage 3 slice 1 test passes in the normal suite
- **History:** 2026-11-01 03:40 AEDT created as unimplemented (Stage 0 draft).
- **History:** 2026-11-01, G6AU-S3-1 implementation checkpoint: New native/resolver/tests/selection_records.rs::p3_006_unused_argument_and_inapplicable_candidate_do_not_supply_a_cause and p3_006_dominated_candidates_do_not_lend_their_guard_dependence_to_the_winner pass. The dominated-candidate reference difference is in approved D-9; its Stage 5 population sizing remains open. Acceptance state unchanged.


### P3-007: Written scalar or default versus formed captured element; empty, one and many-element packs; shared tails; nested constructor captures

- **Source:** dev-docs/RustResolver-ContinuationInstructions-PROPOSED-2026-11-01-R2.md Stage 3 closure case 4. **Rule:** causal principle; R2 Stage 3. **Owning phase:** 3. **Closing stage:** 3.
- **Shape:** Stage 3 slice 3 closure program, written with the slice. **Expected:** decision record and hard/soft classification as stated. **Pending:** as stated.
- **Tests:** none yet.
- **State:** unimplemented. Stage 3 not started
- **Closure:** Stage 3 slice 3 test passes in the normal suite
- **History:** 2026-11-01 03:40 AEDT created as unimplemented (Stage 0 draft).

### P3-008: Non-deduced success, mismatch, pending and hard body failure; deferred applications, expansions, family completion and indexing rechecked when concrete

- **Source:** dev-docs/RustResolver-ContinuationInstructions-PROPOSED-2026-11-01-R2.md Stage 3 closure case 5. **Rule:** causal principle; R2 Stage 3. **Owning phase:** 3. **Closing stage:** 3.
- **Shape:** Stage 3 slice 3 closure program, written with the slice. **Expected:** decision record and hard/soft classification as stated. **Pending:** as stated.
- **Tests:** none yet.
- **State:** unimplemented. Stage 3 not started
- **Closure:** Stage 3 slice 3 test passes in the normal suite
- **History:** 2026-11-01 03:40 AEDT created as unimplemented (Stage 0 draft).

### P3-009: Same semantic instance through distinct callers, soft then hard and hard then soft, warm and cold, distinct capture sites, nested contexts

- **Source:** dev-docs/RustResolver-ContinuationInstructions-PROPOSED-2026-11-01-R2.md Stage 3 closure case 6. **Rule:** causal principle; R2 Stage 3. **Owning phase:** 3. **Closing stage:** 3.
- **Shape:** Stage 3 slice 2 closure program, written with the slice. **Expected:** decision record and hard/soft classification as stated. **Pending:** as stated.
- **Tests:** none yet.
- **State:** unimplemented. Stage 3 not started
- **Closure:** Stage 3 slice 2 test passes in the normal suite
- **History:** 2026-11-01 03:40 AEDT created as unimplemented (Stage 0 draft).
- **History:** 2026-11-01, G6AU-S3-1 implementation checkpoint: Slice 1 caller-boundary evidence is native/resolver/tests/selection_records.rs::p3_005_one_semantic_selection_preserves_each_callers_failure_boundary. It does not close the full guard/cache/nested-context matrix assigned to later slices. Acceptance state unchanged.


### P3-010: Selected-body errors, ambiguity, cycles, budget exhaustion and unsupported services stay hard; failed work never becomes a cached success

- **Source:** dev-docs/RustResolver-ContinuationInstructions-PROPOSED-2026-11-01-R2.md Stage 3 closure case 7. **Rule:** causal principle; R2 Stage 3. **Owning phase:** 3. **Closing stage:** 3.
- **Shape:** Stage 3 slice 3 closure program, written with the slice. **Expected:** decision record and hard/soft classification as stated. **Pending:** as stated.
- **Tests:** none yet.
- **State:** unimplemented. Stage 3 not started
- **Closure:** Stage 3 slice 3 test passes in the normal suite
- **History:** 2026-11-01 03:40 AEDT created as unimplemented (Stage 0 draft).

### P3-011: F1 containment: the two-candidate F1 variant and its permutation no longer resolve silently

- **Source:** dev-docs/RustResolver-ContinuationInstructions-PROPOSED-2026-11-01-R2.md Stage 2. **Rule:** R2 Stage 2. **Owning phase:** 3. **Closing stage:** 2.
- **Shape:** as stated in revision 2. **Expected:** a hard result (E_MEMBER or an explicit E_CONSTANT_UNSUPPORTED naming the missing service), never success. **Pending:** none.
- **Tests:** none yet.
- **State:** passed. tests/containment.rs (5 tests) pass; F1-class programs fail closed, closed-input fallbacks keep their c46fa30 diagnostics; P3-001 stays open for Stage 3.
- **Closure:** a direct containment test passes in the normal suite
- **History:** 2026-11-01 03:40 AEDT created as unimplemented (Stage 0 draft). 2026-11-01 05:27 AEDT note, no state change: the containment's reach is recorded as both Stages 2-4 reviewers asked (Code P3-1, State P3-1): contract row T-S21, pending D-12; five held-back P3-001 tests in tests/reproductions.rs and two normal-suite pins in tests/containment.rs (Stage 2 remediation); Gate A records that can reach the path: at most 11 of 458, all non-speculative with frames only, exact count at Stage 5. 2026-11-01 06:17 AEDT unimplemented to passed: tests/containment.rs (5 tests) pass; F1-class programs fail closed, closed-input fallbacks keep their c46fa30 diagnostics; P3-001 stays open for Stage 3; accepted at garns 0676d3c after RustResolver-Stages2-4-ReviewCode-1.md and RustResolver-Stages2-4-ReviewState-1.md both reported GO (fresh reviewers, round 2); lane-owner clean-snapshot check 165 passed, 0 failed, replay byte-identical; authority: revision 2 Stage 2 exit evidence.
- **History:** 2026-11-01, G6AU continuation approval: D-12 decided; Containment accepted only until slice 1; T-S21 is one added contract row. The 11/458 population is an upper bound.


### P3-012: Facet projection is one operation with an exhaustive match used by every consumer

- **Source:** dev-docs/RustResolver-ContinuationInstructions-PROPOSED-2026-11-01-R2.md Stage 2. **Rule:** R2 Stage 2. **Owning phase:** 3. **Closing stage:** 2.
- **Shape:** as stated in revision 2. **Expected:** each of the six facets projects to its own argument-use property; no catch-all. **Pending:** none.
- **Tests:** none yet.
- **State:** passed. Facet::project is the one exhaustive projection; rules.rs::each_facet_projects_its_own_argument_use_property passes.
- **Closure:** a distinct-token test per facet passes and capture_uses.rs no longer has a catch-all
- **History:** 2026-11-01 03:40 AEDT created as unimplemented (Stage 0 draft). 2026-11-01 06:17 AEDT unimplemented to passed: Facet::project is the one exhaustive projection; rules.rs::each_facet_projects_its_own_argument_use_property passes; accepted at garns 0676d3c after RustResolver-Stages2-4-ReviewCode-1.md and RustResolver-Stages2-4-ReviewState-1.md both reported GO (fresh reviewers, round 2); lane-owner clean-snapshot check 165 passed, 0 failed, replay byte-identical; authority: revision 2 Stage 2 exit evidence.

### P3-013: One definition owns the rejection-code lists, hard codes, code-to-facet selections and the untyped-empty-list condition

- **Source:** dev-docs/RustResolver-ContinuationInstructions-PROPOSED-2026-11-01-R2.md Stage 2. **Rule:** R2 Stage 2. **Owning phase:** 3. **Closing stage:** 2.
- **Shape:** as stated in revision 2. **Expected:** every listed site routes through it; contents reproduce the c46fa30 lists exactly. **Pending:** none.
- **Tests:** none yet.
- **State:** unimplemented. Stage 2 not started
- **Closure:** a test pins each list's contents and the Stage 0 inventory sites all use the definition
- **History:** 2026-11-01 03:40 AEDT created as unimplemented (Stage 0 draft). 2026-11-01 06:17 AEDT note, no state change: rules.rs owns the five list families and the four sites of review Code P3-2 (accepted at 0676d3c); the row stays open because contract rows T-C03 (guard_uses.rs:103), T-C21 (specializations.rs:322) and T-C22 (source_binding.rs:273) still decide inline (RustResolver-Stages2-4-ReviewCode-1.md observation 2): route them, or obtain an operator decision narrowing the row.
- **History:** 2026-11-01, G6AU continuation approval: D-14, D-16, D-21 decided; Finish T-C03, T-C21 and T-C22 routing as well as approved policy changes. Select facets by the operation that failed, not a global code-only substitution.
- **History:** 2026-11-01, G6AU-S3-1 implementation checkpoint: The slice 1 registration site now routes its specialization-kind rewrite through the common rules helper. The coordinated admission/rule-owner patch addresses the other residual sites; review and full ownership validation remain pending. Acceptance state unchanged.


### P3-014: Contextual replay of the record parts accepted at Checkpoint 1 matches the reference

- **Source:** dev-docs/RustResolver-ContinuationInstructions-PROPOSED-2026-11-01-R2.md Stage 5. **Rule:** R2 Stage 5. **Owning phase:** 3. **Closing stage:** 5.
- **Shape:** as stated in revision 2. **Expected:** every accepted record has a retained outcome matching the approved expectation or an approved difference. **Pending:** none.
- **Tests:** none yet.
- **State:** unimplemented. Stage 5 not started
- **Closure:** the Stage 5 exit evidence in revision 2 holds
- **History:** 2026-11-01 03:40 AEDT created as unimplemented (Stage 0 draft).

### P3-015: No algorithm worse than O(n log n) in size or depth, except documented exceptions with growth tests

- **Source:** RustResolver-ImplementationPlan-DRAFT.md 47-48. **Rule:** R1. **Owning phase:** 3. **Closing stage:** 6.
- **Shape:** each Phase 3 operation scaled alone: binding/defaults, expansion, matching, selection, indexing, use evidence, environment lookup. **Expected:** linear dimensions at most 4.5x work per 4x; each exception documented with reason, bound and growth test. **Pending:** none.
- **Tests:** native/resolver/tests/templates.rs::ordering_counts_the_documented_quadratic_matching_candidate_exception - the one documented exception; native/resolver/tests/template_sources.rs::many_defaults_referencing_the_first_formal_do_not_rescan_the_prefix_chain - same-symbol defaults only, misses F2.
- **State:** failing. F2 (P3-002): undocumented quadratic first lookup, 4,096/65,536/1,048,576 causal steps (ConvergenceReview-2026-11-01.md:115-121); mechanism native/resolver/src/templates/model.rs:494-519, uses.rs:373-400. Guard-proof domain P2-1 is a Phase 4 row
- **Closure:** P3-002 passed at Stage 4 and all Phase 3 R2 rows passed; any new exception documented under the plan with a growth test
- **History:** 2026-11-01 03:40 AEDT created as failing (Stage 0 draft).

### P3-016: Searches use hash maps; no linear scan of a growing collection, stack walk or log scan

- **Source:** RustResolver-ImplementationPlan-DRAFT.md 49-51. **Rule:** R1. **Owning phase:** 3. **Closing stage:** 6.
- **Shape:** first lookups of many distinct earlier bindings; diagnostic merging; pack-name lookups under deep binders; cycle and active-frame checks. **Expected:** hashed or indexed lookup per query; no list membership, stack walk or log scan over growing collections. **Pending:** none.
- **Tests:** native/resolver/tests/substitution.rs::use_environments_keep_equal_terms_distinct_and_cache_shared_prefix_lookups - repeated present/absent symbol only; native/resolver/tests/substitution.rs::evidence_membership_visits_a_shared_dag_linearly_and_reuses_negative_answers - evidence DAG membership linear.
- **State:** failing. Store::binding and Uses::binding walk parent chains on first lookup (native/resolver/src/templates/model.rs:494-519, uses.rs:373-400; F2, P3-002). Unmeasured audit candidates, not shown quadratic: note-list membership declarations/model.rs:318 and declarations/mod.rs:223; binder-frame walk declarations/packs.rs:306
- **Closure:** Stage 4 indexed prefix lookup (P3-002) plus a recorded search-and-disposition audit of remaining scans, with counters
- **History:** 2026-11-01 03:40 AEDT created as failing (Stage 0 draft). 2026-11-01 05:27 AEDT note, no state change: the Stage 6 audit includes the two environment shapes of Stages 2-4 review Code P3-4 (a side chain off the tip and a side chain behind the tip); after the Stage 4 remediation both grow 4.0 times per fourfold increase (tests/environments.rs side_branch_orders_keep_lookup_work_linear).

### P3-017: Interned identities: equal structure gets one small integer ID; equality is one comparison

- **Source:** RustResolver-ImplementationPlan-DRAFT.md 52-55. **Rule:** R1. **Owning phase:** 3. **Closing stage:** 6.
- **Shape:** equal constants (1 + 2 * 3 vs 7), applications by indexing vs direct, equal packs from different arrays, equal instance keys. **Expected:** same TermId/InstanceId/pack for equal structure; distinct when any key field differs; peeling with zero element comparisons. **Pending:** none.
- **Tests:** native/resolver/tests/templates.rs::instance_identity_includes_creation_surface_and_role_owner - instance keys; native/resolver/tests/template_sources.rs::source_constants_use_exact_arithmetic_typed_empty_lists_and_h6_indexing - equal constants share one TermId; native/resolver/tests/template_sources.rs::source_pack_indexing_builtins_and_elementwise_indexing_share_identities - cross-form term identity; native/resolver/src/packs.rs::tests::equal_elements_are_the_same_pack_whatever_their_array - pack identity; native/resolver/tests/templates.rs::peeling_shared_packs_and_indexing_do_not_scan_or_copy_their_prefixes - zero pack comparisons.
- **State:** passed. Hash-consing interner native/resolver/src/intern.rs:16-37; Store interners templates/model.rs:217-242; cited tests pass in the normal suite (c46fa30 export: 140 passed, 0 ignored)
- **Closure:** already passing; keep tests in suite
- **History:** 2026-11-01 03:40 AEDT created as passed (Stage 0 draft).

### P3-018: Cost grows only with program-demanded work; no re-scanning, re-resolving or all-pairs comparison

- **Source:** RustResolver-ImplementationPlan-DRAFT.md 56-59. **Rule:** R1. **Owning phase:** 3. **Closing stage:** 6.
- **Shape:** flat programs with no combinatorial output: many distinct defaults, deep alias arguments, long elementwise patterns, recursive peeling. **Expected:** work proportional to demanded output only; no added implementation factor. **Pending:** none.
- **Tests:** native/resolver/tests/probe_sources.rs::shared_constructor_capture_patterns_do_not_rescan_a_deep_alias_for_each_argument - no rescan, counters and clock; native/resolver/tests/template_sources.rs::indexing_a_long_elementwise_pattern_forms_only_one_element - forms one element; native/resolver/tests/template_sources.rs::recursive_peeling_with_pack_element_does_not_copy_the_remaining_sequence - no tail copy.
- **State:** failing. F2 (P3-002) adds a prefix re-walk on flat source and is not the output-driven exception (ConvergenceReview-2026-11-01.md:121-123)
- **Closure:** P3-002 passed; zipped-output and other Phase 3 R2 rows passed
- **History:** 2026-11-01 03:40 AEDT created as failing (Stage 0 draft).

### P3-019: Duplicate-specialization detection hashes each normalized pattern, so it is linear

- **Source:** RustResolver-ImplementationPlan-DRAFT.md 61. **Rule:** R1. **Owning phase:** 3. **Closing stage:** 6.
- **Shape:** alpha-equivalent Pick[list[A]] and Pick[list[B]]; n registrations at 64/256 (source) and 256/1,024 (kernel). **Expected:** E_DUPLICATE_SPECIALIZATION with related notes for equivalents; normalization steps exactly linear in n. **Pending:** none.
- **Tests:** native/resolver/tests/templates.rs::duplicate_patterns_are_alpha_normalized_with_capture_equality_preserved - detection with capture equality; native/resolver/tests/templates.rs::binding_expansion_registration_and_instances_have_linear_work_counts - normalization exactly 4x; native/resolver/tests/template_sources.rs::specialization_registration_and_search_scale_linearly_in_the_number_of_candidates - source, exactly 4x; native/resolver/tests/template_sources.rs::unused_specialization_formals_and_equivalent_patterns_are_declaration_errors - source E_DUPLICATE_SPECIALIZATION.
- **State:** passed. Registry hashes (PatternKey, guard) (native/resolver/src/templates/matching.rs:53-86, pattern_key 558); tests pass in normal suite
- **Closure:** already passing
- **History:** 2026-11-01 03:40 AEDT created as passed (Stage 0 draft).

### P3-020: Ambiguity checking is pairwise among matching candidates only: documented exception bounded by their number

- **Source:** RustResolver-ImplementationPlan-DRAFT.md 62-63. **Rule:** R1. **Owning phase:** 3. **Closing stage:** 6.
- **Shape:** m all-matching incomparable candidates (16, 64); n candidates of which one matches (64, 256). **Expected:** ordering pairs exactly m(m-1)/2; non-matching candidates add no ordering work. **Pending:** none.
- **Tests:** native/resolver/tests/templates.rs::ordering_counts_the_documented_quadratic_matching_candidate_exception - exact m(m-1)/2; native/resolver/tests/template_sources.rs::specialization_registration_and_search_scale_linearly_in_the_number_of_candidates - one viable, steps exactly 4x.
- **State:** passed. rank runs over viable candidates only (native/resolver/src/templates/matching.rs:379-412; specializations.rs:681-686); tests pass in normal suite
- **Closure:** already passing
- **History:** 2026-11-01 03:40 AEDT created as passed (Stage 0 draft).

### P3-021: Instantiation depth, each recursion path, up to 65,536 with linear work

- **Source:** RustResolver-ImplementationPlan-DRAFT.md 69. **Rule:** R2. **Owning phase:** 3. **Closing stage:** 6.
- **Shape:** each Store::frame caller path (alias/member chains, parameterized aliases, peeling, non-deduced replay, guard proofs) at 1,024 to 65,536 levels. **Expected:** work at most 4.5x and time at most 6x per 4x depth; no stack exhaustion at 65,536. **Pending:** none.
- **Tests:** native/resolver/tests/probe_sources.rs::causal_selected_peeling_shares_capture_tails_and_keeps_linear_work - 256/1,024 levels in a probe, counters and clock; native/resolver/tests/template_sources.rs::recursive_peeling_with_pack_element_does_not_copy_the_remaining_sequence - 64/256, counters only; native/resolver/tests/prototype.rs::counted_alias_chain_resolves_at_every_depth - prototype, up to 1,000.
- **State:** unverified. No production test above 1,024 levels; 65,536 only in native/resolver/examples/gate0.rs:36-46 (prototype) and a one-off probe (ConvergenceReview-2026-11-01.md:309-317); test stack fixed at 8,192 levels (native/resolver/tests/support/mod.rs:16). Peeling path also in variadic 5.7 rows
- **Closure:** Stage 7 protocol per Store::frame caller to 65,536 plus a normal-suite test per path; ledger has no closing stage 7, so 6 proposed
- **History:** 2026-11-01 03:40 AEDT created as unverified (Stage 0 draft).

### P3-022: Pack length and number of arguments at 256 and 1,024

- **Source:** RustResolver-ImplementationPlan-DRAFT.md 70. **Rule:** R2. **Owning phase:** 3. **Closing stage:** 6.
- **Shape:** packs of 256/1,024 elements through binding, expansion, peeling and indexing; templates with 256/1,024 formals and distinct earlier defaults. **Expected:** work at most 4.5x and time at most 6x per 4x. **Pending:** none.
- **Tests:** native/resolver/tests/packs.rs::pack_checks_are_linear_in_argument_count - declaration-time lookups, counters only; native/resolver/tests/templates.rs::binding_expansion_registration_and_instances_have_linear_work_counts - kernel bind/expand exactly 4x; native/resolver/tests/template_sources.rs::indexing_a_long_elementwise_pattern_forms_only_one_element - unguarded, counters only; native/resolver/tests/probe_sources.rs::causal_pack_indices_form_one_pattern_element_and_preserve_the_work_bound - in a probe, counters and clock; native/resolver/tests/probe_sources.rs::captured_probe_arguments_keep_linear_pack_and_default_work - in a probe, counters only; native/resolver/tests/template_sources.rs::many_defaults_referencing_the_first_formal_do_not_rescan_the_prefix_chain - same-symbol defaults only.
- **State:** failing. F2 generator lies in this dimension (R2 instructions Stage 4 uses these sizes): 16x causal steps per 4x formals (P3-002); unguarded source pack tests lack the clock (template_sources.rs:644-662)
- **Closure:** P3-002 passed at 256/1,024 and 512/2,048 total formals; unguarded pack-length and argument-count tests with counters and clock
- **History:** 2026-11-01 03:40 AEDT created as failing (Stage 0 draft).

### P3-023: Packs zipped or expanded together, output-driven, at output sizes 100 and 400

- **Source:** RustResolver-ImplementationPlan-DRAFT.md 71. **Rule:** R2. **Owning phase:** 3. **Closing stage:** 6.
- **Shape:** two packs expanded together into 100 and 400 output elements (e.g. nested elementwise over a zip, n=10/20). **Expected:** work at most 4.5x and time at most 6x for 4x output. **Pending:** none.
- **Tests:** native/resolver/tests/template_sources.rs::zipped_source_expansion_forms_exactly_two_elements - formation count at size 2, unscaled.
- **State:** unverified. No test at output sizes 100/400 (no 400 in native/resolver/tests; ConvergenceReview-20261101.md:178)
- **Closure:** source test at 100/400 outputs with counters and clock
- **History:** 2026-11-01 03:40 AEDT created as unverified (Stage 0 draft).

### P3-024: Declarations in a program at 1,024 and 4,096

- **Source:** RustResolver-ImplementationPlan-DRAFT.md 72. **Rule:** R2. **Owning phase:** 3. **Closing stage:** 6.
- **Shape:** one file of 1,024/4,096 modules M_i[type T], linked, specializations registered, one template query. **Expected:** work at most 4.5x and time at most 6x. **Pending:** none.
- **Tests:** native/resolver/tests/declarations.rs::declarations_in_a_program_cost_linear_work - core link counters and clock (Phase 2); native/resolver/tests/template_sources.rs::discovering_many_nested_specializations_has_linear_work_counts - discovery at 64/256 only.
- **State:** unverified. Core bounds asserted (native/resolver/tests/declarations.rs:55-77, 92-95); no Session-level registration or query measured at 1,024/4,096
- **Closure:** Session-level variant at 1,024/4,096 with counters and clock
- **History:** 2026-11-01 03:40 AEDT created as unverified (Stage 0 draft).

### P3-025: Instances in a program at 1,024 and 4,096 (split from creations)

- **Source:** RustResolver-ImplementationPlan-DRAFT.md 73. **Rule:** R2. **Owning phase:** 3. **Closing stage:** 6.
- **Shape:** one session forming n distinct instances (Box[M_i].Item), n=1,024/4,096. **Expected:** instance counter n plus a constant; work at most 4.5x; time at most 6x. **Pending:** none.
- **Tests:** native/resolver/tests/templates.rs::binding_expansion_registration_and_instances_have_linear_work_counts - kernel interning at 256/1,024 only; native/resolver/tests/templates.rs::instance_identity_includes_creation_surface_and_role_owner - identity, not scale.
- **State:** unverified. Only kernel instance interning at 256/1,024 with counters (native/resolver/tests/templates.rs:525-571); no source-level instances at plan sizes, no clock
- **Closure:** source test at 1,024/4,096 instances with counters and clock
- **History:** 2026-11-01 03:40 AEDT created as unverified (Stage 0 draft).

### P3-026: Specializations per family at 64 and 256

- **Source:** RustResolver-ImplementationPlan-DRAFT.md 74. **Rule:** R2. **Owning phase:** 3. **Closing stage:** 6.
- **Shape:** Choice[module M] with n specializations Choice[M_i], query Choice[M_(n-1)], n=64/256. **Expected:** registration and search work at most 4.5x; time at most 6x. **Pending:** none.
- **Tests:** native/resolver/tests/template_sources.rs::specialization_registration_and_search_scale_linearly_in_the_number_of_candidates - exactly 4x, no clock; native/resolver/tests/template_sources.rs::discovering_many_nested_specializations_has_linear_work_counts - nested discovery, counters only.
- **State:** unverified. Counters asserted (native/resolver/tests/template_sources.rs:955-957, 823-825); no wall-clock backstop
- **Closure:** add best-of-runs 6x clock assertion
- **History:** 2026-11-01 03:40 AEDT created as unverified (Stage 0 draft).

### P3-027: Nested argument terms Box[Box[...]] at 256 and 1,024

- **Source:** RustResolver-ImplementationPlan-DRAFT.md 75. **Rule:** R2. **Owning phase:** 3. **Closing stage:** 6.
- **Shape:** source alias of Box nested 256/1,024 deep, resolved and matched against a nested pattern. **Expected:** work at most 4.5x; time at most 6x; no stack exhaustion. **Pending:** none.
- **Tests:** native/resolver/tests/templates.rs::nested_argument_terms_scale_linearly_on_the_sized_thread - kernel match, counters only; native/resolver/tests/templates.rs::matching_a_shared_term_dag_does_not_expand_it_into_an_exponential_tree - DAG sharing.
- **State:** unverified. Kernel matching only (native/resolver/tests/templates.rs:503-522); no source formation, no clock
- **Closure:** source-level test at 256/1,024 with counters and clock
- **History:** 2026-11-01 03:40 AEDT created as unverified (Stage 0 draft).

### P3-028: Files in an import chain at 64 and 256

- **Source:** RustResolver-ImplementationPlan-DRAFT.md 76. **Rule:** R2. **Owning phase:** 3. **Closing stage:** 6.
- **Shape:** 64/256 files each importing the next; template query through the imported family. **Expected:** work at most 4.5x; time at most 6x. **Pending:** none.
- **Tests:** native/resolver/tests/declarations.rs::files_in_an_import_chain_cost_linear_work - core link counters and clock (Phase 2); native/resolver/tests/declarations.rs::a_deep_import_chain_links_within_its_stack_budget - 2,000 files within stack; native/resolver/tests/template_sources.rs::imported_aliases_resolve_to_the_exported_family_identity - two-file correctness.
- **State:** unverified. Core link bounds asserted (native/resolver/tests/declarations.rs:55-82); no Session-level query over the chain at 64/256
- **Closure:** Session-level chain query at 64/256 with counters and clock
- **History:** 2026-11-01 03:40 AEDT created as unverified (Stage 0 draft).

### P3-029: Matching specializations for one application: documented exception with expected growth tested

- **Source:** RustResolver-ImplementationPlan-DRAFT.md 77. **Rule:** R2. **Owning phase:** 3. **Closing stage:** 6.
- **Shape:** m candidates all matching one application, m=16/64. **Expected:** ordering pairs exactly m(m-1)/2; ambiguity reported. **Pending:** none.
- **Tests:** native/resolver/tests/templates.rs::ordering_counts_the_documented_quadratic_matching_candidate_exception - exact expected growth.
- **State:** passed. Exact counts at 16 and 64 (native/resolver/tests/templates.rs:596-619); source selection uses the same rank (specializations.rs:683-686); normal suite; plan defines no clock bound for the exception
- **Closure:** already passing
- **History:** 2026-11-01 03:40 AEDT created as passed (Stage 0 draft).

### P3-030: Work counters count lookups, pattern comparisons, interned terms, instances and frames entered

- **Source:** RustResolver-ImplementationPlan-DRAFT.md 79-81. **Rule:** R2. **Owning phase:** 3. **Closing stage:** 4.
- **Shape:** counter snapshot after any R2 program, including semantic environment lookups. **Expected:** a counter for each basic operation, including semantic binding lookups and index maintenance. **Pending:** none.
- **Tests:** native/resolver/tests/template_sources.rs::many_defaults_referencing_the_first_formal_do_not_rescan_the_prefix_chain - core lookups counter; native/resolver/tests/substitution.rs::use_environments_keep_equal_terms_distinct_and_cache_shared_prefix_lookups - causal environment_steps.
- **State:** unimplemented. Counters (native/resolver/src/templates/model.rs:180-196) have no semantic lookup field; Store::binding (model.rs:494-519) counts nothing (ConvergenceReview-2026-11-01.md:121)
- **Closure:** semantic lookup and index-update accounting per R2 instructions Stage 4 (line 253); related to P3-002
- **History:** 2026-11-01 03:40 AEDT created as unimplemented (Stage 0 draft). 2026-11-01 06:17 AEDT note, no state change: Counters.environment_steps and the Core::lookup counting were accepted at 0676d3c with Stage 4; the row's other counters remain.
- **History:** 2026-11-01, G6AU-S3-1 implementation checkpoint: Slice 1 now counts matching steps, candidate decision records, cause records, paths and projections. At 64/256 inapplicable candidates they are 130/514, 65/257, 65/257, 2/2 and 64/256 respectively; warm queries reuse records. This does not certify the other counter dimensions or close this row. Acceptance state unchanged.


### P3-031: Template-path budget diagnostic keeps E_ALIAS_LIMIT, positioned at the recursion site, naming limit and option

- **Source:** RustResolver-ImplementationPlan-DRAFT.md 107-108. **Rule:** R4. **Owning phase:** 3. **Closing stage:** 6.
- **Shape:** Chain[type T] {alias Item = Chain[list[T]].Item} at limits 16 and 65,536; member, selection and matching paths likewise. **Expected:** E_ALIAS_LIMIT at the recursion site line and column; message names the limit and --max-template-depth. **Pending:** none.
- **Tests:** native/resolver/tests/template_sources.rs::resource_and_cycle_failures_do_not_leave_active_frames_or_poison_other_queries - code only, limit 16; native/resolver/tests/templates.rs::resource_failure_is_an_error_rather_than_candidate_rejection - kernel code only; native/resolver/tests/prototype.rs::depth_limit_reports_the_budget_diagnostic_instead_of_overflowing - prototype: code and option text.
- **State:** unverified. Message names limit and option (native/resolver/src/templates/model.rs:619-628), positioned at the current node (resolve.rs:199-203); no production test asserts position or message; one code for every Store::frame path (ConvergenceReview-20261101.md:472-478)
- **Closure:** production tests asserting code, line/column and message per reachable path, with a recorded per-path code table
- **History:** 2026-11-01 03:40 AEDT created as unverified (Stage 0 draft).

### P3-032: Resolution thread stack sized from the limit and measured per-level cost, with margin

- **Source:** RustResolver-ImplementationPlan-DRAFT.md 111-112. **Rule:** R4. **Owning phase:** 3. **Closing stage:** 6.
- **Shape:** release build; stack::position() deltas per level on each Store::frame caller; stack::run(limit). **Expected:** measured bytes per level times margin within the reserved factor; factor re-set per Gate 0 decision 3. **Pending:** none.
- **Tests:** native/resolver/tests/declarations.rs::a_deep_import_chain_links_within_its_stack_budget - linking path only.
- **State:** unverified. Fixed 16 KB/level plus 16 MB (native/resolver/src/stack.rs:9-14, 25-26), not re-measured for template paths (RustResolver-Gate0-Checkpoint.md:105-107); helper reserves 8,192 levels (tests/support/mod.rs:16) while tests pass limits up to 32,768 (probe_sources.rs:24)
- **Closure:** Stage 7 per-path measurement and factor decision (R2 instructions 301-305); no closing stage 7, so 6 proposed
- **History:** 2026-11-01 03:40 AEDT created as unverified (Stage 0 draft).

### P3-033: Depth counter raises the budget diagnostic before the stack can run out

- **Source:** RustResolver-ImplementationPlan-DRAFT.md 112-113. **Rule:** R4. **Owning phase:** 3. **Closing stage:** 6.
- **Shape:** each reachable template recursion path at 65,537 levels with limit 65,536, in a child process. **Expected:** positioned budget diagnostic, no overflow or abort; later queries unaffected. **Pending:** none.
- **Tests:** native/resolver/tests/template_sources.rs::resource_and_cycle_failures_do_not_leave_active_frames_or_poison_other_queries - limit 16, cleanup; native/resolver/tests/prototype.rs::depth_limit_reports_the_budget_diagnostic_instead_of_overflowing - prototype only.
- **State:** unverified. Only small limits in the suite; a one-off clean E_ALIAS_LIMIT at 65,537 aliases is not a suite test (ConvergenceReview-2026-11-01.md:309-317)
- **Closure:** Stage 7 child-process probes at 65,537 for every reachable path; no closing stage 7, so 6 proposed
- **History:** 2026-11-01 03:40 AEDT created as unverified (Stage 0 draft).

### P3-034: Cycle detection uses instance identity: a request already in progress is a cycle

- **Source:** RustResolver-ImplementationPlan-DRAFT.md 116. **Rule:** R4. **Owning phase:** 3. **Closing stage:** 6.
- **Shape:** unguarded alias Loop[module X] = Loop[X]; type X = Y, type Y = X; member alias cycle; contrast Count[Tail...] recursion. **Expected:** same declaration and bindings in progress: hard E_ALIAS_CYCLE with cleanup; same declaration with other bindings resolves. **Pending:** none.
- **Tests:** native/resolver/tests/template_sources.rs::resource_and_cycle_failures_do_not_leave_active_frames_or_poison_other_queries - type cycle hard, no poisoning; native/resolver/tests/probe_sources.rs::alias_probe_cycles_are_hard_and_leave_no_active_boundary - parameterized and member cycles inside a probe only; native/resolver/tests/template_sources.rs::recursive_peeling_with_pack_element_does_not_copy_the_remaining_sequence - distinct bindings recurse.
- **State:** unverified. Busy memo keyed by (node, scope, environment) and (symbol, environment) (native/resolver/src/templates/resolve.rs:225-254, 463, 575, 791); unguarded parameterized, member and signature cycles untested; creation and inheritance cycles are Phase 5
- **Closure:** direct unguarded tests for parameterized alias, member and signature cycles beside a same-declaration non-cycle
- **History:** 2026-11-01 03:40 AEDT created as unverified (Stage 0 draft).

### P3-035: Identical input gives identical output, run to run and machine to machine

- **Source:** RustResolver-ImplementationPlan-DRAFT.md 118-119. **Rule:** R5. **Owning phase:** 3. **Closing stage:** 6. Departs from default: Not covered by Stage 0 defaults: hold map leaves full-suite R5 later (RustResolver-Phase3-Log.md:380-381); proposed Phase 3 seam for Rust outputs Gate A compares.
- **Shape:** core_parity and replay_plain outputs for one batch, run twice per host on Mac and Windows. **Expected:** byte-identical outputs (equal SHA-256) across runs and hosts. **Pending:** none.
- **Tests:** none yet.
- **State:** unverified. Fixed-key hashing (native/resolver/src/intern.rs:4-14); repeated replays gave equal counts (ConvergenceReview-20261101.md:314-316) but no byte-level two-run or cross-host comparison recorded
- **Closure:** two-run and cross-host hash comparison of Rust replay outputs in a checkpoint
- **History:** 2026-11-01 03:40 AEDT created as unverified (Stage 0 draft).

### P3-036: Output uses insertion order or sorting; unordered maps only for lookups never iterated into output

- **Source:** RustResolver-ImplementationPlan-DRAFT.md 119-121. **Rule:** R5. **Owning phase:** 3. **Closing stage:** 6. Departs from default: Not covered by Stage 0 defaults: hold map leaves full-suite R5 later (RustResolver-Phase3-Log.md:380-381); proposed Phase 3 seam.
- **Shape:** every iteration over Map/HashMap in native/resolver and every output builder (replay, diagnostics, traces). **Expected:** no hash-map iteration order reaches any output. **Pending:** none.
- **Tests:** native/resolver/tests/template_goldens.rs::reviewed_template_examples_match_their_expected_results - declaration-ordered output, one run.
- **State:** unverified. Claimed at native/resolver/src/intern.rs:5; sorted at templates/parity.rs:194-195 and declarations/parity.rs:89-90; ordered Names and Diagnostics (declarations/model.rs:111-114, 304-326); no syntax-aware check or audit recorded
- **Closure:** recorded syntax-aware audit of Map iteration sites with dispositions, plus the R5 two-run row passed
- **History:** 2026-11-01 03:40 AEDT created as unverified (Stage 0 draft).

### P3-037: No randomness anywhere

- **Source:** RustResolver-ImplementationPlan-DRAFT.md 121. **Rule:** R5. **Owning phase:** 3. **Closing stage:** 6. Departs from default: Not covered by Stage 0 defaults: hold map leaves full-suite R5 later (RustResolver-Phase3-Log.md:380-381); proposed Phase 3 seam.
- **Shape:** source search for RandomState, default std HashMap construction and rand in native crates. **Expected:** no randomly seeded hasher or random source. **Pending:** none.
- **Tests:** none yet.
- **State:** failing. std HashMap with default RandomState at native/resolver/src/cst.rs:7,14 and native/syntax/src/lib.rs:120; lookup-only, no output effect observed; contradicts intern.rs:4-5 and RustResolver-Gate0-Checkpoint.md:101-103
- **Closure:** fixed-key Map at those sites, or a dated operator decision allowing lookup-only RandomState; plus a source check
- **History:** 2026-11-01 03:40 AEDT created as failing (Stage 0 draft).

### P3-038: Recursion through member references resolves correctly at every depth (Python was wrong from depth 2)

- **Source:** RustResolver-ImplementationPlan-DRAFT.md 140-141. **Rule:** R8. **Owning phase:** 3. **Closing stage:** 6.
- **Shape:** C[type T] with C[list[U]] {public type R = C[U].R} and C[Integer]/C[Text] bases; C[list^k[Integer]].R for k=0..4; counted C[N].T at 2, 5, 30. **Expected:** Integer (Text for the Text variant) at every depth; distinct instances never treated as cycles. **Pending:** none.
- **Tests:** native/resolver/tests/template_sources.rs::recursive_peeling_with_pack_element_does_not_copy_the_remaining_sequence - alias member recursion only; native/resolver/tests/probe_sources.rs::causal_selected_peeling_shares_capture_tails_and_keeps_linear_work - alias member recursion to 1,024; tests/test_specialization.py::SpecializationTests::test_declared_type_recursion_follows_instances_not_declarations - Python reference shape.
- **State:** unverified. No Rust test of declared type member recursion, the shape of the R8 fix (RustResolver-Phase0-Log.md:9-25); alias member recursion only
- **Closure:** Rust source test of the Phase 0 shapes, plus the R4 depth rows
- **History:** 2026-11-01 03:40 AEDT created as unverified (Stage 0 draft).

### P3-039: A / Args... expands the union pattern A / Args once per element

- **Source:** dev-docs/VariadicTemplates-ImplementationPlan-DRAFT.md 696; D1 83-84. **Rule:** D1; H3. **Owning phase:** 3. **Closing stage:** 6. Departs from default: Semantic consequence of a 5.1 form (D1 83-84); H3 union formation is Phase 3 (plan 250), not Phase 1 grammar.
- **Shape:** module F[...Xs] { public alias R = Tuple[Integer / Xs...] }; F[Text, Boolean].R; F[].R. **Expected:** Tuple[Integer / Text, Integer / Boolean]; Tuple[] for an empty Xs. **Pending:** a pending Xs keeps a pending segment (resolve.rs:1124-1138).
- **Tests:** none yet.
- **State:** unimplemented. Union syntax is not a reference spine, so resolve.rs:271-273 sends each element to constant evaluation, which ends unsupported (native/values/src/evaluate.rs:318, E_CONSTANT_UNSUPPORTED at native/values/src/error.rs:75); union formation is missing (RustResolver-Phase3-Log.md:276,301)
- **Closure:** Source test asserts the per-element unions for empty, one-element and many-element Xs
- **History:** 2026-11-01 03:40 AEDT created as unimplemented (Stage 0 draft).

### P3-040: A pack that is not last, and two packs, fail exactly as D1-D3 state

- **Source:** dev-docs/VariadicTemplates-ImplementationPlan-DRAFT.md 701-702. **Rule:** D2; section 3. **Owning phase:** 3. **Closing stage:** 6. Departs from default: The 5.1 default is Phase 1 grammar. This row is the semantic D2 check from the Phase 2 declaration pass (plan 246), inside Gate A, and is filed with the 5.2 declaration checks..
- **Shape:** module F[...Xs, type T] {}; module F[...Xs, ...Ys] {}. **Expected:** The grammar accepts both; E_PACK_POSITION at Xs (col 10); E_PACK_MULTIPLE at Ys (col 17) with a note for Xs; specialization headers may hold several packs. **Pending:** none.
- **Tests:** native/resolver/tests/packs.rs::header_shape_d2 - codes, columns and the first-pack note (lines 73-75, 81-82); native/resolver/tests/packs.rs::valid_pack_uses_are_accepted - several packs anywhere in a specialization header (39-40).
- **State:** passed. native/resolver/tests/packs.rs:73-75,81-82; family-formal headers are checked by code only (76-77); emitted at native/resolver/src/declarations/packs.rs:352-364; suite 140/140 (RustResolver-ConvergenceReview-2026-11-01.md:42)
- **Closure:** Recorded: packs.rs::header_shape_d2 runs in the normal suite
- **History:** 2026-11-01 03:40 AEDT created as passed (Stage 0 draft).

### P3-041: Direct expansion Args... with empty, one-element and many-element packs

- **Source:** dev-docs/VariadicTemplates-ImplementationPlan-DRAFT.md 707-708. **Rule:** D3. **Owning phase:** 3. **Closing stage:** 6.
- **Shape:** module Forward[...Xs] { alias R = Tuple[Text, Xs..., Integer, Xs...] }; Count[Tail...] peeling. **Expected:** The elements of Xs are forwarded in order for 0, 1 and many elements. **Pending:** a pending Xs keeps a PendingExpansion segment (resolve.rs:1124-1138); the recheck is the 5.2:710 pending row.
- **Tests:** native/resolver/tests/data/templates/expansions.garns:forward - many: Tuple[Text, Integer, Boolean, Integer, Integer, Boolean]; native/resolver/tests/template_sources.rs::expansion_elements_do_not_receive_scalar_auto_application - one element: Uses[Xs...] equals Uses[Store[]]; native/resolver/tests/template_sources.rs::recursive_peeling_with_pack_element_does_not_copy_the_remaining_sequence - Count[n] = n proves forwarding of n-1 down to 0 elements; native/resolver/tests/data/templates/peeling.garns:many - forwarding an empty Tail selects Count[]; native/resolver/tests/templates.rs::forwarding_zip_elementwise_and_indexing_preserve_element_identity - kernel only.
- **State:** passed. expansions.expected:1; template_sources.rs:20-33,665-686; peeling.expected:2; suite 140/140 (RustResolver-ConvergenceReview-2026-11-01.md:42)
- **Closure:** Recorded: the cited golden and source tests run in the normal suite
- **History:** 2026-11-01 03:40 AEDT created as passed (Stage 0 draft).
- **History:** 2026-11-01, G6AU continuation approval: D-16 decided; Apply the qualified approved ruling(s) to the expectation and closure test; earlier source observations remain historical. No test result or state change is implied.


### P3-042: Elementwise expansion Box[Args]... with empty, one-element and many-element packs

- **Source:** dev-docs/VariadicTemplates-ImplementationPlan-DRAFT.md 707-708. **Rule:** D3. **Owning phase:** 3. **Closing stage:** 6.
- **Shape:** module Open[...Xs] { alias R = Tuple[Box[Xs]...] } with Xs = [], [A], [A, B]. **Expected:** Tuple[], Tuple[Box[A]], Tuple[Box[A], Box[B]]; elements are formed from existing bindings, with no reparse. **Pending:** a pending Xs gives a PendingApplication with a pending segment (template_sources.rs:705-717).
- **Tests:** native/resolver/tests/template_sources.rs::pending_pack_expansion_is_retained_for_rechecking_after_binding - pending Tuple[Box[Xs]...] only; native/resolver/tests/template_sources.rs::source_pack_indexing_builtins_and_elementwise_indexing_share_identities - indexes Box[Args]...[1] only; native/resolver/tests/template_sources.rs::indexing_a_long_elementwise_pattern_forms_only_one_element - indexing work only; native/resolver/tests/data/templates/expansions.garns:zip - a two-pack pattern, not single-pack.
- **State:** unverified. No source test resolves a concrete single-pack Box[Xs]... expansion: the tests index it (template_sources.rs:549-572,644-663) or keep it pending (705-717)
- **Closure:** A golden or source test asserts the three Tuple results
- **History:** 2026-11-01 03:40 AEDT created as unverified (Stage 0 draft).

### P3-043: Zipped expansion Pair[Ks, Vs]... with empty, one-element and many-element packs

- **Source:** dev-docs/VariadicTemplates-ImplementationPlan-DRAFT.md 707-708. **Rule:** D3. **Owning phase:** 3. **Closing stage:** 6.
- **Shape:** Outer[...Ks].Inner[...Vs] with alias R = Tuple[Pair[Ks, Vs]...], for 0, 1 and 2 pairs. **Expected:** Tuple[], Tuple[Pair[A, X]], Tuple[Pair[A, X], Pair[B, Y]]. **Pending:** any pending pack keeps the expansion pending (resolve.rs:1316-1326).
- **Tests:** native/resolver/tests/data/templates/expansions.garns:zip - two pairs, exact; native/resolver/tests/data/templates/expansions.garns:empty - zero pairs, Tuple[]; native/resolver/tests/template_sources.rs::zipped_source_expansion_forms_exactly_two_elements - forms exactly 2 elements; native/resolver/tests/templates.rs::forwarding_zip_elementwise_and_indexing_preserve_element_identity - kernel zip.
- **State:** unverified. Zero and two pairs are asserted (expansions.expected:2-3); there is no one-pair case (expansions.garns:15-17; argument_probes.garns:66-67 are guard cases)
- **Closure:** A one-pair zip result is asserted
- **History:** 2026-11-01 03:40 AEDT created as unverified (Stage 0 draft).

### P3-044: Concatenation A..., Integer, B... of several expansions in one argument list

- **Source:** dev-docs/VariadicTemplates-ImplementationPlan-DRAFT.md 709. **Rule:** D3. **Owning phase:** 3. **Closing stage:** 6.
- **Shape:** Outer[...A].Inner[...B] with alias R = Tuple[A..., Integer, B...], where A and B differ in length and one is empty. **Expected:** The elements of A, then Integer, then the elements of B, in order; no length check between A and B. **Pending:** a pending A or B keeps a pending segment; known segments keep their order (resolve.rs:1105-1146).
- **Tests:** native/resolver/tests/data/templates/expansions.garns:forward - Text, Xs..., Integer, Xs... with one pack used twice; native/resolver/tests/packs.rs::valid_pack_uses_are_accepted - declaration acceptance of Tuple[T, Rest..., Integer, Rest...].
- **State:** unverified. The golden concatenates one pack twice (expansions.garns:5, expansions.expected:1); there is no case with distinct packs, unequal lengths or an empty pack
- **Closure:** A source test with distinct packs of unequal lengths, one of them empty, passes
- **History:** 2026-11-01 03:40 AEDT created as unverified (Stage 0 draft).

### P3-045: A concrete pack length mismatch in a zip is a hard error

- **Source:** dev-docs/VariadicTemplates-ImplementationPlan-DRAFT.md 710. **Rule:** D3; section 3. **Owning phase:** 3. **Closing stage:** 6.
- **Shape:** Outer[Integer].Inner[Text, Boolean].R with R = Tuple[Pair[Ks, Vs]...]. **Expected:** E_PACK_LENGTH_MISMATCH at the expansion element, hard. **Pending:** none.
- **Tests:** native/resolver/tests/templates.rs::forwarding_zip_elementwise_and_indexing_preserve_element_identity - kernel E_PACK_LENGTH_MISMATCH (305-316), no position; native/resolver/tests/probe_sources.rs::written_pack_length_is_independent_of_its_dependent_elements - hard mismatch inside supports (Phase 4 context); native/resolver/tests/data/templates/argument_probes.garns:zipped_unequal - a dependent mismatch in a guard is soft (Phase 4 context).
- **State:** unverified. Only kernel (templates.rs:305-316) and guard (probe_sources.rs:524-531) cases, checked by code only; no unguarded source case and no position; emitted at resolve.rs:1332-1350
- **Closure:** An unguarded source test asserts the code and position
- **History:** 2026-11-01 03:40 AEDT created as unverified (Stage 0 draft).

### P3-046: A pending pack length keeps the expansion pending, then it is rechecked after binding

- **Source:** dev-docs/VariadicTemplates-ImplementationPlan-DRAFT.md 710. **Rule:** D3. **Owning phase:** 3. **Closing stage:** 6.
- **Shape:** Outer[Integer].Inner.R with Vs unbound, then Inner[Text].R and Inner[Text, Boolean].R. **Expected:** Pending with no error; after binding, equal lengths expand and unequal lengths give E_PACK_LENGTH_MISMATCH. **Pending:** stays pending while any length is unknown (resolve.rs:1316-1326); the causal path fails closed with E_CONSTANT_UNSUPPORTED (expansion_uses.rs:93-103).
- **Tests:** native/resolver/tests/templates.rs::forwarding_zip_elementwise_and_indexing_preserve_element_identity - kernel Expansion::Pending (line 318), no recheck; native/resolver/tests/template_sources.rs::pending_pack_expansion_is_retained_for_rechecking_after_binding - pending retained, recheck not asserted.
- **State:** unverified. No test rechecks after binding; the general rechecking driver is not finished (RustResolver-Phase3-Log.md:143-145,277); substitution and replay pass pending terms through unchanged (matching.rs:531; specializations.rs:832)
- **Closure:** A source test shows the pending result, then success and a positioned mismatch for the same expansion
- **History:** 2026-11-01 03:40 AEDT created as unverified (Stage 0 draft).
- **History:** 2026-11-01, G6AU continuation approval: D-17 decided; Apply the qualified approved ruling(s) to the expectation and closure test; earlier source observations remain historical. No test result or state change is implied.


### P3-047: D3 restriction errors: E_PACK_UNEXPANDED (receiver and parse cases are the 714, 715 and 5.1:699 rows)

- **Source:** dev-docs/VariadicTemplates-ImplementationPlan-DRAFT.md 711. **Rule:** D3; section 3. **Owning phase:** 3. **Closing stage:** 6.
- **Shape:** module F[...Xs] { create Use[Xs] as u }. **Expected:** E_PACK_UNEXPANDED at Xs (col 30) with a note for the formal Xs (col 10). **Pending:** none.
- **Tests:** native/resolver/tests/packs.rs::expansion_sites_d3 - code, column 30 and formal note (lines 98-101); Xs.Item, Xs[0] and pack_length[Xs] by code; native/resolver/tests/packs.rs::a_nearer_binding_shadows_a_pack - a binder's own collection is outside its scope (line 65).
- **State:** passed. native/resolver/tests/packs.rs:98-104; checked in the Phase 2 declaration pass (plan 246; RustResolver-Phase2-Log.md:32-33); emitted at native/resolver/src/declarations/packs.rs:300-313
- **Closure:** Recorded: packs.rs::expansion_sites_d3 runs in the normal suite
- **History:** 2026-11-01 03:40 AEDT created as passed (Stage 0 draft).

### P3-048: D3 restriction error: E_EXPANSION_NOT_PACK for ... on a pattern that names no pack

- **Source:** dev-docs/VariadicTemplates-ImplementationPlan-DRAFT.md 711. **Rule:** D3; section 3. **Owning phase:** 3. **Closing stage:** 6.
- **Shape:** module F[...Xs] { create Tuple[Integer...] as t }. **Expected:** E_EXPANSION_NOT_PACK positioned at the expansion (section 3). **Pending:** none.
- **Tests:** native/resolver/tests/packs.rs::expansion_sites_d3 - Tuple[Integer...], Use[Integer...[0]], Tuple[Xs...[0]...], by code only; native/resolver/tests/packs.rs::specialization_pattern_shape_d4 - Tuple[Integer...] in a pattern, by code only; native/resolver/tests/packs.rs::a_nearer_binding_shadows_a_pack - escaped nested family pack, by code only; native/resolver/tests/templates.rs::forwarding_zip_elementwise_and_indexing_preserve_element_identity - kernel, by code only.
- **State:** unverified. Checked by code only (packs.rs:67,106-108,121; templates.rs:299-303), although RustResolver-Phase2-Log.md:63 claims each code with its position; emitted at native/resolver/src/declarations/packs.rs:323,331-334
- **Closure:** The position is asserted for each shape
- **History:** 2026-11-01 03:40 AEDT created as unverified (Stage 0 draft).

### P3-049: D3 restriction error: E_PACK_NESTED_EXPANSION when an outer ... re-expands a pack

- **Source:** dev-docs/VariadicTemplates-ImplementationPlan-DRAFT.md 711. **Rule:** D3; section 7. **Owning phase:** 3. **Closing stage:** 6.
- **Shape:** module F[...Xs] { create Tuple[Box[Xs...]...] as t }. **Expected:** E_PACK_NESTED_EXPANSION at the outer expansion, with a note for Xs. **Pending:** none.
- **Tests:** native/resolver/tests/packs.rs::expansion_sites_d3 - Box[Xs...]..., Pair[Xs, Tuple[Xs...]]..., Box[Xs...]...[0], by code only.
- **State:** unverified. Checked by code only (packs.rs:110-112); the note built at native/resolver/src/declarations/packs.rs:322,331-333 is not asserted
- **Closure:** The position and the note are asserted
- **History:** 2026-11-01 03:40 AEDT created as unverified (Stage 0 draft).

### P3-050: D3 restriction error: an elementwise pattern in a specialization pattern gives E_PACK_PATTERN

- **Source:** dev-docs/VariadicTemplates-ImplementationPlan-DRAFT.md 711. **Rule:** D3; D4; section 7. **Owning phase:** 3. **Closing stage:** 6.
- **Shape:** module D[type X]; specialize[...A] module D[Tuple[Box[A]...]] {}. **Expected:** E_PACK_PATTERN at the expansion, with a note for A; the same pattern in the body is accepted. **Pending:** none.
- **Tests:** native/resolver/tests/packs.rs::specialization_pattern_shape_d4 - Tuple[Box[A]...] by code only; elementwise in the body accepted.
- **State:** unverified. Checked by code only (packs.rs:120); body acceptance is asserted (123-124); emitted at native/resolver/src/declarations/packs.rs:325-327
- **Closure:** The position and the note are asserted
- **History:** 2026-11-01 03:40 AEDT created as unverified (Stage 0 draft).

### P3-051: Receiver dispatch: a family receiver accepts a bracket containing ...

- **Source:** dev-docs/VariadicTemplates-ImplementationPlan-DRAFT.md 713. **Rule:** D3; H3. **Owning phase:** 3. **Closing stage:** 6.
- **Shape:** Tuple[Text, Xs..., Integer, Xs...]; Tuple[Pair[Ks, Vs]...]. **Expected:** The expansion is spliced into the family's arguments and applied. **Pending:** none.
- **Tests:** native/resolver/tests/data/templates/expansions.garns:forward - expansions into the family Tuple; native/resolver/tests/data/templates/expansions.garns:zip - zip into the family Tuple; native/resolver/tests/template_sources.rs::expansion_elements_do_not_receive_scalar_auto_application - expansion into Uses.
- **State:** passed. expansions.expected:1-2; template_sources.rs:20-33; suite 140/140 (RustResolver-ConvergenceReview-2026-11-01.md:42)
- **Closure:** Recorded: the cited golden and source test run in the normal suite
- **History:** 2026-11-01 03:40 AEDT created as passed (Stage 0 draft).

### P3-052: Receiver dispatch: an indexable value xs[Args...] gives E_PACK_EXPANSION_CONTEXT

- **Source:** dev-docs/VariadicTemplates-ImplementationPlan-DRAFT.md 714. **Rule:** D3; section 7. **Owning phase:** 3. **Closing stage:** 6.
- **Shape:** module Open[value xs:list[Integer], ...Args] { alias R = xs[Args...] }; Open.R and Open[[1, 2], Integer].R. **Expected:** E_PACK_EXPANSION_CONTEXT at the bracket, for pending and concrete value receivers. **Pending:** none: the value receiver kind is known, so the error is reported before any pack length (template_sources.rs:536-546).
- **Tests:** native/resolver/tests/template_sources.rs::a_value_receiver_rejects_expansions_before_any_pack_length_is_known - by code only, unbound value formal; tests/test_pack_syntax.py::PackSyntaxTests::test_accepted_forms_produce_their_roles - 'expansion inside an index bracket' (35-36) parses, so the check is semantic.
- **State:** unverified. Checked by code only, and only for an unbound receiver (template_sources.rs:536-546); no position and no concrete list; emitted at constants.rs:228-237; resolve.rs:903-911 also uses this code for receivers that are neither families nor values
- **Closure:** The code and position are asserted for pending and concrete value receivers
- **History:** 2026-11-01 03:40 AEDT created as unverified (Stage 0 draft).

### P3-053: Receiver dispatch: a pending receiver stays pending, then is rechecked after binding

- **Source:** dev-docs/VariadicTemplates-ImplementationPlan-DRAFT.md 715. **Rule:** D3; H3. **Owning phase:** 3. **Closing stage:** 6.
- **Shape:** module Open[module M, ...Xs] { alias R = M.Items[Xs...] }: M unbound; M with Items a family; M with Items a list. **Expected:** Open.R is pending; when Items is a family the result is its application; when Items is a list, E_PACK_EXPANSION_CONTEXT. **Pending:** PendingApplication keeps the receiver and segments (resolve.rs:888-902); the element is classified only after binding (plan 469-470).
- **Tests:** none yet.
- **State:** unverified. No test; path at resolve.rs:888-902; coverage of pending receivers is listed as remaining (RustResolver-Phase3-Log.md:277)
- **Closure:** A source test of the pending, family and value outcomes
- **History:** 2026-11-01 03:40 AEDT created as unverified (Stage 0 draft).
- **History:** 2026-11-01, G6AU continuation approval: D-16 decided; Apply the qualified approved ruling(s) to the expectation and closure test; earlier source observations remain historical. No test result or state change is implied.


### P3-054: F[] on a defaulted family: defaults fill the fixed formals

- **Source:** dev-docs/VariadicTemplates-ImplementationPlan-DRAFT.md 716. **Rule:** D1. **Owning phase:** 3. **Closing stage:** 6.
- **Shape:** module Store[type T = Integer] {}: alias A = Store[]; alias B = Store[Integer]. **Expected:** A and B are the same instance. **Pending:** none.
- **Tests:** native/resolver/tests/template_sources.rs::family_result_surfaces_bind_the_formals_completed_arguments_including_packs - M[] with a formal default equals Good[Integer]; native/resolver/tests/templates.rs::fixed_defaults_use_prior_bindings_and_the_pack_keeps_one_slot - kernel: empty actuals fill defaults; native/resolver/tests/template_sources.rs::many_defaults_referencing_the_first_formal_do_not_rescan_the_prefix_chain - Many[] resolves; value not checked.
- **State:** unverified. F[] on a family's own defaults is never compared with the explicit application; the formal-default case is asserted (template_sources.rs:124-136); kernel templates.rs:80-99; the Many[] result is not checked (961-981)
- **Closure:** A source assertion that Store[] equals Store[Integer]
- **History:** 2026-11-01 03:40 AEDT created as unverified (Stage 0 draft).

### P3-055: F[] on a family with a required formal gives E_ARITY

- **Source:** dev-docs/VariadicTemplates-ImplementationPlan-DRAFT.md 716. **Rule:** D1. **Owning phase:** 3. **Closing stage:** 6.
- **Shape:** module Box[type T] {}: alias A = Box[]. **Expected:** E_ARITY (missing required template argument) at the application. **Pending:** none.
- **Tests:** none yet.
- **State:** unverified. No test of a missing required argument; path at binder.rs:48-52, reached through source_binding.rs:705-745
- **Closure:** A source test asserts the E_ARITY code and position
- **History:** 2026-11-01 03:40 AEDT created as unverified (Stage 0 draft).

### P3-056: F[] on a variadic family binds an empty pack

- **Source:** dev-docs/VariadicTemplates-ImplementationPlan-DRAFT.md 716. **Rule:** D1; D2. **Owning phase:** 3. **Closing stage:** 6.
- **Shape:** Outer[].Inner[].Result; Count[].Result; Index[].Empty. **Expected:** Tuple[]; the empty specialization is selected; Args...[0] on the empty pack gives E_PACK_INDEX. **Pending:** none.
- **Tests:** native/resolver/tests/data/templates/expansions.garns:empty - Outer[].Inner[] binds empty packs, giving Tuple[]; native/resolver/tests/data/templates/peeling.garns:empty - Count[] selects the empty specialization; native/resolver/tests/template_sources.rs::pack_index_errors_and_pending_lengths_are_positioned - Index[].Empty gives a positioned E_PACK_INDEX; native/resolver/tests/templates.rs::fixed_defaults_use_prior_bindings_and_the_pack_keeps_one_slot - kernel empty pack slot.
- **State:** passed. expansions.expected:3; peeling.expected:1; template_sources.rs:588-603; suite 140/140 (RustResolver-ConvergenceReview-2026-11-01.md:42)
- **Closure:** Recorded: the cited goldens and source test run in the normal suite
- **History:** 2026-11-01 03:40 AEDT created as passed (Stage 0 draft).

### P3-057: F[] on an indexable value gives E_INDEX_EMPTY

- **Source:** dev-docs/VariadicTemplates-ImplementationPlan-DRAFT.md 717. **Rule:** D1; section 3. **Owning phase:** 3. **Closing stage:** 6.
- **Shape:** module Values[public value Items:list[Integer]] {}: alias A = Values[[10, 20]].Items[]. **Expected:** E_INDEX_EMPTY at the empty bracket. **Pending:** none.
- **Tests:** native/resolver/tests/probe_sources.rs::constant_index_failures_use_index_type_and_length_evidence - [M.Missing][] and M.values[] inside supports, by code only (Phase 4 context).
- **State:** unverified. Only guard-context cases, checked by code only (probe_sources.rs:450,454); the unguarded path at constants.rs:239-240 is untested; resolve.rs:913-914 also gives this code for receivers that are neither families nor values
- **Closure:** An unguarded source test asserts the code and position
- **History:** 2026-11-01 03:40 AEDT created as unverified (Stage 0 draft).
- **History:** 2026-11-01, G6AU continuation approval: D-18 decided; Apply the qualified approved ruling(s) to the expectation and closure test; earlier source observations remain historical. No test result or state change is implied.


### P3-058: F[] with a pending receiver stays pending

- **Source:** dev-docs/VariadicTemplates-ImplementationPlan-DRAFT.md 717. **Rule:** D1; H3. **Owning phase:** 3. **Closing stage:** 6.
- **Shape:** module Owner { public module Maker[type T = Integer] {} } module Open[module M] { alias R = M.Maker[] }: Open.R; Open[Owner].R. **Expected:** Open.R is pending; after binding, the empty application of Owner.Maker. **Pending:** PendingApplication with no segments (resolve.rs:888-902), rechecked by re-resolution once concrete.
- **Tests:** none yet.
- **State:** unverified. No test; path at resolve.rs:888-902; the general rechecking driver is not finished (RustResolver-Phase3-Log.md:143-145)
- **Closure:** A source test of the pending and the bound results
- **History:** 2026-11-01 03:40 AEDT created as unverified (Stage 0 draft).
- **History:** 2026-11-01, G6AU continuation approval: D-16 decided; Apply the qualified approved ruling(s) to the expectation and closure test; earlier source observations remain historical. No test result or state change is implied.


### P3-059: F and F[] keep distinct identities

- **Source:** dev-docs/VariadicTemplates-ImplementationPlan-DRAFT.md 718. **Rule:** D1; H1. **Owning phase:** 3. **Closing stage:** 6.
- **Shape:** module Store[type T = Integer] {}: Store versus Store[], directly and through a pack. **Expected:** Distinct terms; F never equals F[]. **Pending:** none.
- **Tests:** native/resolver/tests/template_sources.rs::pack_indexing_preserves_an_unapplied_family_and_its_explicit_empty_application - assert_ne for Store and Store[] (line 582); native/resolver/tests/data/templates/expansions.garns:captured_family and captured_application - Tuple[Outer] versus Tuple[Outer[]]; native/resolver/tests/data/templates/family_patterns.garns:captured_family and captured_application - Kind[Store] = Text, Kind[Store[]] = Integer; native/resolver/tests/templates.rs::captured_families_are_never_reformed_or_auto_applied - kernel assert_ne (line 166).
- **State:** passed. template_sources.rs:574-586; expansions.expected:4-5; family_patterns.expected:4-5; templates.rs:166; suite 140/140 (RustResolver-ConvergenceReview-2026-11-01.md:42)
- **Closure:** Recorded: the cited tests run in the normal suite
- **History:** 2026-11-01 03:40 AEDT created as passed (Stage 0 draft).

### P3-060: D4 row 1: [T, Rest...] vs [T, U] on [A, B] selects [T, U]

- **Source:** dev-docs/VariadicTemplates-ImplementationPlan-DRAFT.md 722; D4 table 214. **Rule:** D4 (200-209). **Owning phase:** 3. **Closing stage:** 6.
- **Shape:** module F[...Xs]; specialize[type T, ...Rest] F[T, Rest...] and specialize[type T, type U] F[T, U]; F[Integer, Text]; both declaration orders. **Expected:** [T, U] candidate selected in both declaration orders (no fixed-count or order tiebreak). **Pending:** dependent arguments defer selection (specializations.rs:598-600); concrete recheck selects [T, U].
- **Tests:** native/resolver/tests/templates.rs::d4_ordering_has_no_fixed_count_or_declaration_order_tiebreak (kernel Store::select, both orders, lines 380-381).
- **State:** unverified. Kernel only; no source program in the suite. Scratch source run at c46fa30 selected [T, U] (native/resolver/src/templates/matching.rs:379-412)
- **Closure:** Source test or golden selecting [T, U] for F[Integer, Text] in both declaration orders, in the normal suite
- **History:** 2026-11-01 03:40 AEDT created as unverified (Stage 0 draft).
- **History:** 2026-11-01, G6AU continuation approval: D-24 decided; Apply the qualified approved ruling(s) to the expectation and closure test; earlier source observations remain historical. No test result or state change is implied.


### P3-061: D4 row 2: [T, Rest...] vs [Integer, Rest...] on [Integer, B] selects [Integer, Rest...]

- **Source:** dev-docs/VariadicTemplates-ImplementationPlan-DRAFT.md 722; D4 table 215. **Rule:** D4 (200-209). **Owning phase:** 3. **Closing stage:** 6.
- **Shape:** module Choose[...Xs]; [type T, ...R] Choose[T, R...] vs [...R] Choose[Integer, R...]; Choose[Integer, Boolean]; both orders. **Expected:** [Integer, Rest...] selected in both declaration orders. **Pending:** dependent arguments defer selection; concrete recheck selects the same candidate.
- **Tests:** native/resolver/tests/template_sources.rs::source_specialization_ordering_and_ambiguity_follow_sequence_subsumption (source; general candidate declared first only); native/resolver/tests/templates.rs::d4_ordering_has_no_fixed_count_or_declaration_order_tiebreak (kernel, one order, line 382).
- **State:** unverified. native/resolver/tests/template_sources.rs:839-845 asserts the selection in one declaration order; the reversed order is not asserted at source level
- **Closure:** Add the reversed declaration order to the source test
- **History:** 2026-11-01 03:40 AEDT created as unverified (Stage 0 draft).

### P3-062: D4 row 3: [Integer, Rest...] vs [T, U] on [Integer, Text] is ambiguous

- **Source:** dev-docs/VariadicTemplates-ImplementationPlan-DRAFT.md 722; D4 table 216. **Rule:** D4 (207-209). **Owning phase:** 3. **Closing stage:** 6.
- **Shape:** Choose[...Xs]; [type T, type U] Choose[T, U] vs [...R] Choose[Integer, R...]; Choose[Integer, Text]; both orders. **Expected:** E_SPECIALIZATION_AMBIGUOUS at the application bracket, in both declaration orders. **Pending:** none beyond deferred selection for dependent arguments.
- **Tests:** native/resolver/tests/template_sources.rs::source_specialization_ordering_and_ambiguity_follow_sequence_subsumption (code only, one order); native/resolver/tests/templates.rs::d4_ordering_has_no_fixed_count_or_declaration_order_tiebreak (kernel line 383; winner() maps Ambiguous and None alike).
- **State:** unverified. template_sources.rs:847-854 asserts the code for one order, position not asserted; kernel helper templates.rs:361-364 cannot tell ambiguity from no match
- **Closure:** Source test asserting code and position in both declaration orders
- **History:** 2026-11-01 03:40 AEDT created as unverified (Stage 0 draft).

### P3-063: D4 row 4: [] vs [T, Rest...] on [] selects []

- **Source:** dev-docs/VariadicTemplates-ImplementationPlan-DRAFT.md 722; D4 table 217. **Rule:** D4 (179-183, 200-209). **Owning phase:** 3. **Closing stage:** 6.
- **Shape:** module Count[...Xs]; specialize module Count[] and specialize[type H, ...Tail] Count[H, Tail...]; Count[].Result. **Expected:** the [] specialization is selected; [T, Rest...] does not match an empty sequence. **Pending:** none.
- **Tests:** native/resolver/tests/data/templates/peeling.garns:empty (golden: Count[].Result = Integer with a bodyless primary); native/resolver/tests/templates.rs::d4_ordering_has_no_fixed_count_or_declaration_order_tiebreak (kernel line 385).
- **State:** passed. peeling.expected:1 run by template_goldens.rs::reviewed_template_examples_match_their_expected_results (not ignored); bodyless primary (peeling.garns:1) makes any other outcome an error
- **Closure:** Met; keep the golden in the normal suite
- **History:** 2026-11-01 03:40 AEDT created as passed (Stage 0 draft).

### P3-064: D4 row 5: [T, Label, Rest...] vs [T, Rest...] on [A, "x"] selects the longer prefix

- **Source:** dev-docs/VariadicTemplates-ImplementationPlan-DRAFT.md 722; D4 table 218. **Rule:** D4 (202-205). **Owning phase:** 3. **Closing stage:** 6.
- **Shape:** F[...Xs]; specialize[type T, value Label:Text, ...Rest] F[T, Label, Rest...] vs [type T, ...Rest] F[T, Rest...]; F[Integer, "x"]; both orders. **Expected:** [T, Label, Rest...] selected in both declaration orders. **Pending:** dependent arguments defer selection.
- **Tests:** none yet.
- **State:** unverified. No test. Scratch source run at c46fa30 selected it in both orders (prefix subsumption, matching.rs:328-365)
- **Closure:** Source test or golden in both declaration orders
- **History:** 2026-11-01 03:40 AEDT created as unverified (Stage 0 draft).

### P3-065: D4 row 6: [Tuple[A...], Tuple[B...]] vs [Tuple[A...], Tuple[Integer, B...]] selects the second

- **Source:** dev-docs/VariadicTemplates-ImplementationPlan-DRAFT.md 722; D4 table 219, 222-224. **Rule:** D4 (191-195, 222-224). **Owning phase:** 3. **Closing stage:** 6.
- **Shape:** module Tuple[...Items]; F[module X, module Y] (plan 222 says type X, type Y); the two patterns; F[Tuple[Text], Tuple[Integer]]; both orders. **Expected:** second candidate selected in both orders; subsumption applied sequence by sequence. **Pending:** dependent arguments defer selection.
- **Tests:** native/resolver/tests/templates.rs::several_sequences_and_repeated_tails_deduce_without_leaked_captures (kernel deduction of the second pattern, no ordering).
- **State:** unverified. No ordering test. As written (type formals) registration fails E_SPECIALIZATION_KIND (specializations.rs:322-331; type formals reject modules, also garns/frontend/template_core.py:11-18). With module formals a scratch run selected the second in both orders
- **Closure:** Decision request fixing the example's formal kinds (plan 222); then a source test in both orders
- **History:** 2026-11-01 03:40 AEDT created as unverified (Stage 0 draft).
- **History:** 2026-11-01, G6AU continuation approval: D-27 decided; Apply the qualified approved ruling(s) to the expectation and closure test; earlier source observations remain historical. No test result or state change is implied.


### P3-066: D4 row 7: [Tuple[Integer, A...], Tuple[B...]] vs [Tuple[A...], Tuple[Integer, B...]] is ambiguous

- **Source:** dev-docs/VariadicTemplates-ImplementationPlan-DRAFT.md 722; D4 table 220, 222-224. **Rule:** D4 (207-209, 222-224). **Owning phase:** 3. **Closing stage:** 6.
- **Shape:** Tuple[...Items]; F[module X, module Y] (plan says type formals); F[Tuple[Integer], Tuple[Integer]]; both orders. **Expected:** E_SPECIALIZATION_AMBIGUOUS at the application, both orders. **Pending:** none beyond deferred selection.
- **Tests:** none yet.
- **State:** unverified. No test. Scratch with module formals: E_SPECIALIZATION_AMBIGUOUS 5:33; as written, E_SPECIALIZATION_KIND at registration
- **Closure:** Same kind decision as row 6; source test with code and position in both orders
- **History:** 2026-11-01 03:40 AEDT created as unverified (Stage 0 draft).
- **History:** 2026-11-01, G6AU continuation approval: D-27 decided; Apply the qualified approved ruling(s) to the expectation and closure test; earlier source observations remain historical. No test result or state change is implied.


### P3-067: Nested sequence patterns F[Box[H, T...]]

- **Source:** dev-docs/VariadicTemplates-ImplementationPlan-DRAFT.md 723; D4 189-190. **Rule:** D4 (189-190). **Owning phase:** 3. **Closing stage:** 6.
- **Shape:** module Box[...Items]; F[module X] { R = 0 }; specialize[type H, ...T] F[Box[H, T...]] { R = pack_length[T...] + 1 }. **Expected:** F[Box[]].R = 0 (primary), F[Box[Integer]].R = 1, F[Box[Integer, Text, Boolean]].R = 3. **Pending:** dependent Box arguments defer selection.
- **Tests:** native/resolver/tests/templates.rs::several_sequences_and_repeated_tails_deduce_without_leaked_captures (kernel, sequence inside an application); native/resolver/tests/data/templates/family_patterns.garns:applied_pack (golden, F[Xs...] in a family-variable pattern, no fixed head).
- **State:** unverified. No source test with a fixed head inside a nested sequence; scratch run at c46fa30 gave 0, 1, 3
- **Closure:** Source test or golden with empty, one and many tails
- **History:** 2026-11-01 03:40 AEDT created as unverified (Stage 0 draft).

### P3-068: Several specialization packs with independent empty, one and many bindings each

- **Source:** dev-docs/VariadicTemplates-ImplementationPlan-DRAFT.md 724-726; D4 191-195. **Rule:** D4 (191-195); D2. **Owning phase:** 3. **Closing stage:** 6.
- **Shape:** Tuple[...Items]; F[module X, module Y] { R = 99 }; specialize[...A, ...B] F[Tuple[A...], Tuple[B...]] { R = pack_length[A...] * 10 + pack_length[B...] }; 3x3 lengths. **Expected:** R = 10*len(A) + len(B) for all nine empty/one/many pairs. **Pending:** dependent arguments defer selection.
- **Tests:** native/resolver/tests/templates.rs::several_sequences_and_repeated_tails_deduce_without_leaked_captures (kernel, one length pair); native/resolver/tests/packs.rs::valid_pack_uses_are_accepted (declaration only, line 40).
- **State:** unverified. Kernel covers one pair; no source test. Scratch (module formals) gave 0, 1, 30, 13 for (0,0), (0,1), (3,0), (1,3)
- **Closure:** Source test or golden covering all nine pairs
- **History:** 2026-11-01 03:40 AEDT created as unverified (Stage 0 draft).

### P3-069: Same pack variable in two sequences binds only equal sequences

- **Source:** dev-docs/VariadicTemplates-ImplementationPlan-DRAFT.md 726; D4 186-188. **Rule:** D4 (186-188). **Owning phase:** 3. **Closing stage:** 6.
- **Shape:** F[module X, module Y] { R = 0 }; specialize[...A] F[Tuple[A...], Tuple[A...]] { R = 1 }; equal, both empty, unequal length. **Expected:** equal (including both empty) selects the candidate with A bound once; unequal lengths select the primary. **Pending:** none.
- **Tests:** native/resolver/tests/templates.rs::several_sequences_and_repeated_tails_deduce_without_leaked_captures (kernel lines 342-349).
- **State:** unverified. Kernel only; scratch source gave 1 (equal), 1 (both empty), 0 (unequal length)
- **Closure:** Source test or golden
- **History:** 2026-11-01 03:40 AEDT created as unverified (Stage 0 draft).

### P3-070: A declared specialization pack occurring in no sequence is the unused-capture error

- **Source:** dev-docs/VariadicTemplates-ImplementationPlan-DRAFT.md 727; D4 193-195. **Rule:** D4 (193-195); P0-1 rule 4. **Owning phase:** 3. **Closing stage:** 6.
- **Shape:** module Tuple[...Items]; module F[module X]; specialize[...A, ...B] module F[Tuple[A...]] {}; no create or use. **Expected:** E_UNBOUND_SPECIALIZATION_PARAMETER at the specialization declaration naming B, with no create or use. **Pending:** none.
- **Tests:** native/resolver/tests/template_sources.rs::unused_specialization_formals_and_equivalent_patterns_are_declaration_errors (non-pack formal only).
- **State:** unverified. Check at specializations.rs:155-170 includes packs; no pack test. Scratch: E_UNBOUND_SPECIALIZATION_PARAMETER 3:1 naming B, raised at registration on first resolve (resolve.rs:221)
- **Closure:** Source test with an unused pack asserting code and position
- **History:** 2026-11-01 03:40 AEDT created as unverified (Stage 0 draft).

### P3-071: F[A..., B...] and Tuple[A..., Integer] in a pattern give E_PACK_PATTERN

- **Source:** dev-docs/VariadicTemplates-ImplementationPlan-DRAFT.md 727-728; D4 196-197. **Rule:** D4 (196-197); section 3. **Owning phase:** 3. **Closing stage:** 6.
- **Shape:** specialize[...A, ...B] module C[A..., B...] {}; specialize[...A] module D[Tuple[A..., Integer]] {}; no create or use. **Expected:** E_PACK_PATTERN at the second tail (B...) and at the non-last tail (A...), reported with no create or use. **Pending:** none.
- **Tests:** native/resolver/tests/packs.rs::specialization_pattern_shape_d4 (codes only, declaration time).
- **State:** unverified. packs.rs:118-119 assert codes only; positions from native/resolver/src/declarations/packs.rs:376-383 not asserted. Declaration-time check (plan 246)
- **Closure:** Assert code and column for both shapes
- **History:** 2026-11-01 03:40 AEDT created as unverified (Stage 0 draft).

### P3-072: Repeated pack-variable equality: same length and pairwise-equal identity

- **Source:** dev-docs/VariadicTemplates-ImplementationPlan-DRAFT.md 729; D4 186-188. **Rule:** D4 (186-188). **Owning phase:** 3. **Closing stage:** 6.
- **Shape:** specialize[...A] F[Tuple[A...], Tuple[A...]]; F[Tuple[Text, Integer], Tuple[Text, Boolean]]; alias-equal elements (Names.I = Integer). **Expected:** equal length with one differing element selects the primary; alias-equivalent elements compare equal; no captures leak to the fallback. **Pending:** none.
- **Tests:** native/resolver/tests/templates.rs::several_sequences_and_repeated_tails_deduce_without_leaked_captures (kernel, length mismatch only); native/resolver/tests/templates.rs::duplicate_patterns_are_alpha_normalized_with_capture_equality_preserved (scalar repeated captures).
- **State:** unverified. capture() compares by equivalent() (matching.rs:144-150); no equal-length element-mismatch test; scratch gave the primary for that case
- **Closure:** Source test for element mismatch at equal length, alias-equivalent elements and no leaked captures
- **History:** 2026-11-01 03:40 AEDT created as unverified (Stage 0 draft).

### P3-073: Duplicate-pattern registration via sequence subsumption

- **Source:** dev-docs/VariadicTemplates-ImplementationPlan-DRAFT.md 730; D4 226-229. **Rule:** D4 (226-229). **Owning phase:** 3. **Closing stage:** 6.
- **Shape:** F[...Xs]; specialize[type T, ...R] F[T, R...] and specialize[type U, ...S] F[U, S...]; control [type U, type V, ...S] F[U, V, S...]. **Expected:** E_DUPLICATE_SPECIALIZATION at the second declaration with notes for both; the control registers and is more specific. **Pending:** none.
- **Tests:** native/resolver/tests/templates.rs::duplicate_patterns_are_alpha_normalized_with_capture_equality_preserved (kernel, no sequences); native/resolver/tests/template_sources.rs::unused_specialization_formals_and_equivalent_patterns_are_declaration_errors (list[A] vs list[B]); native/resolver/tests/template_sources.rs::duplicate_guard_renaming_uses_pattern_order_instead_of_formal_declaration_order (guarded duplicates).
- **State:** unverified. Registration hashes an alpha-normalized PatternKey with Sequence shapes (matching.rs:33-56, 74-86) rather than two-way subsumption; no sequence test. Scratch: E_DUPLICATE_SPECIALIZATION 3:1; control selected
- **Closure:** Source test with sequence duplicates and the control; show the key equals two-way subsumption
- **History:** 2026-11-01 03:40 AEDT created as unverified (Stage 0 draft).

### P3-074: Seam for 734: pack_length is an exact IntegerValue usable in value positions

- **Source:** dev-docs/VariadicTemplates-ImplementationPlan-DRAFT.md 734 (Phase 3 seam); D5 252-253. **Rule:** D5 (252-253); Phase 3 seam row for the Phase 4 guard case. **Owning phase:** 3. **Closing stage:** 6.
- **Shape:** F[value N:Integer] { R = N }; module Open[...Xs] { L = pack_length[Xs...]; G = F[pack_length[Xs...]].R }. **Expected:** Open[Integer, Text].G = 2; pack_length[] = 0; Open.L and Open.G pending. **Pending:** pending pack gives a pending length (indexing.rs:216-224), resolved when bound.
- **Tests:** native/resolver/tests/template_sources.rs::source_pack_indexing_builtins_and_elementwise_indexing_share_identities (Size = 2); native/resolver/tests/template_sources.rs::pack_builtin_shadowing_uses_normal_lexical_binding (pack_length[] = 0); native/resolver/tests/data/templates/family_patterns.garns:applied_pack (2).
- **State:** unverified. Concrete values asserted; pending length and recheck not in the suite; scratch gave PendingApplication, PendingValue, then 2
- **Closure:** Add a pending-then-bound pack_length test
- **History:** 2026-11-01 03:40 AEDT created as unverified (Stage 0 draft).

### P3-075: Args...[I] and pack_element[I, Args...] return the same type, value, family and bound-module elements

- **Source:** dev-docs/VariadicTemplates-ImplementationPlan-DRAFT.md 735-736; D5 240-251. **Rule:** D5 (240-251). **Owning phase:** 3. **Closing stage:** 6.
- **Shape:** module Index[...Args] { A = Args...[i]; P = pack_element[i, Args...] } over type, value, family (Store) and bound-module (Store[]) elements. **Expected:** A and P have identical TermIds at each index for every element category. **Pending:** see the cross-form pending row.
- **Tests:** native/resolver/tests/template_sources.rs::source_pack_indexing_builtins_and_elementwise_indexing_share_identities (types, different indices per form); native/resolver/tests/template_sources.rs::pack_indexing_preserves_an_unapplied_family_and_its_explicit_empty_application (family and bound module, one form each); native/resolver/tests/probe_sources.rs::causal_pack_indices_form_one_pattern_element_and_preserve_the_work_bound (module elements, both forms, in a probe).
- **State:** unverified. No same-index comparison across forms per category; value elements only via pack_element (template_sources.rs:665-685). Scratch: Index[1, 2] gives 1 for both forms
- **Closure:** One cross-form source test per element category asserting equal TermIds
- **History:** 2026-11-01 03:40 AEDT created as unverified (Stage 0 draft).

### P3-076: Cross-form tests compare result identity, diagnostics and pending state for every index case

- **Source:** dev-docs/VariadicTemplates-ImplementationPlan-DRAFT.md 736-737; D5 249-251. **Rule:** D5 (249-251). **Owning phase:** 3. **Closing stage:** 6.
- **Shape:** per index case (in range, non-Integer, negative, beyond length, pending index, pending pack, zip mismatch) both X...[I] and pack_element[I, X...]. **Expected:** same result TermId, same code and message at each form's index site, same pending outcome. **Pending:** both forms stay pending until bound, then give the same result.
- **Tests:** native/resolver/tests/template_sources.rs::pack_index_errors_and_pending_lengths_are_positioned (mixed forms; pending only for X...[I]).
- **State:** unverified. No per-case cross-form test. Open pending terms differ: PendingPackIndex (indexing.rs:118-129) vs PendingApplication (indexing.rs:203-206); scratch: F[Xs...[0]] != F[pack_element[0, Xs...]] while open. Codes and messages matched in scratch for true, -1 and 3
- **Closure:** Cross-form matrix test; decide whether open pending identities must be equal
- **History:** 2026-11-01 03:40 AEDT created as unverified (Stage 0 draft).
- **History:** 2026-11-01, G6AU continuation approval: D-17 decided; Apply the qualified approved ruling(s) to the expectation and closure test; earlier source observations remain historical. No test result or state change is implied.


### P3-077: Box[Args]...[0] indexes the elementwise expansion

- **Source:** dev-docs/VariadicTemplates-ImplementationPlan-DRAFT.md 738; D5 238-241. **Rule:** D5 (238-241). **Owning phase:** 3. **Closing stage:** 6.
- **Shape:** module Box[type T]; module Index[...Args] { W = Box[Args]...[0] }; Index[Integer, Text].W vs Box[Integer]. **Expected:** same TermId as Box[Integer]; exactly one element formed. **Pending:** pending Args leaves a PendingPackIndex rechecked when bound.
- **Tests:** native/resolver/tests/template_sources.rs::source_pack_indexing_builtins_and_elementwise_indexing_share_identities (Box[Args]...[1].Item = Text); native/resolver/tests/template_sources.rs::indexing_a_long_elementwise_pattern_forms_only_one_element (one element formed); native/resolver/tests/templates.rs::forwarding_zip_elementwise_and_indexing_preserve_element_identity (kernel identity).
- **State:** unverified. Source asserts a member of element 1 and the formation count, not element identity; scratch: Index[Integer, Text].W == Box[Integer]
- **Closure:** Source assertion of identity with the written application
- **History:** 2026-11-01 03:40 AEDT created as unverified (Stage 0 draft).

### P3-078: Indexing a zipped multi-pack pattern

- **Source:** dev-docs/VariadicTemplates-ImplementationPlan-DRAFT.md 738; D5 245-246. **Rule:** D5 (245-246); D3 zip rule. **Owning phase:** 3. **Closing stage:** 6.
- **Shape:** Outer[...Ks] { Inner[...Vs] { R = Pair[Ks, Vs]...[0] } }; Outer[Integer, Text].Inner[Text, Integer].R vs Pair[Integer, Text]. **Expected:** same TermId as Pair[Integer, Text]. **Pending:** a pending pack defers the index until bound.
- **Tests:** native/resolver/tests/templates.rs::forwarding_zip_elementwise_and_indexing_preserve_element_identity (kernel lines 277-283).
- **State:** unverified. Kernel only; scratch source gave Pair[Integer, Text] with equal identity
- **Closure:** Source test
- **History:** 2026-11-01 03:40 AEDT created as unverified (Stage 0 draft).

### P3-079: Length mismatch is reported before indexing a zipped pattern

- **Source:** dev-docs/VariadicTemplates-ImplementationPlan-DRAFT.md 739; D5 245-246. **Rule:** D5 (245-246); D3. **Owning phase:** 3. **Closing stage:** 6.
- **Shape:** same Outer/Inner; Outer[Integer, Text].Inner[Text].R where index 0 exists in both packs. **Expected:** E_PACK_LENGTH_MISMATCH at the ...[ site. **Pending:** a pending pack defers the length check until bound.
- **Tests:** native/resolver/tests/templates.rs::forwarding_zip_elementwise_and_indexing_preserve_element_identity (kernel lines 311-316).
- **State:** unverified. Kernel only; check at resolve.rs:1255-1258 and 1332-1350; scratch source gave E_PACK_LENGTH_MISMATCH 2:81
- **Closure:** Source test asserting code and position
- **History:** 2026-11-01 03:40 AEDT created as unverified (Stage 0 draft).

### P3-080: pack_element[I, Integer, Rest...] over a concatenation

- **Source:** dev-docs/VariadicTemplates-ImplementationPlan-DRAFT.md 740; D5 247-249. **Rule:** D5 (247-249). **Owning phase:** 3. **Closing stage:** 6.
- **Shape:** module Index[...Rest] { P0/P1/P2 = pack_element[0/1/2, Integer, Rest...] }; Index[Text]; open Index. **Expected:** P0 = Integer, P1 = Text, P2 E_PACK_INDEX (out of range); open Rest pending. **Pending:** pending Rest gives a pending result (indexing.rs:226-266), resolved when bound.
- **Tests:** native/resolver/tests/template_sources.rs::recursive_peeling_with_pack_element_does_not_copy_the_remaining_sequence (index 0 into the fixed head only).
- **State:** unverified. Suite never indexes into or past the Rest segment; scratch gave Integer, Text, E_PACK_INDEX 1:161, PendingApplication
- **Closure:** Source test for head, tail, out-of-range and pending
- **History:** 2026-11-01 03:40 AEDT created as unverified (Stage 0 draft).

### P3-081: Args...[0]... and ...[0] on a pattern with no pack both give E_EXPANSION_NOT_PACK

- **Source:** dev-docs/VariadicTemplates-ImplementationPlan-DRAFT.md 741; D5 242-244. **Rule:** D5 (242-244); D3; section 3. **Owning phase:** 3. **Closing stage:** 6.
- **Shape:** module F[...Xs] { create Tuple[Xs...[0]...] as t }; { create Use[Integer...[0]] as t }. **Expected:** E_EXPANSION_NOT_PACK at the offending ... and ...[ sites. **Pending:** none.
- **Tests:** native/resolver/tests/packs.rs::expansion_sites_d3 (lines 107-108, codes only).
- **State:** unverified. Codes asserted, positions not (native/resolver/src/declarations/packs.rs:316-334; resolve.rs:1307-1313 at resolution). Declaration-time check (plan 246)
- **Closure:** Assert code and column for both shapes
- **History:** 2026-11-01 03:40 AEDT created as unverified (Stage 0 draft).

### P3-082: Non-Integer and out-of-range index at an explicit site are hard E_PACK_INDEX

- **Source:** dev-docs/VariadicTemplates-ImplementationPlan-DRAFT.md 742-743; D5 254-258. **Rule:** D5 (254-258). **Owning phase:** 3. **Closing stage:** 6.
- **Shape:** module Index[...Args] { Args...[true]; pack_element[true, Args...]; Args...[-1]; pack_element[-1, Args...]; Args...[3]; pack_element[3, Args...] }; Index[1]. **Expected:** E_PACK_INDEX, hard, at each index site, both forms. **Pending:** pending index or pack stays pending (indexing.rs:118-129).
- **Tests:** native/resolver/tests/template_sources.rs::pack_index_errors_and_pending_lengths_are_positioned (4 cases; code, file, column > 1).
- **State:** unverified. Args...[true] and pack_element[-1, ...] absent; exact column not asserted (template_sources.rs:592-597). Scratch: all six cases E_PACK_INDEX with matching messages
- **Closure:** Both forms x non-Integer, negative and beyond length with exact positions
- **History:** 2026-11-01 03:40 AEDT created as unverified (Stage 0 draft).

### P3-083: Index failure inside an immediate substitution makes the candidate nonviable (Phase 3 seam)

- **Source:** dev-docs/VariadicTemplates-ImplementationPlan-DRAFT.md 742-743; D5 256-258. **Rule:** D5 (256-258); P0-1 rule 1; Phase 3 seam (immediate-context failure seam). **Owning phase:** 3. **Closing stage:** 3.
- **Shape:** specialize[value N:Integer, ...Ys] F[N, Ys...] requires supports(Ys...[N].Key); supports(pack_element[pack_length[Ys...] - 1, Ys...].Key); closed contrast pack_element[true, M]. **Expected:** dependent out-of-range, negative or non-Integer index rejects the candidate (primary); closed index failure stays hard E_PACK_INDEX. **Pending:** pending index or pack keeps the probe pending without rejection, rechecked when bound.
- **Tests:** native/resolver/tests/data/templates/nested_probes.garns:selected_far (nonviable, beyond length); native/resolver/tests/data/templates/nested_probes.garns:selected_negative (nonviable, negative); native/resolver/tests/data/templates/nested_probes.garns:first_empty (nonviable, empty pack); native/resolver/tests/data/templates/nested_probes.garns:builtin_empty (nonviable, pack_element); native/resolver/tests/data/templates/nested_probes.garns:builtin_last_empty (nonviable, computed -1); native/resolver/tests/probe_sources.rs::constant_index_failures_use_index_type_and_length_evidence (pack_element[true, M] hard).
- **State:** unverified. Out-of-range and negative covered through probes; dependent non-Integer index not covered. Evidence selectors pack_index_uses.rs:41-63, 80-88 and pack_builtin_uses.rs:90-106; pending use selection reports E_CONSTANT_UNSUPPORTED (pack_index_uses.rs:65-76, pack_builtin_uses.rs:147-157)
- **Closure:** Direct candidate tests per failure kind and form, with closed contrasts, recorded by the Stage 3 decision record
- **History:** 2026-11-01 03:40 AEDT created as unverified (Stage 0 draft).

### P3-084: Args...[0] is not an unexpanded use

- **Source:** dev-docs/VariadicTemplates-ImplementationPlan-DRAFT.md 744; D5 242. **Rule:** D5 (242); D3. **Owning phase:** 3. **Closing stage:** 6.
- **Shape:** create Use[Rest...[0]]; create Use[Box[Rest]...[0]]; requires ... evaluate(Xs...[0] == 1); Index[Integer, Text].First. **Expected:** no E_PACK_UNEXPANDED at declaration or resolution; the index consumes the pack. **Pending:** none.
- **Tests:** native/resolver/tests/packs.rs::valid_pack_uses_are_accepted (no diagnostics); native/resolver/tests/template_sources.rs::source_pack_indexing_builtins_and_elementwise_indexing_share_identities (Args...[0] = Integer).
- **State:** passed. packs.rs:29-49 asserts empty diagnostics for Rest...[0], Box[Rest]...[0] and Xs...[0]; template_sources.rs:553-556 resolves Args...[0]
- **Closure:** Met by the cited tests
- **History:** 2026-11-01 03:40 AEDT created as passed (Stage 0 draft).

### P3-085: Builtins shadowed by a user declaration, while ...[ keeps working

- **Source:** dev-docs/VariadicTemplates-ImplementationPlan-DRAFT.md 745; D5 260-262. **Rule:** D5 (260-262). **Owning phase:** 3. **Closing stage:** 6.
- **Shape:** module pack_element[...Args] {}; module pack_length[...Args] {}; module Index[...Args] { First = Args...[0] }. **Expected:** pack_element[Integer] and pack_length[Integer] are user module applications with no error; Index[Integer].First = Integer. **Pending:** none.
- **Tests:** native/resolver/tests/template_sources.rs::pack_builtin_shadowing_uses_normal_lexical_binding (pack_length only; no ...[ in the shadowing scope).
- **State:** unverified. pack_element shadowing and ...[ under shadowing not asserted; scratch gave user applications and Integer
- **Closure:** Extend the test to pack_element and an ...[ use in the shadowing scope
- **History:** 2026-11-01 03:40 AEDT created as unverified (Stage 0 draft).

### P3-086: H6 value template argument: first, last and chained index, including pattern value positions

- **Source:** dev-docs/VariadicTemplates-ImplementationPlan-DRAFT.md 746-749; H6 515-519, 537-538. **Rule:** H6 rules 1, 5; D-6 bridge. **Owning phase:** 3. **Closing stage:** 6.
- **Shape:** module F[value N:Integer]; Limits.values = [10, 20], Limits.m = [[1, 2], [3, 4]]; F[Limits.values[0/1]], F[Limits.m[1][0]]; specialize module Pick[Limits.values[1]] with Pick[20]. **Expected:** N = 10, 20, 3; a pattern value position holding an index matches the equal literal (Pick[20] selects it). **Pending:** see the pending row.
- **Tests:** native/resolver/tests/template_sources.rs::source_constants_use_exact_arithmetic_typed_empty_lists_and_h6_indexing (index applied to an instance member, not inside an argument); native/values/tests/evaluation.rs::homogeneous_lists_empty_context_and_h6_indexing (kernel evaluator, first and chained).
- **State:** failing. Scratch at c46fa30: an index in a pattern value position fails registration with E_SPECIALIZATION_PATTERN 'nested pattern requires a family receiver' (specializations.rs:378-390) for [10, 20][1] and Limits.values[1], failing every query in the program; argument positions gave 10, 20, 3
- **Closure:** Pattern value positions accept constant indexing (with non-deduced replay where dependent); source tests for argument and pattern positions
- **History:** 2026-11-01 03:40 AEDT created as failing (Stage 0 draft).

### P3-087: H6 value template argument: index errors at an explicit site are hard

- **Source:** dev-docs/VariadicTemplates-ImplementationPlan-DRAFT.md 750-752; H6 529-536, 542-544. **Rule:** H6 rules 2-4, 7; D-6 bridge. **Owning phase:** 3. **Closing stage:** 6.
- **Shape:** F[Limits.values[-1]], F[Limits.values[2]], F[Limits.values["a"]], F[Limits.values[]], F[Limits.values[0, 1]]. **Expected:** E_CONSTANT_INVALID_VALUE (negative, beyond), E_INDEX_TYPE (Text), E_INDEX_EMPTY, E_ARITY; hard, at the index site. **Pending:** none.
- **Tests:** native/values/tests/evaluation.rs::homogeneous_lists_empty_context_and_h6_indexing (kernel codes).
- **State:** unverified. No resolver test; scratch gave all five codes, hard, positioned at the index (constants.rs:219-290)
- **Closure:** Source test asserting codes and positions
- **History:** 2026-11-01 03:40 AEDT created as unverified (Stage 0 draft).
- **History:** 2026-11-01, G6AU continuation approval: D-18 decided; Apply the qualified approved ruling(s) to the expectation and closure test; earlier source observations remain historical. No test result or state change is implied.


### P3-088: H6 value template argument: dependent index error during immediate substitution is nonviable

- **Source:** dev-docs/VariadicTemplates-ImplementationPlan-DRAFT.md 750-752; H6 542-544. **Rule:** H6 rule 7; P0-1 rule 1; D-6 bridge with the immediate-context seam (probe route runs inside a requires clause). **Owning phase:** 3. **Closing stage:** 3.
- **Shape:** specialize[value X:Integer] Pick[X, [10, 20][X] + 0] with Pick[5, 10]; specialize[value Items:list[Integer]] Choose[Items] requires supports(F[Items[1]]) with Choose[[0]]. **Expected:** candidate rejected and primary selected in both routes; E_INDEX_EMPTY and E_ARITY stay hard. **Pending:** pending list or index keeps the candidate open, rechecked when concrete.
- **Tests:** none yet.
- **State:** failing. Scratch at c46fa30: non-deduced replay gives hard E_CONSTANT_INVALID_VALUE 2:44 (replay errors propagate with ? at specializations.rs:651-665; existing-language P[T, X, X + 1] with T = Text is also hard). Probe route nonviable. Reference replays under interface(dependent=True) with can_reject (garns/frontend/specialization.py:229-236, 353-360)
- **Closure:** Replay failures go through can_reject; source tests for both routes plus a closed contrast
- **History:** 2026-11-01 03:40 AEDT created as failing (Stage 0 draft).
- **History:** 2026-11-01, G6AU continuation approval: D-18 decided; Apply the qualified approved ruling(s) to the expectation and closure test; earlier source observations remain historical. No test result or state change is implied.


### P3-089: H6 value template argument: pending list and pending index stay pending, then resolve

- **Source:** dev-docs/VariadicTemplates-ImplementationPlan-DRAFT.md 753; H6 539-541. **Rule:** H6 rule 6; D-6 bridge. **Owning phase:** 3. **Closing stage:** 6.
- **Shape:** module Open[value xs:list[Integer], value i:Integer] { R = F[xs[i]].Result; I = F[[10, 20][i]].Result }. **Expected:** Open.R and Open.I pending; Open[[10, 20], 1].R = 20; Open[[10, 20], 0].I = 10. **Pending:** pending until both operands bind; resolved per bound environment.
- **Tests:** none yet.
- **State:** unverified. No test; scratch gave PendingValue, then 20 and 10 (constants.rs:102-104, 258-267)
- **Closure:** Source test
- **History:** 2026-11-01 03:40 AEDT created as unverified (Stage 0 draft).
- **History:** 2026-11-01, G6AU continuation approval: D-17 decided; Apply the qualified approved ruling(s) to the expectation and closure test; earlier source observations remain historical. No test result or state change is implied.


### P3-090: H6 value template argument: selected element type checked against the formal's type

- **Source:** dev-docs/VariadicTemplates-ImplementationPlan-DRAFT.md 754-755; H6 537-538. **Rule:** H6 rule 5; D-6 bridge. **Owning phase:** 3. **Closing stage:** 6.
- **Shape:** module F[value N:Integer]; Limits.names = ["a"]; F[Limits.names[0]]. **Expected:** E_CONSTANT_OPERAND_TYPE at the argument. **Pending:** none.
- **Tests:** native/resolver/tests/template_sources.rs::captured_value_admission_matches_scalar_admission_without_reforming (literal true, not an index).
- **State:** unverified. No indexed case; scratch gave E_CONSTANT_OPERAND_TYPE 'constant has wrong result type' (native/values/src/evaluate.rs:151-160)
- **Closure:** Source test
- **History:** 2026-11-01 03:40 AEDT created as unverified (Stage 0 draft).

### P3-091: H6 value template argument: a string receiver is rejected

- **Source:** dev-docs/VariadicTemplates-ImplementationPlan-DRAFT.md 757; H6 529-530. **Rule:** H6 rule 1; D-6 bridge. **Owning phase:** 3. **Closing stage:** 6.
- **Shape:** Limits.text = "ab"; F[Limits.text[0]]. **Expected:** positioned rejection; the plan fixes no code (Rust gives E_CONSTANT_OPERAND_TYPE). **Pending:** none.
- **Tests:** none yet.
- **State:** unverified. No test; scratch gave E_CONSTANT_OPERAND_TYPE 'indexing requires a list' (constants.rs:268-274)
- **Closure:** Confirm the code, then a source test
- **History:** 2026-11-01 03:40 AEDT created as unverified (Stage 0 draft).
- **History:** 2026-11-01, G6AU continuation approval: D-18 decided; Apply the qualified approved ruling(s) to the expectation and closure test; earlier source observations remain historical. No test result or state change is implied.


### P3-092: H6 pack element: first, last and chained index, including pattern positions

- **Source:** dev-docs/VariadicTemplates-ImplementationPlan-DRAFT.md 746-749; H6 515-519; H3 464-466. **Rule:** H6 rules 1, 5, 8; H3; D-6 bridge. **Owning phase:** 3. **Closing stage:** 6.
- **Shape:** module Tuple[...Xs]; Tuple[Limits.values[1]] vs Tuple[20]; Tuple[Limits.m[1][0]] vs Tuple[3]; specialize module Count[[10, 20][1]] with Count[20]. **Expected:** element is the selected constant with the literal's identity; the pattern matches Count[20]. **Pending:** see the pending row.
- **Tests:** native/values/tests/evaluation.rs::homogeneous_lists_empty_context_and_h6_indexing (kernel evaluator).
- **State:** failing. Scratch at c46fa30: a pattern element fails registration E_SPECIALIZATION_PATTERN 2:33 (specializations.rs:270, 378-390); application positions equal Tuple[20] and Tuple[3]
- **Closure:** Pattern elements accept constant indexing; source tests for application and pattern positions
- **History:** 2026-11-01 03:40 AEDT created as failing (Stage 0 draft).

### P3-093: H6 pack element: index errors at an explicit site are hard

- **Source:** dev-docs/VariadicTemplates-ImplementationPlan-DRAFT.md 750-752; H6 529-536. **Rule:** H6 rules 2-4, 7; D-6 bridge. **Owning phase:** 3. **Closing stage:** 6.
- **Shape:** Tuple[Limits.values[5]], [-1], ["a"], [], [0, 1]. **Expected:** E_CONSTANT_INVALID_VALUE, E_INDEX_TYPE, E_INDEX_EMPTY, E_ARITY; hard at the index. **Pending:** none.
- **Tests:** native/values/tests/evaluation.rs::homogeneous_lists_empty_context_and_h6_indexing (kernel codes).
- **State:** unverified. No resolver test; scratch gave all codes hard and positioned (constants.rs:219-290)
- **Closure:** Source test with codes and positions
- **History:** 2026-11-01 03:40 AEDT created as unverified (Stage 0 draft).
- **History:** 2026-11-01, G6AU continuation approval: D-18 decided; Apply the qualified approved ruling(s) to the expectation and closure test; earlier source observations remain historical. No test result or state change is implied.


### P3-094: H6 pack element: dependent index error during immediate substitution is nonviable

- **Source:** dev-docs/VariadicTemplates-ImplementationPlan-DRAFT.md 750-752; H6 542-544. **Rule:** H6 rule 7; P0-1 rule 1; D-6 bridge with the immediate-context seam (route runs inside a requires supports probe). **Owning phase:** 3. **Closing stage:** 3.
- **Shape:** specialize[value Items:list[Integer]] Pick[Items] requires supports(Tuple[Items[1]]); Pick[[0]] and Pick[[0, 5]]. **Expected:** Pick[[0]] selects the primary; Pick[[0, 5]] the candidate; closed literal failure stays hard. **Pending:** pending list or index keeps the probe pending.
- **Tests:** none yet.
- **State:** unverified. No test; scratch gave the primary for [0] and the candidate for [0, 5] (index_uses.rs:105-120). Pattern route blocked by the pack-element pattern failure (specializations.rs:378-390)
- **Closure:** Source test plus a closed contrast
- **History:** 2026-11-01 03:40 AEDT created as unverified (Stage 0 draft).

### P3-095: H6 pack element: pending list and index stay pending, then resolve

- **Source:** dev-docs/VariadicTemplates-ImplementationPlan-DRAFT.md 753; H6 539-541; H3 469-470. **Rule:** H6 rule 6; H3; D-6 bridge. **Owning phase:** 3. **Closing stage:** 6.
- **Shape:** module Open[value xs:list[Integer], value i:Integer] { R = Tuple[xs[i]] }. **Expected:** Open.R holds a pending element; Open[[10, 20], 1].R == Tuple[20]. **Pending:** pending element classified once both operands bind.
- **Tests:** none yet.
- **State:** unverified. No test; scratch gave a pending element, then equality with Tuple[20] (constants.rs:258-267)
- **Closure:** Source test
- **History:** 2026-11-01 03:40 AEDT created as unverified (Stage 0 draft).
- **History:** 2026-11-01, G6AU continuation approval: D-17 decided; Apply the qualified approved ruling(s) to the expectation and closure test; earlier source observations remain historical. No test result or state change is implied.


### P3-096: H6 pack element: element type checked against an expected type at consumption

- **Source:** dev-docs/VariadicTemplates-ImplementationPlan-DRAFT.md 754-755; H6 537-538. **Rule:** H6 rule 5; H1; D-6 bridge. **Owning phase:** 3. **Closing stage:** 6.
- **Shape:** module Uses[value N:Integer]; Forward[...Args] { R = Uses[Args...] }; Forward[Limits.names[0]].R. **Expected:** E_CONSTANT_OPERAND_TYPE at the consuming expansion. **Pending:** none.
- **Tests:** native/resolver/tests/template_sources.rs::captured_value_admission_matches_scalar_admission_without_reforming (literal element).
- **State:** unverified. No indexed case; scratch gave E_CONSTANT_OPERAND_TYPE 2:48 at Args...
- **Closure:** Source test
- **History:** 2026-11-01 03:40 AEDT created as unverified (Stage 0 draft).

### P3-097: H6 pack element: runtime list or catalogue receiver gives E_PACK_ELEMENT_RUNTIME; string receiver rejected

- **Source:** dev-docs/VariadicTemplates-ImplementationPlan-DRAFT.md 756-757; H6 529-530; H3 454, 464-468. **Rule:** H6 rule 1; H3; section 3. **Owning phase:** 3. **Closing stage:** 6.
- **Shape:** Tuple[rows[0]] with a runtime list; Tuple[catalogue[0]]; Tuple[Limits.values[Integer]]; Tuple[Limits.text[0]]. **Expected:** E_PACK_ELEMENT_RUNTIME at the element for runtime receivers and non-constant indices; string receiver rejected. **Pending:** a dependent receiver stays pending (H3 469-470); a closed non-constant index does not.
- **Tests:** none yet.
- **State:** unimplemented. E_PACK_ELEMENT_RUNTIME is constructed nowhere in native (grep; RustResolver-ConvergenceReview-20261101.md:167). Scratch: call step gives E_TYPE_FORM (indexing.rs:65-71); closed non-constant index left PendingIndex (constants.rs:258-260); string receiver E_CONSTANT_OPERAND_TYPE. Catalogue receivers may need Phase 5 resource services
- **Closure:** Emit E_PACK_ELEMENT_RUNTIME per H3 and test runtime list, catalogue, non-constant index and string receivers
- **History:** 2026-11-01 03:40 AEDT created as unimplemented (Stage 0 draft).
- **History:** 2026-11-01, G6AU continuation approval: D-16, D-18 decided; Apply the qualified approved ruling(s) to the expectation and closure test; earlier source observations remain historical. No test result or state change is implied.


### P3-098: F[Limits[0]] and F[10] are the same instance

- **Source:** dev-docs/VariadicTemplates-ImplementationPlan-DRAFT.md 758; H6 545-546. **Rule:** H6 rule 8; D-6 bridge. **Owning phase:** 3. **Closing stage:** 6.
- **Shape:** module F[value N:Integer]; Limits.values = [10, 20]; F[Limits.values[0]] and F[[10, 20][0]] vs F[10]. **Expected:** identical TermIds; no new identity kind. **Pending:** none.
- **Tests:** native/resolver/tests/template_sources.rs::source_constants_use_exact_arithmetic_typed_empty_lists_and_h6_indexing (indexed constant equals the literal 20, not an instance).
- **State:** unverified. No instance comparison in the suite; scratch: both comparisons true (constants.rs:289; intern_constant at 138-171)
- **Closure:** Source test comparing the instances
- **History:** 2026-11-01 03:40 AEDT created as unverified (Stage 0 draft).

### P3-099: Pending pack never treated as empty: an unknown-length pack keeps every consumer pending.

- **Source:** dev-docs/VariadicTemplates-ImplementationPlan-DRAFT.md 762; D6 275-278. **Rule:** D6. **Owning phase:** 3. **Closing stage:** 6.
- **Shape:** module Open[...Xs]{alias A=Tuple[Box[Xs]...]; alias B=Count[Xs...].R; alias C=Xs...[0]; alias D=pack_length[Xs...]} with specialize module Count[]; query Open.A-D. **Expected:** A, B, D are PendingApplication and C is PendingPackIndex; never Tuple[], the Count[] candidate, 0 or E_PACK_INDEX. **Pending:** Stays pending while Xs is unbound; after binding Open[Integer].A = Tuple[Box[Integer]] and Open[].C = E_PACK_INDEX.
- **Tests:** native/resolver/tests/template_sources.rs::pending_pack_expansion_is_retained_for_rechecking_after_binding (Open.Result stays PendingApplication [Pending]); native/resolver/tests/template_sources.rs::pack_index_errors_and_pending_lengths_are_positioned (Index.Empty PendingPackIndex vs Index[].Empty E_PACK_INDEX); native/resolver/tests/templates.rs::unknown_expansions_remain_pending_but_obvious_excess_arity_is_hard (kernel: pending segment stays Pending).
- **State:** unverified. Application and index forms asserted (template_sources.rs:705-716, 588-601); pack_length pending (indexing.rs:203) and selection against an empty candidate (pends before select_body, resolve.rs:924-938) untested
- **Closure:** Source test of A-D asserting the pending terms and the concrete rechecks, in the normal suite
- **History:** 2026-11-01 03:40 AEDT created as unverified (Stage 0 draft).

### P3-100: Unknown-length expansion arity: excess explicit fixed actuals are hard E_ARITY at declaration; otherwise pending.

- **Source:** dev-docs/VariadicTemplates-ImplementationPlan-DRAFT.md 762; D6 279-281. **Rule:** D6; P0-1 rule 1. **Owning phase:** 3. **Closing stage:** 6.
- **Shape:** module One[type T]{} module Open[...Xs]{alias Bad=One[Integer, Integer, Xs...]; alias Ok=One[Integer, Xs...]}, no create or use; then Open.Ok, Open[].Ok, Open[Text].Ok. **Expected:** Bad: hard E_ARITY at the One[...] application, reported with no use; Open.Ok pending; Open[].Ok = One[Integer]; Open[Text].Ok hard E_ARITY. **Pending:** Ok stays pending until the Xs length is known; the arity check then reruns.
- **Tests:** native/resolver/tests/templates.rs::unknown_expansions_remain_pending_but_obvious_excess_arity_is_hard (kernel Store::bind only).
- **State:** unimplemented. Use-site rule exists (binding.rs:243-256) but nothing reports it without a use: template entry points are Session::new/resolve only (resolve.rs:135, 215); declaration checks independent of use open (RustResolver-Phase3-Log.md:275, 278)
- **Closure:** Source test asserting E_ARITY code and position for Bad in a program with no create or use, the pending Ok term, and both rechecks
- **History:** 2026-11-01 03:40 AEDT created as unimplemented (Stage 0 draft).
- **History:** 2026-11-01, G6AU continuation approval: D-16 decided; Apply the qualified approved ruling(s) to the expectation and closure test; earlier source observations remain historical. No test result or state change is implied.


### P3-101: Identity: an empty pack ('pack', ()) differs from an omitted or unbound pack formal.

- **Source:** dev-docs/VariadicTemplates-ImplementationPlan-DRAFT.md 763; D6 287-289. **Rule:** D6. **Owning phase:** 3. **Closing stage:** 6.
- **Shape:** module Tuple[...Xs]{} module Hold[...Ys]{alias S=Tuple[Ys...]}; compare Tuple[] with Tuple, Hold[].S with Hold.S. **Expected:** Tuple[] binds Xs to a length-0 Pack and differs by TermId from unapplied Tuple; Hold[].S = Tuple[]; Hold.S pending; two spellings of Tuple[] share one TermId. **Pending:** none.
- **Tests:** native/resolver/tests/templates.rs::fixed_defaults_use_prior_bindings_and_the_pack_keeps_one_slot (kernel: empty pack bound as a length-0 Pack); native/resolver/tests/data/templates/expansions.expected:captured_family (Tuple[Outer] vs captured_application Tuple[Outer[]]; rendering, not an identity assertion); native/resolver/tests/template_sources.rs::pack_indexing_preserves_an_unapplied_family_and_its_explicit_empty_application (assert_ne Store vs Store[]; fixed defaulted formal, no pack).
- **State:** unverified. No direct source identity assertion for a variadic family (expansions.garns:18-19, .expected:4-5 are renderings); R2 Stage 6 keeps identities in direct tests
- **Closure:** Direct source test asserting TermId inequality of F[] and F for a variadic F, the length-0 Pack binding, and equality across spellings
- **History:** 2026-11-01 03:40 AEDT created as unverified (Stage 0 draft).

### P3-102: Identity with repeated elements: order and multiplicity are part of pack identity.

- **Source:** dev-docs/VariadicTemplates-ImplementationPlan-DRAFT.md 763; D6 287; VariadicTemplates-DRAFT.md 380-383. **Rule:** D6. **Owning phase:** 3. **Closing stage:** 6.
- **Shape:** module Tuple[...Xs]{} module Twice[...Ys]{alias R=Tuple[Ys..., Ys...]}; A=Tuple[Integer, Integer], B=Tuple[Integer], C=Twice[Integer].R. **Expected:** A has two elements and is the same TermId as C; A differs from B; repeated elements never collapse. **Pending:** none.
- **Tests:** native/resolver/tests/data/templates/expansions.expected:forward (Tuple[Text, Integer, Boolean, Integer, Integer, Boolean]; rendering, not an identity assertion); native/resolver/tests/templates.rs::fixed_defaults_use_prior_bindings_and_the_pack_keeps_one_slot (kernel: repeated input rebinds to the same environment).
- **State:** unverified. Repeats preserved in rendering (expansions.garns:5, 15; .expected:1); no source TermId equality or inequality assertion
- **Closure:** Direct source test asserting A == C and A != B by TermId, and element count 2
- **History:** 2026-11-01 03:40 AEDT created as unverified (Stage 0 draft).

### P3-103: Scalar Uses[Store] auto-applies; Store forwarded in a pack is hard E_ARGUMENT_KIND; Store[] forwards.

- **Source:** dev-docs/VariadicTemplates-ImplementationPlan-DRAFT.md 769; H1 336-344, 348-350. **Rule:** H1. **Owning phase:** 3. **Closing stage:** 6.
- **Shape:** module Store[type T = Integer]{} module Uses[module M]{} module Forward[...Xs]{alias Result=Uses[Xs...]}; Uses[Store], Forward[Store[]].Result, Forward[Store].Result. **Expected:** Uses[Store] == Forward[Store[]].Result (one TermId); Forward[Store].Result hard E_ARGUMENT_KIND. **Pending:** none.
- **Tests:** native/resolver/tests/template_sources.rs::expansion_elements_do_not_receive_scalar_auto_application (asserts both outcomes); native/resolver/tests/templates.rs::captured_families_are_never_reformed_or_auto_applied (kernel counterpart).
- **State:** passed. template_sources.rs:20-33 in the normal suite; scalar auto-apply source_binding.rs:687-701; captured elements never re-formed binding.rs:230-231
- **Closure:** Met; recheck in the Stage 6 audit
- **History:** 2026-11-01 03:40 AEDT created as passed (Stage 0 draft).

### P3-104: Hard H1 mismatch message names the family, suggests Store[], and notes the element's capture site.

- **Source:** dev-docs/VariadicTemplates-ImplementationPlan-DRAFT.md 769; H1 345-346. **Rule:** H1. **Owning phase:** 3. **Closing stage:** 6.
- **Shape:** Forward[Store].Result from the H1 shape. **Expected:** E_ARGUMENT_KIND at Uses[Xs...]; message names Store and suggests Store[]; related note at the Store element of Forward[Store]. **Pending:** none.
- **Tests:** native/resolver/tests/template_sources.rs::expansion_elements_do_not_receive_scalar_auto_application (asserts only the literal substring F[]).
- **State:** unimplemented. Fixed text 'use an explicit empty application F[]' without the family name (binding.rs:148-155); template diagnostics carry no related notes (resolve.rs:176-186); open per RustResolver-Phase3-Log.md:275
- **Closure:** Direct test asserting the family name and 'Store[]' in the message and a related note positioned at the capture site
- **History:** 2026-11-01 03:40 AEDT created as unimplemented (Stage 0 draft).
- **History:** 2026-11-01, G6AU continuation approval: D-23 decided; Apply the qualified approved ruling(s) to the expectation and closure test; earlier source observations remain historical. No test result or state change is implied.


### P3-105: Deduction: module M candidate nonviable for captured Store; family-formal candidate selected.

- **Source:** dev-docs/VariadicTemplates-ImplementationPlan-DRAFT.md 769; H1 336-337, 351-352. **Rule:** H1. **Owning phase:** 3. **Closing stage:** 3.
- **Shape:** module Kind[...Args]; specialize[module M] module Kind[M]{Result=Integer}; specialize[module F[type T]] module Kind[F]{Result=Text}; Kind[Store].Result, Kind[Store[]].Result. **Expected:** Kind[Store].Result = Text (module M candidate rejected softly); Kind[Store[]].Result = Integer. **Pending:** none.
- **Tests:** native/resolver/tests/data/templates/family_patterns.expected:captured_family (Text); native/resolver/tests/data/templates/family_patterns.expected:captured_application (Integer).
- **State:** passed. family_patterns.garns:10-12, 22-23; .expected:4-5; run by template_goldens.rs::reviewed_template_examples_match_their_expected_results
- **Closure:** Met; re-verify after Stage 3 slice 1 records the module M rejection
- **History:** 2026-11-01 03:40 AEDT created as passed (Stage 0 draft).

### P3-106: H2 worked row: module M[type T] with Box satisfies.

- **Source:** dev-docs/VariadicTemplates-ImplementationPlan-DRAFT.md 770; H2 431. **Rule:** H2 rules 1-2; 'both routes' = the Rust resolver (Rust plan 38). **Owning phase:** 3. **Closing stage:** 6.
- **Shape:** module Box[type T]{} module Takes[module M[type T]]{alias R=M[Integer]}; Takes[Box].R. **Expected:** binds; Takes[Box].R == Box[Integer]. **Pending:** none.
- **Tests:** native/resolver/tests/template_sources.rs::family_constraint_proof_uses_exact_tokens_instead_of_resolved_alias_identity (equivalent: Takes[Exact].Result == Exact[1]); native/resolver/tests/template_sources.rs::module_surface_admission_checks_public_members_and_family_signatures (Carrier[Box] binds public module Factory[type X]); native/resolver/tests/data/templates/family_patterns.expected:reapplied_family (F[type T] matches Box, F[Text] = Box[Text]).
- **State:** passed. template_sources.rs:367-372, 103-105; family_patterns.garns:14, 26 / .expected:8; relation binding.rs:270-352
- **Closure:** Met; recheck in the Stage 6 audit
- **History:** 2026-11-01 03:40 AEDT created as passed (Stage 0 draft).

### P3-107: H2 worked row: module M[type T] with Tuple satisfies; M[X] gives Tuple[X].

- **Source:** dev-docs/VariadicTemplates-ImplementationPlan-DRAFT.md 770; H2 432. **Rule:** H2 rules 1-2. **Owning phase:** 3. **Closing stage:** 6.
- **Shape:** module Tuple[...Items]{}; Takes[Tuple].R with Takes from row 431. **Expected:** binds; Takes[Tuple].R == Tuple[Integer]. **Pending:** none.
- **Tests:** native/resolver/tests/templates.rs::family_matching_handles_pack_positions_defaults_and_reversed_nested_signatures (kernel analog: [...Xs] satisfies [T, U]).
- **State:** unverified. Pack slot accepts each fixed position (binding.rs:303-312); no source test; family_patterns.expected:variadic does not show N[type T] matching Tuple
- **Closure:** Source test asserting Takes[Tuple].R == Tuple[Integer]
- **History:** 2026-11-01 03:40 AEDT created as unverified (Stage 0 draft).

### P3-108: H2 worked row: module M[type T] with Opt[type T, type U=Text] satisfies.

- **Source:** dev-docs/VariadicTemplates-ImplementationPlan-DRAFT.md 770; H2 433. **Rule:** H2 rule 1. **Owning phase:** 3. **Closing stage:** 6.
- **Shape:** module Opt[type T, type U = Text]{}; Takes[Opt].R. **Expected:** binds; Takes[Opt].R == Opt[Integer, Text]. **Pending:** none.
- **Tests:** native/resolver/tests/templates.rs::family_matching_handles_pack_positions_defaults_and_reversed_nested_signatures (kernel exact shape: [T, U=Integer] satisfies [T]).
- **State:** unverified. Kernel only (templates.rs:225); defaulted extra accepted at binding.rs:298-302
- **Closure:** Source test asserting Takes[Opt].R == Opt[Integer, Text]
- **History:** 2026-11-01 03:40 AEDT created as unverified (Stage 0 draft).

### P3-109: H2 worked row: module M[type T] with Pair is E_FAMILY_SIGNATURE (extra parameter has no default).

- **Source:** dev-docs/VariadicTemplates-ImplementationPlan-DRAFT.md 770; H2 434. **Rule:** H2 rule 1. **Owning phase:** 3. **Closing stage:** 6.
- **Shape:** module Pair[type T, type U]{}; Takes[Pair]. **Expected:** hard E_FAMILY_SIGNATURE naming the length (missing extra default) rule at position 2. **Pending:** none.
- **Tests:** native/resolver/tests/templates.rs::family_matching_handles_pack_positions_defaults_and_reversed_nested_signatures (kernel exact: code E_FAMILY_SIGNATURE); native/resolver/tests/template_sources.rs::module_surface_admission_checks_public_members_and_family_signatures (Need[Other[Wrong]] E_FAMILY_SIGNATURE via a structural surface, same shapes); native/resolver/tests/data/templates/family_patterns.expected:incompatible (Pick[Pair] nonviable).
- **State:** unverified. Rule at binding.rs:298-302; no explicit family-formal binding test; rule text and position unasserted
- **Closure:** Source test of Takes[Pair] asserting code, rule text and position
- **History:** 2026-11-01 03:40 AEDT created as unverified (Stage 0 draft).
- **History:** 2026-11-01, G6AU continuation approval: D-14 decided; Apply the qualified approved ruling(s) to the expectation and closure test; earlier source observations remain historical. No test result or state change is implied.


### P3-110: H2 worked row: module M[type T, type U=Text] with Tuple satisfies; M[X] gives Tuple[X, Text].

- **Source:** dev-docs/VariadicTemplates-ImplementationPlan-DRAFT.md 770; H2 435. **Rule:** H2 rule 1; completion 393-398. **Owning phase:** 3. **Closing stage:** 6.
- **Shape:** module Takes2[module M[type T, type U = Text]]{alias R=M[Integer]}; Takes2[Tuple].R. **Expected:** binds; Takes2[Tuple].R == Tuple[Integer, Text]. **Pending:** none.
- **Tests:** native/resolver/tests/templates.rs::family_matching_handles_pack_positions_defaults_and_reversed_nested_signatures (kernel analog: [...Xs] satisfies [T, U] without default).
- **State:** unverified. Formal-first completion resolve.rs:834-859, flattened for the supplied family 1005-1030; no source test; same scenario as the 5.6 Tuple completion row
- **Closure:** Source test of Takes2[Tuple].R; one test may close this row and the Tuple completion row
- **History:** 2026-11-01 03:40 AEDT created as unverified (Stage 0 draft).

### P3-111: H2 worked row: module M[...Xs] with Tuple satisfies.

- **Source:** dev-docs/VariadicTemplates-ImplementationPlan-DRAFT.md 770; H2 436. **Rule:** H2 rule 1. **Owning phase:** 3. **Closing stage:** 6.
- **Shape:** module TakesAll[module M[...Xs]]{alias R=M[Integer, Text]}; TakesAll[Tuple].R. **Expected:** binds; TakesAll[Tuple].R == Tuple[Integer, Text]. **Pending:** none.
- **Tests:** native/resolver/tests/template_sources.rs::family_result_surfaces_bind_the_formals_completed_arguments_including_packs (equivalent: Takes[Good] for module M[...Zs] gives Good[Integer, Text]); native/resolver/tests/data/templates/family_patterns.expected:variadic (Tuple matches N[...Xs], Text); native/resolver/tests/data/templates/family_probes.expected:pack (Packed[Tuple] binds module F[...Xs]).
- **State:** passed. template_sources.rs:138-146; family_patterns.garns:8, 20 / .expected:2; normal suite
- **Closure:** Met; recheck in the Stage 6 audit
- **History:** 2026-11-01 03:40 AEDT created as passed (Stage 0 draft).

### P3-112: H2 worked row: module M[...Xs] with Head is E_FAMILY_SIGNATURE (Head rejects M[]).

- **Source:** dev-docs/VariadicTemplates-ImplementationPlan-DRAFT.md 770; H2 437. **Rule:** H2 rule 1. **Owning phase:** 3. **Closing stage:** 6.
- **Shape:** module Head[type T, ...Rest]{}; TakesAll[Head]. **Expected:** hard E_FAMILY_SIGNATURE naming the length rule at position 1. **Pending:** none.
- **Tests:** native/resolver/tests/templates.rs::family_matching_handles_pack_positions_defaults_and_reversed_nested_signatures (kernel exact shape, asserts is_err only).
- **State:** unverified. binding.rs:295-297; kernel assertion templates.rs:232 checks no code; no source test
- **Closure:** Source test of TakesAll[Head] asserting code, rule and position
- **History:** 2026-11-01 03:40 AEDT created as unverified (Stage 0 draft).
- **History:** 2026-11-01, G6AU continuation approval: D-14 decided; Apply the qualified approved ruling(s) to the expectation and closure test; earlier source observations remain historical. No test result or state change is implied.


### P3-113: H2 worked row: module M[type T, ...Xs] with Head satisfies.

- **Source:** dev-docs/VariadicTemplates-ImplementationPlan-DRAFT.md 770; H2 438. **Rule:** H2 rules 1-2. **Owning phase:** 3. **Closing stage:** 6.
- **Shape:** module TakesHead[module M[type T, ...Xs]]{alias R=M[Integer, Text]}; TakesHead[Head].R. **Expected:** binds; TakesHead[Head].R == Head[Integer, Text]. **Pending:** none.
- **Tests:** none yet.
- **State:** unverified. No test; accepted by binding.rs:295 (both packs, m <= n) and 303-312
- **Closure:** Source test asserting TakesHead[Head].R
- **History:** 2026-11-01 03:40 AEDT created as unverified (Stage 0 draft).

### P3-114: H2 worked row: module M[...Xs] with Box is E_FAMILY_SIGNATURE (no pack).

- **Source:** dev-docs/VariadicTemplates-ImplementationPlan-DRAFT.md 770; H2 439. **Rule:** H2 rule 1. **Owning phase:** 3. **Closing stage:** 6.
- **Shape:** TakesAll[Box]. **Expected:** hard E_FAMILY_SIGNATURE naming the length rule at position 1. **Pending:** none.
- **Tests:** native/resolver/tests/templates.rs::family_matching_handles_pack_positions_defaults_and_reversed_nested_signatures (kernel analog [T] vs [T, ...Rest], is_err only); native/resolver/tests/data/templates/family_patterns.expected:fixed (Box not matched by N[...Xs]).
- **State:** unverified. binding.rs:295-296; no explicit binding test
- **Closure:** Source test of TakesAll[Box] asserting code, rule and position
- **History:** 2026-11-01 03:40 AEDT created as unverified (Stage 0 draft).
- **History:** 2026-11-01, G6AU continuation approval: D-14 decided; Apply the qualified approved ruling(s) to the expectation and closure test; earlier source observations remain historical. No test result or state change is implied.


### P3-115: H2 worked row: module M[target T] with Box is E_FAMILY_SIGNATURE (kind).

- **Source:** dev-docs/VariadicTemplates-ImplementationPlan-DRAFT.md 770; H2 440. **Rule:** H2 rule 2. **Owning phase:** 3. **Closing stage:** 6.
- **Shape:** module TakesTarget[module M[target T]]{}; TakesTarget[Box]. **Expected:** hard E_FAMILY_SIGNATURE naming the kind rule at position 1. **Pending:** none.
- **Tests:** none yet.
- **State:** unverified. Kind rule binding.rs:327-328; no test
- **Closure:** Source test asserting code, rule and position
- **History:** 2026-11-01 03:40 AEDT created as unverified (Stage 0 draft).
- **History:** 2026-11-01, G6AU continuation approval: D-14 decided; Apply the qualified approved ruling(s) to the expectation and closure test; earlier source observations remain historical. No test result or state change is implied.


### P3-116: H2 worked row: M[module G[type T]] with W[module G[type T, type U]] is E_FAMILY_SIGNATURE (nested, reversed).

- **Source:** dev-docs/VariadicTemplates-ImplementationPlan-DRAFT.md 770; H2 441. **Rule:** H2 rule 4. **Owning phase:** 3. **Closing stage:** 6.
- **Shape:** module W[module G[type T, type U]]{} module TakesW[module M[module G[type T]]]{}; TakesW[W]. **Expected:** hard E_FAMILY_SIGNATURE from the reversed nested check (G[type T] does not satisfy G[type T, type U]). **Pending:** none.
- **Tests:** native/resolver/tests/templates.rs::family_matching_handles_pack_positions_defaults_and_reversed_nested_signatures (kernel nested reversal, other shapes).
- **State:** unverified. Contravariant recursion binding.rs:339-341; no exact test
- **Closure:** Source test of TakesW[W] asserting code and the nested rule
- **History:** 2026-11-01 03:40 AEDT created as unverified (Stage 0 draft).
- **History:** 2026-11-01, G6AU continuation approval: D-14, D-15 decided; Apply the qualified approved ruling(s) to the expectation and closure test; earlier source observations remain historical. No test result or state change is implied.


### P3-117: H2 worked row: M[module G[type T, type U]] with W[module G[type T]] is E_FAMILY_SIGNATURE (nested, reversed).

- **Source:** dev-docs/VariadicTemplates-ImplementationPlan-DRAFT.md 770; H2 442. **Rule:** H2 rule 4. **Owning phase:** 3. **Closing stage:** 6.
- **Shape:** module W1[module G[type T]]{} module TakesW2[module M[module G[type T, type U]]]{}; TakesW2[W1]. **Expected:** hard E_FAMILY_SIGNATURE from the reversed nested check (G[type T, type U] does not satisfy G[type T]). **Pending:** none.
- **Tests:** native/resolver/tests/templates.rs::family_matching_handles_pack_positions_defaults_and_reversed_nested_signatures (kernel nested reversal, other shapes).
- **State:** unverified. binding.rs:339-341; no exact test
- **Closure:** Source test of TakesW2[W1] asserting code and the nested rule
- **History:** 2026-11-01 03:40 AEDT created as unverified (Stage 0 draft).
- **History:** 2026-11-01, G6AU continuation approval: D-14, D-15 decided; Apply the qualified approved ruling(s) to the expectation and closure test; earlier source observations remain historical. No test result or state change is implied.


### P3-118: H2 worked row: M[module G[...Xs]] with W[module G[type T]] satisfies.

- **Source:** dev-docs/VariadicTemplates-ImplementationPlan-DRAFT.md 770; H2 443. **Rule:** H2 rule 4. **Owning phase:** 3. **Closing stage:** 6.
- **Shape:** module TakesW3[module M[module G[...Xs]]]{alias R=M[Tuple]}; TakesW3[W1].R. **Expected:** binds; TakesW3[W1].R == W1[Tuple]. **Pending:** none.
- **Tests:** native/resolver/tests/templates.rs::family_matching_handles_pack_positions_defaults_and_reversed_nested_signatures (kernel exact: W[G[type T]] satisfies M[G[...Xs]]).
- **State:** unverified. Kernel only (templates.rs:244-247)
- **Closure:** Source test asserting the binding and TakesW3[W1].R
- **History:** 2026-11-01 03:40 AEDT created as unverified (Stage 0 draft).

### P3-119: Completion: M[Boolean] via module M[type T, type U=Text] gives Pair[Boolean, Text] for Pair[type T, type U=Integer].

- **Source:** dev-docs/VariadicTemplates-ImplementationPlan-DRAFT.md 771-772; H2 393-404. **Rule:** H2 completion. **Owning phase:** 3. **Closing stage:** 6.
- **Shape:** module Pair[type T, type U = Integer]{} module C[module M[type T, type U = Text]]{alias R=M[Boolean]}; C[Pair].R. **Expected:** C[Pair].R == Pair[Boolean, Text] (the formal's default wins). **Pending:** none.
- **Tests:** native/resolver/tests/data/templates/defaults.expected:formal_default (equivalent: formal default Integer beats supplied Text, Pair[Boolean, Integer]); native/resolver/tests/data/templates/defaults.expected:forwarded_contract (same through a forwarding family formal).
- **State:** passed. defaults.garns:8-14, 22-23; .expected:2-3; equivalent worked example mapped as R2 Stage 6 requires
- **Closure:** Met by the equivalent golden; recheck in the Stage 6 audit
- **History:** 2026-11-01 03:40 AEDT created as passed (Stage 0 draft).

### P3-120: Completion with variadic Tuple: M[Boolean] gives Tuple[Boolean, Text].

- **Source:** dev-docs/VariadicTemplates-ImplementationPlan-DRAFT.md 772-773; H2 393-398. **Rule:** H2 completion. **Owning phase:** 3. **Closing stage:** 6.
- **Shape:** C[Tuple].R with module Tuple[...Items]{} and C from the Pair completion row. **Expected:** C[Tuple].R == Tuple[Boolean, Text]. **Pending:** none.
- **Tests:** native/resolver/tests/template_sources.rs::family_result_surfaces_bind_the_formals_completed_arguments_including_packs (formal-default completion M[] = Good[Integer], fixed family only).
- **State:** unverified. Completion flattens into the supplied family (resolve.rs:1005-1030); no variadic supplied-family completion test
- **Closure:** Source test asserting C[Tuple].R == Tuple[Boolean, Text]
- **History:** 2026-11-01 03:40 AEDT created as unverified (Stage 0 draft).

### P3-121: Completion with pending M[Xs...] waits for the length, then completes and checks arity.

- **Source:** dev-docs/VariadicTemplates-ImplementationPlan-DRAFT.md 773-774; H2 396-398. **Rule:** H2 completion; D3. **Owning phase:** 3. **Closing stage:** 6.
- **Shape:** module C[module M[type T, type U = Text]]{public module In[...Xs]{alias R=M[Xs...]}}; C[Pair].In.R, C[Pair].In[Boolean].R, C[Pair].In[Boolean, Integer, Text].R. **Expected:** In.R pending; In[Boolean].R == Pair[Boolean, Text]; three actuals hard E_ARITY against the formal's signature. **Pending:** Pending until the Xs length is concrete; completion and E_ARITY then run against the formal's signature.
- **Tests:** none yet.
- **State:** unverified. Plain route pends (resolve.rs:997-1003; the pending term keeps the supplied family, not the formal view); causal route fails closed (family_uses.rs:73-87, E_CONSTANT_UNSUPPORTED); no test
- **Closure:** Source test of the three queries in the normal suite
- **History:** 2026-11-01 03:40 AEDT created as unverified (Stage 0 draft).

### P3-122: Body M[Text, Text] against module M[type T] is E_ARITY even when the supplied family accepts it.

- **Source:** dev-docs/VariadicTemplates-ImplementationPlan-DRAFT.md 775-776; H2 393-395. **Rule:** H2 completion. **Owning phase:** 3. **Closing stage:** 6.
- **Shape:** module TakesOne[module M[type T]]{alias R=M[Text, Text]}; TakesOne[Tuple].R, TakesOne[Opt].R. **Expected:** hard E_ARITY at the M[Text, Text] application in both. **Pending:** none.
- **Tests:** native/resolver/tests/probe_sources.rs::declared_kind_and_arity_errors_in_application_probes_stay_hard (F[Integer, Text] E_ARITY, but supplied Good[type X] also rejects it, inside a supports probe).
- **State:** unverified. Completion binds against the formal signature (resolve.rs:841-849; binder.rs:35-36); no body test with an accepting supplied family
- **Closure:** Source test asserting E_ARITY code and position for both queries
- **History:** 2026-11-01 03:40 AEDT created as unverified (Stage 0 draft).

### P3-123: H2 ordering: Box selects specialize[module N[type T]]; Tuple selects the more specific N[...Xs] candidate.

- **Source:** dev-docs/VariadicTemplates-ImplementationPlan-DRAFT.md 777-778; H2 412-415. **Rule:** H2 ordering. **Owning phase:** 3. **Closing stage:** 6.
- **Shape:** module Pick[...Args]; specialize[module N[type T]] module Pick[N]{Result=Integer}; specialize[module N[...Xs]] module Pick[N]{Result=Text}; Pick[Box], Pick[Tuple]. **Expected:** Pick[Box].Result = Integer; Pick[Tuple].Result = Text. **Pending:** none.
- **Tests:** native/resolver/tests/data/templates/family_patterns.expected:fixed (Integer); native/resolver/tests/data/templates/family_patterns.expected:variadic (Text).
- **State:** passed. family_patterns.garns:6-8, 19-20; .expected:1-2; ordering via satisfies in matching.rs:191-205
- **Closure:** Met; recheck in the Stage 6 audit
- **History:** 2026-11-01 03:40 AEDT created as passed (Stage 0 draft).

### P3-124: H2 ordering: two equivalent family-pattern signatures tie with E_SPECIALIZATION_AMBIGUOUS.

- **Source:** dev-docs/VariadicTemplates-ImplementationPlan-DRAFT.md 778-779; H2 416. **Rule:** H2 ordering. **Owning phase:** 3. **Closing stage:** 6.
- **Shape:** module X[...Args]; specialize[module N[type T]] module X[N]{} specialize[module N[type T = Integer]] module X[N]{}; X[Box]. **Expected:** hard E_SPECIALIZATION_AMBIGUOUS in both declaration orders (alpha-identical signatures are instead E_DUPLICATE_SPECIALIZATION, D4 228-229). **Pending:** none.
- **Tests:** native/resolver/tests/template_sources.rs::source_specialization_ordering_and_ambiguity_follow_sequence_subsumption (ambiguity for sequence patterns, not family signatures).
- **State:** unverified. Mutual satisfies ties in matching.rs:191-205; keys differ by the defaulted flag (model.rs:563-572) so both register; no test
- **Closure:** Source test asserting the ambiguity in both declaration orders
- **History:** 2026-11-01 03:40 AEDT created as unverified (Stage 0 draft).
- **History:** 2026-11-01, G6AU continuation approval: D-15 decided; Apply the qualified approved ruling(s) to the expectation and closure test; earlier source observations remain historical. No test result or state change is implied.


### P3-125: Family pattern variable whose signature the family does not satisfy is nonviable, with retained rejection evidence.

- **Source:** dev-docs/VariadicTemplates-ImplementationPlan-DRAFT.md 780-781; H2 410-411. **Rule:** H2; section 8 (847-849). **Owning phase:** 3. **Closing stage:** 3.
- **Shape:** Pick from the ordering row with Pick[Pair]; module P2[...Args]{Result=Boolean} specialize[module N[type T]] module P2[N]{Result=Text}; P2[Pair].Result. **Expected:** Pick[Pair].Result E_NO_SPECIALIZATION; P2[Pair].Result = Boolean; each rejection recorded with candidate, pattern stage, E_FAMILY_SIGNATURE reason, position and the Pair input. **Pending:** none.
- **Tests:** native/resolver/tests/data/templates/family_patterns.expected:incompatible (Pick[Pair] E_NO_SPECIALIZATION); native/resolver/tests/data/templates/family_patterns.expected:incompatible_application (Applied[Pair[Integer, Text]] E_NO_SPECIALIZATION).
- **State:** unimplemented. Nonviability holds but the reason is discarded: matching.rs:203 maps E_FAMILY_SIGNATURE to Ok(false); specializations.rs:628-635 skips without a record; message 735-743 lists no reasons; the evidence facet is P3-003's scope
- **Closure:** Stage 3 decision-record test asserting the rejection entry and the unchanged outcomes
- **History:** 2026-11-01 03:40 AEDT created as unimplemented (Stage 0 draft).
- **History:** 2026-11-01, G6AU continuation approval: D-15 decided; Apply the qualified approved ruling(s) to the expectation and closure test; earlier source observations remain historical. No test result or state change is implied.


### P3-126: Seam: binding a family to a family formal checks satisfies only, never the supplied family's requires.

- **Source:** dev-docs/VariadicTemplates-ImplementationPlan-DRAFT.md 782; H2 422-424; section 8 853-854. **Rule:** H2 422-424; section 8. **Owning phase:** 3. **Closing stage:** 6.
- **Shape:** module Guarded[type T] requires evaluate(false){} module Takes[module M[type T]]{alias R=M[Integer]}; Takes[Guarded] without .R. **Expected:** Takes[Guarded] binds with no diagnostic; the requirement is checked only when M[Integer] is selected (Phase 4 row). **Pending:** none.
- **Tests:** none yet.
- **State:** unverified. Family admission is satisfies only (binding.rs:177-183; source_binding.rs:602-621); no test
- **Closure:** Source test asserting Takes[Guarded] resolves without diagnostics
- **History:** 2026-11-01 03:40 AEDT created as unverified (Stage 0 draft).

### P3-127: structural surface checks with family-kinded requirements use the satisfies relation.

- **Source:** dev-docs/VariadicTemplates-ImplementationPlan-DRAFT.md 783; H2 409. **Rule:** H2. **Owning phase:** 3. **Closing stage:** 6.
- **Shape:** module Interface[public module Factory[type T]]{} module Relaxed[public module Factory[type X, type Y = Text]]{} module Need[module D:Interface.Surface]{}; Need[Relaxed[Opt]], Need[Other[Wrong]]. **Expected:** Need[Relaxed[Opt]] binds (relaxed, non-identical signature); Need[Other[Wrong]] hard E_FAMILY_SIGNATURE. **Pending:** none.
- **Tests:** native/resolver/tests/template_sources.rs::module_surface_admission_checks_public_members_and_family_signatures (identical-signature success; [X, Y] vs [T] E_FAMILY_SIGNATURE).
- **State:** unverified. Formal requirements go through admit_source to satisfies (admission.rs:188-198; binding.rs:177-183); the success case uses identical signatures, so exact matching would also pass
- **Closure:** Add a relaxed non-identical success (defaulted extra or pack) and a nested reversal case
- **History:** 2026-11-01 03:40 AEDT created as unverified (Stage 0 draft).
- **History:** 2026-11-01, G6AU continuation approval: D-21 decided; Apply the qualified approved ruling(s) to the expectation and closure test; earlier source observations remain historical. No test result or state change is implied.


### P3-128: D8 intent consumption success: a pack element passes the scalar constraint checks and binds like the scalar.

- **Source:** dev-docs/VariadicTemplates-ImplementationPlan-DRAFT.md 784; D8 316-320. **Rule:** D8. **Owning phase:** 3. **Closing stage:** 6.
- **Shape:** intent Bounded[value N:Integer]:Integer requires $ >= N; module Uses[type T:Bounded[0]]{} module Fwd[...Xs]{alias R=Uses[Xs...]}; Uses[Bounded[0]], Fwd[Bounded[0]].R. **Expected:** both bind to the same Uses[Bounded[0]] instance. **Pending:** none.
- **Tests:** native/resolver/tests/template_sources.rs::module_surface_admission_checks_public_members_and_family_signatures (forwarded surface-constraint success, not an intent); native/resolver/tests/templates.rs::consumption_uses_one_admission_service_for_defaults_and_elements (kernel: one admission service).
- **State:** unverified. Shared admission source_binding.rs:241-260 and 595-631; no intent-constrained formal in any test
- **Closure:** Source test asserting scalar and forwarded success with equal TermIds
- **History:** 2026-11-01 03:40 AEDT created as unverified (Stage 0 draft).

### P3-129: D8 intent consumption: a non-satisfying pack element gives E_CONSTRAINT exactly as the scalar.

- **Source:** dev-docs/VariadicTemplates-ImplementationPlan-DRAFT.md 784; D8 318-320. **Rule:** D8. **Owning phase:** 3. **Closing stage:** 6.
- **Shape:** Bounded, Uses and Fwd from the success row; Uses[Integer], Fwd[Integer].R. **Expected:** both hard E_CONSTRAINT with the same message (nominal intent rule: the base type is not the intent). **Pending:** none.
- **Tests:** native/resolver/tests/template_sources.rs::module_surface_admission_checks_public_members_and_family_signatures (forwarded E_CONSTRAINT for module surfaces); native/resolver/tests/template_sources.rs::captured_value_admission_matches_scalar_admission_without_reforming (scalar/pack code and message parity for value types).
- **State:** unverified. Intent expectation yields Ok(false) then E_CONSTRAINT (admission.rs:134-139; source_binding.rs:622-630); no intent test
- **Closure:** Source test asserting equal code and message for scalar and forwarded consumption
- **History:** 2026-11-01 03:40 AEDT created as unverified (Stage 0 draft).

### P3-130: D8 fail-closed: unsupported constraint on a consumed element is hard E_CONSTANT_UNSUPPORTED, never the base scalar type.

- **Source:** dev-docs/VariadicTemplates-ImplementationPlan-DRAFT.md 784-785; D8 320-326. **Rule:** D8. **Owning phase:** 3. **Closing stage:** 6.
- **Shape:** module Val[value N:Bounded[0]]{} module FwdV[...Xs]{alias R=Val[Xs...]}; FwdV[5].R and scalar Val[5]. **Expected:** hard E_CONSTANT_UNSUPPORTED positioned at the consuming application; never accepted as Integer. **Pending:** none.
- **Tests:** none yet.
- **State:** unverified. Store::admit fails closed for a non-equivalent constraint (binding.rs:197-218, via source_binding.rs:649-651); no test; reference scalar parity unverified (draft 361-365 suggests E_CONSTRAINT), decision request if they differ
- **Closure:** Source test asserting code and position for FwdV[5].R and Val[5]
- **History:** 2026-11-01 03:40 AEDT created as unverified (Stage 0 draft).
- **History:** 2026-11-01, G6AU continuation approval: D-22 decided; Nominal intent incompatibility gives E_CONSTRAINT; only an actually unsupported check gives hard E_CONSTANT_UNSUPPORTED. Scalar and captured cases agree.


### P3-131: Untyped empty list as a pack element is E_PACK_ELEMENT_UNTYPED.

- **Source:** dev-docs/VariadicTemplates-ImplementationPlan-DRAFT.md 786; D7 306-309. **Rule:** D7. **Owning phase:** 3. **Closing stage:** 6.
- **Shape:** module Pack[...Args]{}; Pack[[]]. **Expected:** hard E_PACK_ELEMENT_UNTYPED. **Pending:** none.
- **Tests:** native/resolver/tests/template_sources.rs::a_pack_capture_cannot_infer_an_empty_list_type_from_a_later_consumer (asserts the code).
- **State:** passed. template_sources.rs:441-451 in the normal suite; mapping at source_binding.rs:232-235, 277-284
- **Closure:** Met; recheck in the Stage 6 audit
- **History:** 2026-11-01 03:40 AEDT created as passed (Stage 0 draft).

### P3-132: Supported spelling Typed[[]].V passes a typed empty list into a pack.

- **Source:** dev-docs/VariadicTemplates-ImplementationPlan-DRAFT.md 786; D7 308-312. **Rule:** D7. **Owning phase:** 3. **Closing stage:** 6.
- **Shape:** module Typed[public value V:list[Integer]]{} module Pack[...Args]{alias First=Args...[0]}; Pack[Typed[[]].V].First. **Expected:** binds; First is the empty list constant of type list[Integer]. **Pending:** none.
- **Tests:** native/resolver/tests/template_sources.rs::source_constants_use_exact_arithmetic_typed_empty_lists_and_h6_indexing (typed public value formal yields a typed empty list, not through a pack).
- **State:** unverified. template_sources.rs:383, 393-397 cover the typed formal only; no pack element case
- **Closure:** Source test asserting success and type_identity list[Integer], next to Pack[[]]
- **History:** 2026-11-01 03:40 AEDT created as unverified (Stage 0 draft).

### P3-133: Pack-peeling recursion (Pairs, FieldsFrom) at 2, 40, 1,000 and 65,536 levels meets the R2 linearity check

- **Source:** dev-docs/VariadicTemplates-ImplementationPlan-DRAFT.md 791-793. **Rule:** H4; R4; R2. **Owning phase:** 3. **Closing stage:** 6.
- **Shape:** specialize[type H, ...T] module P[H, T...] {public alias R = P[T...].R} with a P[] base; Pairs and FieldsFrom variants; n = 2, 40, 1000, 65536. **Expected:** Correct result at every n; work counters grow at most 4.5x and wall clock at most 6x per 4x size; no stack overflow. **Pending:** none.
- **Tests:** native/resolver/tests/template_sources.rs::recursive_peeling_with_pack_element_does_not_copy_the_remaining_sequence (peeling 64->256, counter bound); native/resolver/tests/probe_sources.rs::causal_selected_peeling_shares_capture_tails_and_keeps_linear_work (peeling 256->1,024, inside a supports probe); native/resolver/tests/prototype.rs::pack_peeling_resolves_to_the_empty_specialization (Gate 0 prototype only, lengths 0-1,000); native/resolver/tests/data/templates/peeling.garns:many (3-element result).
- **State:** unverified. Production peeling runs only at 3, 64-256 and 256-1,024 (native/resolver/tests/template_sources.rs:664-685; native/resolver/tests/probe_sources.rs:51-86); no 2/40/1,000/65,536 run and no Pairs or FieldsFrom shape; test helper caps depth at 4,096 (native/resolver/tests/support/mod.rs:8); 65,536 only via the prototype (native/resolver/examples/gate0.rs:36-46)
- **Closure:** Session tests for Pairs and FieldsFrom at 2, 40, 1,000 and 65,536 levels with correct results and counters within 4.5x per 4x; Stage 7 depth protocol measures the same path in release
- **History:** 2026-11-01 03:40 AEDT created as unverified (Stage 0 draft).

### P3-134: 65,537 peeling levels give the positioned budget diagnostic

- **Source:** dev-docs/VariadicTemplates-ImplementationPlan-DRAFT.md 792-793. **Rule:** H4; R4. **Owning phase:** 3. **Closing stage:** 6.
- **Shape:** Same peeling family with 65,537 elements at the default limit 65,536. **Expected:** E_ALIAS_LIMIT naming the limit and --max-template-depth, positioned at the recursion site; no stack overflow or abort. **Pending:** none.
- **Tests:** native/resolver/tests/template_sources.rs::resource_and_cycle_failures_do_not_leave_active_frames_or_poison_other_queries (E_ALIAS_LIMIT at limit 16, code only); native/resolver/tests/prototype.rs::depth_limit_reports_the_budget_diagnostic_instead_of_overflowing (prototype, limit 100, message text).
- **State:** unverified. Store::frame raises E_ALIAS_LIMIT at depth >= limit (native/resolver/src/templates/model.rs:619-631); production test asserts the code only, at limit 16 (native/resolver/tests/template_sources.rs:906-912); no 65,537 peeling run; position unasserted
- **Closure:** Session test: 65,537-element peeling at the default limit gives E_ALIAS_LIMIT with asserted file, line, column and option text, run in an isolated child process
- **History:** 2026-11-01 03:40 AEDT created as unverified (Stage 0 draft).

### P3-135: One depth budget shared across capture, alias expansion and nested applications, never reset per element

- **Source:** dev-docs/VariadicTemplates-ImplementationPlan-DRAFT.md 794-795. **Rule:** H4; R4. **Owning phase:** 3. **Closing stage:** 6.
- **Shape:** Limit N; pack elements formed through alias chains inside nested applications so their combined levels cross N. **Expected:** Element formation uses the caller's remaining budget; crossing N anywhere gives the positioned budget diagnostic; exactly N succeeds. **Pending:** none.
- **Tests:** native/resolver/tests/template_sources.rs::resource_and_cycle_failures_do_not_leave_active_frames_or_poison_other_queries (single alias path only); native/resolver/tests/templates.rs::resource_failure_is_an_error_rather_than_candidate_rejection (kernel matching budget).
- **State:** unverified. Elements resolve at depth + 1 (native/resolver/src/templates/resolve.rs:1160-1164) and selections count active_frames (resolve.rs:205-213), but non-deduced replay restarts local depth at 0 (native/resolver/src/templates/specializations.rs:662, 664); no test combines the three paths
- **Closure:** Session tests at a small limit where capture, alias expansion and nested applications together exceed it by one level (diagnostic) and fit exactly (success)
- **History:** 2026-11-01 03:40 AEDT created as unverified (Stage 0 draft).

### P3-136: A 65,536-element flat pack is captured and forwarded without per-element recursion

- **Source:** dev-docs/VariadicTemplates-ImplementationPlan-DRAFT.md 796. **Rule:** H4; R1; R2. **Owning phase:** 3. **Closing stage:** 6.
- **Shape:** module Forward[...Xs] {public alias R = Tuple[Xs...]}; Forward[Integer x 65,536].R on a thread sized for a small depth. **Expected:** Tuple of 65,536 elements; recursion depth independent of element count; linear counters. **Pending:** none.
- **Tests:** native/resolver/tests/probe_sources.rs::captured_probe_arguments_keep_linear_pack_and_default_work (capture and forward 256->1,024, in a probe); native/resolver/tests/template_sources.rs::indexing_a_long_elementwise_pattern_forms_only_one_element (1,024-element pack); native/resolver/tests/templates.rs::peeling_shared_packs_and_indexing_do_not_scan_or_copy_their_prefixes (kernel, 10,000 elements).
- **State:** unverified. Largest source-level pack is 1,024 elements (native/resolver/tests/probe_sources.rs:535-582; native/resolver/tests/template_sources.rs:643-662); 10,000 is kernel-only (native/resolver/tests/templates.rs:573-594); no 65,536 capture-and-forward test; frame depth not asserted
- **Closure:** Session test forwarding a 65,536-element written pack under a depth limit far below 65,536, asserting length, maximum frame depth and linear counters
- **History:** 2026-11-01 03:40 AEDT created as unverified (Stage 0 draft).

### P3-137: FieldsFrom fixture: module First consumes Field elements; First.Name and First.Item resolve; recursion ends at []

- **Source:** dev-docs/VariadicTemplates-ImplementationPlan-DRAFT.md 800-804. **Rule:** other: Elaboration seam (Rust plan 315-316); D6; H1. **Owning phase:** 3. **Closing stage:** 6.
- **Shape:** module Field[public value Name:Text, type T] {public type Item = T}; FieldsFrom[...Specs] peeled by specialize[module First, ...Rest]; FieldsFrom[Field["id", Integer], Field["label", Text]]. **Expected:** First binds bound module Field["id", Integer]; First.Name = "id"; First.Item = Integer; tail reaches the [] specialization; no include or computed names. **Pending:** none.
- **Tests:** native/resolver/tests/data/templates/peeling.garns:empty (recursion ends at []); native/resolver/tests/template_sources.rs::surface_formals_bind_in_order_and_selected_values_keep_their_identity (public value formal of a bound module); native/resolver/tests/template_sources.rs::the_primary_public_formal_is_visible_in_a_selected_specialization (public formal as member).
- **State:** unverified. No FieldsFrom fixture at c46fa30 (git grep FieldsFrom in native: no match); related tests cover the [] base and public formals separately
- **Closure:** Golden fixture plus direct test equivalent to dev-docs/Elaboration-DRAFT.md:170-196 without include or computed names, asserting First.Name and First.Item per element and the [] base
- **History:** 2026-11-01 03:40 AEDT created as unverified (Stage 0 draft).

### P3-138: E_PACK_POSITION: a pack formal not last in a primary or family-formal header

- **Source:** dev-docs/VariadicTemplates-ImplementationPlan-DRAFT.md 559-560. **Rule:** section 3; D2. **Owning phase:** 2. **Closing stage:** 6. Departs from default: Not in defaults; Phase 2 declaration check (plan 246); Gate A covers Phase 2, so closing stage 6, not later.
- **Shape:** module F[...Xs, type T] {}; module G[module M[...A, type T]] {}. **Expected:** E_PACK_POSITION at the pack formal (column 10 for F), the formal being the position; family-formal header too; no use needed. **Pending:** none.
- **Tests:** native/resolver/tests/packs.rs::header_shape_d2 (code and column; family-formal code).
- **State:** passed. native/resolver/tests/packs.rs:73 asserts (E_PACK_POSITION, 10); packs.rs:75, 77 cover combined and family-formal cases; emitted at native/resolver/src/declarations/packs.rs:360-363; normal suite
- **Closure:** Passed: packs.rs::header_shape_d2 runs in the normal suite
- **History:** 2026-11-01 03:40 AEDT created as passed (Stage 0 draft).

### P3-139: E_PACK_MULTIPLE: a second pack in a primary or family-formal header, with a note for the first

- **Source:** dev-docs/VariadicTemplates-ImplementationPlan-DRAFT.md 559-560. **Rule:** section 3; D2. **Owning phase:** 2. **Closing stage:** 6. Departs from default: Not in defaults; Phase 2 declaration check (plan 246); Gate A covers Phase 2, so closing stage 6, not later.
- **Shape:** module F[...Xs, ...Ys] {}; module G[module M[...A, ...B]] {}. **Expected:** E_PACK_MULTIPLE at the second pack (column 17) with a related note naming Xs; family-formal header also rejected. **Pending:** none.
- **Tests:** native/resolver/tests/packs.rs::header_shape_d2 (code, column, note).
- **State:** passed. native/resolver/tests/packs.rs:74-76 and 81-82 assert code, column 17, family-formal code and note Xs; emitted at native/resolver/src/declarations/packs.rs:352-359
- **Closure:** Passed: packs.rs::header_shape_d2 runs in the normal suite
- **History:** 2026-11-01 03:40 AEDT created as passed (Stage 0 draft).

### P3-140: E_PACK_DEFAULT: a pack formal given a default

- **Source:** dev-docs/VariadicTemplates-ImplementationPlan-DRAFT.md 559-560. **Rule:** section 3; D2; hold (Phase3-Log 289-291). **Owning phase:** 2. **Closing stage:** 6. Departs from default: Not in defaults; D2 declaration rule (plan 246); R2 disposition O1 routes it to Stage 6.
- **Shape:** module F[...Xs = Integer] {}. **Expected:** E_PACK_DEFAULT positioned at the default. **Pending:** none.
- **Tests:** native/resolver/tests/packs.rs::a_pack_default_is_a_parse_error (asserts a syntax error instead).
- **State:** failing. D1 grammar has no pack default, so the program is a parse error (native/resolver/tests/packs.rs:85-91; dev-docs/RustResolver-Phase2-Log.md:59); no emission, only a comment at native/resolver/src/declarations/packs.rs:22
- **Closure:** Operator language decision on the discrepancy (drop the code or add the grammar alternative), then a test of the decided positioned outcome; no grammar change before it (R2 Stage 6)
- **History:** 2026-11-01 03:40 AEDT created as failing (Stage 0 draft).

### P3-141: E_PACK_PUBLIC: a public pack formal, positioned

- **Source:** dev-docs/VariadicTemplates-ImplementationPlan-DRAFT.md 559, 561. **Rule:** section 3; D1; D2. **Owning phase:** 2. **Closing stage:** 6. Departs from default: Not in defaults; Phase 2 declaration check (plan 246); Gate A covers Phase 2, so closing stage 6, not later.
- **Shape:** module F[public ...Xs] {}; module C[...Xs]; specialize[public ...R] module C[R...] {}. **Expected:** E_PACK_PUBLIC at the public pack formal in primary and specialization headers (column 10 for F). **Pending:** none.
- **Tests:** native/resolver/tests/packs.rs::header_shape_d2 (code and column; specialization header); tests/test_pack_syntax.py::PackSyntaxTests::test_accepted_forms_produce_their_roles (public pack parses as pack_parameter).
- **State:** passed. native/resolver/tests/packs.rs:78-79 assert (E_PACK_PUBLIC, 10) and the specialization-header code; emitted at native/resolver/src/declarations/packs.rs:348-351
- **Closure:** Passed: packs.rs::header_shape_d2 runs in the normal suite
- **History:** 2026-11-01 03:40 AEDT created as passed (Stage 0 draft).

### P3-142: E_PACK_UNEXPANDED: pack name used without ... and not as the ...[I] receiver, with a formal note

- **Source:** dev-docs/VariadicTemplates-ImplementationPlan-DRAFT.md 559, 561. **Rule:** section 3; D3. **Owning phase:** 2. **Closing stage:** 6. Departs from default: Not in defaults; Phase 2 declaration check (plan 246); 5.2 default puts D3 errors in Phase 3; closing stage 6 for Gate A.
- **Shape:** module F[...Xs] { create Use[Xs] as u }; Use[Xs.Item]; Use[Xs[0]]; module G[...Xs] requires pack_length[Xs] > 0 {}. **Expected:** E_PACK_UNEXPANDED at the use (column 30) with a note at formal Xs (column 10); reported without any use of F. **Pending:** none.
- **Tests:** native/resolver/tests/packs.rs::expansion_sites_d3 (code, column, note); native/resolver/tests/packs.rs::a_nearer_binding_shadows_a_pack (binder scopes).
- **State:** unverified. Tested shapes pass (native/resolver/tests/packs.rs:98-104); dev-docs/RustResolver-Phase2-Log.md:49-50 records a missed report before a shadowing let and no shadowing by inherited members (Phase 5), both untested Gate A review items
- **Closure:** Tests for the let-before-use and inherited-member cases once their Gate A review decides the rule
- **History:** 2026-11-01 03:40 AEDT created as unverified (Stage 0 draft).

### P3-143: E_EXPANSION_NOT_PACK: ... or ...[ over a pattern naming no unexpanded pack

- **Source:** dev-docs/VariadicTemplates-ImplementationPlan-DRAFT.md 559, 561. **Rule:** section 3; D3; D5. **Owning phase:** 2. **Closing stage:** 6. Departs from default: Not in defaults; Phase 2 declaration check (plan 246); 5.4 default lists Args...[0]... as Phase 3; closing stage 6 for Gate A.
- **Shape:** module F[...Xs] { create Tuple[Integer...] as t; create Use[Integer...[0]] as u; create Tuple[Xs...[0]...] as v }. **Expected:** E_EXPANSION_NOT_PACK at the pattern's first token for each shape; no pack note. **Pending:** none.
- **Tests:** native/resolver/tests/packs.rs::expansion_sites_d3 (codes only); native/resolver/tests/packs.rs::specialization_pattern_shape_d4 (code in a pattern); native/resolver/tests/templates.rs::forwarding_zip_elementwise_and_indexing_preserve_element_identity (kernel code).
- **State:** unverified. native/resolver/tests/packs.rs:106-108 and 121 assert codes only; positions (native/resolver/src/declarations/packs.rs:323, 334) and the use-time site (native/resolver/src/templates/resolve.rs:1307-1313) unasserted
- **Closure:** Assert code, line and column for each shape
- **History:** 2026-11-01 03:40 AEDT created as unverified (Stage 0 draft).

### P3-144: E_PACK_NESTED_EXPANSION: a pack re-expanded inside an already expanded pattern

- **Source:** dev-docs/VariadicTemplates-ImplementationPlan-DRAFT.md 559, 561. **Rule:** section 3; D3. **Owning phase:** 2. **Closing stage:** 6. Departs from default: Not in defaults; Phase 2 declaration check (plan 246); 5.2 default puts D3 errors in Phase 3; closing stage 6 for Gate A.
- **Shape:** module F[...Xs] { create Tuple[Box[Xs...]...] as a; create Tuple[Pair[Xs, Tuple[Xs...]]...] as b; create Use[Box[Xs...]...[0]] as c }. **Expected:** E_PACK_NESTED_EXPANSION at the outer expansion with a note at formal Xs. **Pending:** none.
- **Tests:** native/resolver/tests/packs.rs::expansion_sites_d3 (codes only); native/resolver/tests/packs.rs::valid_pack_uses_are_accepted (distinct inner pack accepted).
- **State:** unverified. native/resolver/tests/packs.rs:110-112 assert codes only; emitted note (native/resolver/src/declarations/packs.rs:322, 333) and position unasserted; nesting interpretation awaits Gate A review (dev-docs/RustResolver-Phase2-Log.md:42-47)
- **Closure:** Assert code, position and note for the three shapes
- **History:** 2026-11-01 03:40 AEDT created as unverified (Stage 0 draft).

### P3-145: E_PACK_EXPANSION_CONTEXT: expansion inside a bracket whose receiver is an indexable value

- **Source:** dev-docs/VariadicTemplates-ImplementationPlan-DRAFT.md 559, 562. **Rule:** section 3; D3; H3. **Owning phase:** 3. **Closing stage:** 6. Departs from default: Not in defaults; receiver dispatch is Phase 3 (plan 250; Phase2-Log.md:54).
- **Shape:** module Open[value xs:list[Integer], ...Args] {public alias R = xs[Args...]}; Open[[1], Integer].R and Open.R. **Expected:** E_PACK_EXPANSION_CONTEXT at the expansion element with a note for formal Args, before any pack length is known. **Pending:** pending receiver (M.Items[Args...], M unbound) stays pending; rechecked after binding.
- **Tests:** native/resolver/tests/template_sources.rs::a_value_receiver_rejects_expansions_before_any_pack_length_is_known (code only).
- **State:** unimplemented. Code emitted at the bracket, not the element (native/resolver/src/templates/constants.rs:228-237; resolve.rs:904-911); template diagnostics carry no notes (resolve.rs:176-187); test asserts code only (native/resolver/tests/template_sources.rs:535-546)
- **Closure:** Emit element position and formal note; tests for value and constant-list receivers and a pending receiver rechecked after binding
- **History:** 2026-11-01 03:40 AEDT created as unimplemented (Stage 0 draft).
- **History:** 2026-11-01, G6AU continuation approval: D-16 decided; Apply the qualified approved ruling(s) to the expectation and closure test; earlier source observations remain historical. No test result or state change is implied.


### P3-146: E_PACK_PATTERN: two tails, a non-last tail or an elementwise expansion in a specialization pattern

- **Source:** dev-docs/VariadicTemplates-ImplementationPlan-DRAFT.md 559, 562. **Rule:** section 3; D3; D4. **Owning phase:** 2. **Closing stage:** 6. Departs from default: Not in defaults; D4 shape at declaration (plan 246); 5.3 default puts E_PACK_PATTERN in Phase 3; closing stage 6 for Gate A.
- **Shape:** specialize[...A, ...B] module C[A..., B...] {}; specialize[...A] module D[Tuple[A..., Integer]] {}; specialize[...A] module D[Tuple[Box[A]...]] {}. **Expected:** E_PACK_PATTERN at the offending expansion element with a note for its pack formal. **Pending:** none.
- **Tests:** native/resolver/tests/packs.rs::specialization_pattern_shape_d4 (codes only).
- **State:** unimplemented. Codes asserted (native/resolver/tests/packs.rs:118-120); tail-shape reports carry no note (native/resolver/src/declarations/packs.rs:383), nor do registration checks (native/resolver/src/templates/specializations.rs:245-266); positions unasserted
- **Closure:** Add the formal note to tail-shape reports; assert code, position and note for all three shapes
- **History:** 2026-11-01 03:40 AEDT created as unimplemented (Stage 0 draft).

### P3-147: E_PACK_LENGTH_MISMATCH: packs zipped in one pattern have different concrete lengths

- **Source:** dev-docs/VariadicTemplates-ImplementationPlan-DRAFT.md 559, 562. **Rule:** section 3; D3; D5. **Owning phase:** 3. **Closing stage:** 6. Departs from default: Not in defaults; expansion is Phase 3 (plan 251).
- **Shape:** module Outer[...Ks] { public module Inner[...Vs] {public alias R = Tuple[Pair[Ks, Vs]...]} }; Outer[Integer].Inner[Text, Text].R; also Pair[Ks, Vs]...[0]. **Expected:** Hard E_PACK_LENGTH_MISMATCH at the expansion or index site with notes for both pack formals. **Pending:** pending length keeps the expansion pending; rechecked when concrete.
- **Tests:** native/resolver/tests/templates.rs::forwarding_zip_elementwise_and_indexing_preserve_element_identity (kernel code and pending); native/resolver/tests/probe_sources.rs::written_pack_length_is_independent_of_its_dependent_elements (code inside a supports probe); native/resolver/tests/data/templates/argument_probes.garns:zipped_unequal (soft inside a probe).
- **State:** unimplemented. Code emitted without notes (native/resolver/src/templates/resolve.rs:1338-1348; related is empty at resolve.rs:184); no explicit-site source test; the probe case is a Phase 4 context (native/resolver/tests/probe_sources.rs:524-532)
- **Closure:** Emit formal notes; Session test at an explicit site asserting code, position and both notes, plus pending-then-concrete recheck
- **History:** 2026-11-01 03:40 AEDT created as unimplemented (Stage 0 draft).

### P3-148: E_PACK_ELEMENT_RUNTIME: pack element needing runtime (call step, runtime list or catalogue, non-constant index)

- **Source:** dev-docs/VariadicTemplates-ImplementationPlan-DRAFT.md 559, 563. **Rule:** section 3; H3. **Owning phase:** 3. **Closing stage:** 6. Departs from default: Not in defaults; H3 classification is Phase 3 (plan 250); H6 element cases follow D-6.
- **Shape:** module Pack[...Xs] {}; Pack[x.f(1)]; Pack[Catalog.entries[0]]; Pack[Limits[N]] with N non-constant. **Expected:** E_PACK_ELEMENT_RUNTIME at the element with notes; nothing executed. **Pending:** pending receiver: element stays pending and is classified after binding.
- **Tests:** none yet.
- **State:** unimplemented. No E_PACK_ELEMENT_RUNTIME in native at c46fa30 (git grep: none); a call step gives E_TYPE_FORM (native/resolver/src/templates/indexing.rs:65-71); hold lists it open (dev-docs/RustResolver-Phase3-Log.md:276)
- **Closure:** Implement H3 runtime classification; positioned tests for call step, runtime list, catalogue and non-constant index elements
- **History:** 2026-11-01 03:40 AEDT created as unimplemented (Stage 0 draft).
- **History:** 2026-11-01, G6AU continuation approval: D-16 decided; Apply the qualified approved ruling(s) to the expectation and closure test; earlier source observations remain historical. No test result or state change is implied.


### P3-149: E_PACK_ELEMENT_UNTYPED: an untyped empty list captured as a pack element

- **Source:** dev-docs/VariadicTemplates-ImplementationPlan-DRAFT.md 559, 563. **Rule:** section 3; D7. **Owning phase:** 3. **Closing stage:** 6. Departs from default: Not in defaults; capture is Phase 3 (plan 249).
- **Shape:** module Pack[...Args] {}; Pack[[]]; contrast module Typed[public value V:list[Integer]] {}; Typed[[]].V. **Expected:** E_PACK_ELEMENT_UNTYPED at the [] element with a note for formal Args; no inference from a later consumer. **Pending:** none.
- **Tests:** native/resolver/tests/template_sources.rs::a_pack_capture_cannot_infer_an_empty_list_type_from_a_later_consumer (code only).
- **State:** unimplemented. Code produced by renaming E_CONSTANT_INVALID_VALUE on its message (native/resolver/src/templates/source_binding.rs:277-284); no note (resolve.rs:176-187); test asserts code only (native/resolver/tests/template_sources.rs:440-451)
- **Closure:** Emit the formal note; assert code, position and note, plus the Typed[[]].V contrast
- **History:** 2026-11-01 03:40 AEDT created as unimplemented (Stage 0 draft).

### P3-150: E_PACK_INDEX: non-Integer, negative or out-of-range index in ...[I] or pack_element

- **Source:** dev-docs/VariadicTemplates-ImplementationPlan-DRAFT.md 559, 563. **Rule:** section 3; D5. **Owning phase:** 3. **Closing stage:** 6. Departs from default: Not in defaults; D5 indexing is Phase 3 (plan 256).
- **Shape:** module Index[...Args] {E = Args...[0]; N = Args...[-1]; W = pack_element[true, Args...]; F = pack_element[2, Args...]}; Index[], Index[Integer]. **Expected:** E_PACK_INDEX at the index with a note for formal Args, in both forms. **Pending:** pending index or pending pack stays PendingPackIndex; rechecked when concrete.
- **Tests:** native/resolver/tests/template_sources.rs::pack_index_errors_and_pending_lengths_are_positioned (code, file, column > 1, pending); native/resolver/tests/templates.rs::forwarding_zip_elementwise_and_indexing_preserve_element_identity (kernel).
- **State:** unimplemented. Codes and pending asserted (native/resolver/tests/template_sources.rs:587-602), position only as column > 1; no note emitted (native/resolver/src/templates/indexing.rs:110-131; resolve.rs:176-187)
- **Closure:** Emit the formal note; assert exact line, column and note for every shape; pending-then-concrete recheck
- **History:** 2026-11-01 03:40 AEDT created as unimplemented (Stage 0 draft).
- **History:** 2026-11-01, G6AU continuation approval: D-17 decided; Apply the qualified approved ruling(s) to the expectation and closure test; earlier source observations remain historical. No test result or state change is implied.


### P3-151: E_INDEX_EMPTY: empty brackets on an indexable value

- **Source:** dev-docs/VariadicTemplates-ImplementationPlan-DRAFT.md 559, 564. **Rule:** section 3; D1. **Owning phase:** 3. **Closing stage:** 6. Departs from default: Not in defaults; receiver dispatch is Phase 3 (plan 250); constant-context cases follow H6 rows (D-6).
- **Shape:** module V[value xs:list[Integer]] {public alias R = xs[]}; V[[1]].R; contrast F[] on a family. **Expected:** E_INDEX_EMPTY at the empty bracket; F[] on a family stays an application. **Pending:** pending receiver stays pending; rechecked after binding.
- **Tests:** native/resolver/tests/probe_sources.rs::constant_index_failures_use_index_type_and_length_evidence (code inside supports probes).
- **State:** unverified. Emitted at native/resolver/src/templates/constants.rs:239-240 and resolve.rs:913-914; asserted only inside requires supports(...) probes, without position (native/resolver/tests/probe_sources.rs:450, 454)
- **Closure:** Explicit template-argument test asserting code and position, plus a pending receiver rechecked after binding
- **History:** 2026-11-01 03:40 AEDT created as unverified (Stage 0 draft).
- **History:** 2026-11-01, G6AU continuation approval: D-16, D-18 decided; Apply the qualified approved ruling(s) to the expectation and closure test; earlier source observations remain historical. No test result or state change is implied.


### P3-152: E_NO_SPECIALIZATION is reused with retained rejection evidence

- **Source:** dev-docs/VariadicTemplates-ImplementationPlan-DRAFT.md 570. **Rule:** section 3; R3. **Owning phase:** 3. **Closing stage:** 3. Departs from default: Not in defaults; per-candidate reasons are the Phase 3 decision record (Stage 3); message text is the Phase 6 row (R2 Stage 0 step 5).
- **Shape:** module Pick[...Args]; specialize[module N[type T]] module Pick[N] {}; specialize[module N[...Xs]] module Pick[N] {}; Pick[Pair].Result. **Expected:** E_NO_SPECIALIZATION at the application; one retained entry per rejected candidate with stage and reason category. **Pending:** dependent application: no selection or diagnostic until concrete.
- **Tests:** native/resolver/tests/data/templates/family_patterns.garns:incompatible (code only); native/resolver/tests/template_sources.rs::dependent_applications_defer_selection_until_the_enclosing_formals_are_bound (code after a pending stage).
- **State:** unimplemented. Rejected candidates are dropped without reasons (native/resolver/src/templates/specializations.rs:628-681) and the message has none (735-743); reference keeps candidate_rejections (garns/frontend/specialization.py:273-279, 401-406)
- **Closure:** Stage 3 record test: one entry per rejected candidate with stage and reason, matching the Stage 1.2 capture by candidate, stage and reason category
- **History:** 2026-11-01 03:40 AEDT created as unimplemented (Stage 0 draft).

### P3-153: Existing codes are reused unchanged; existing programs get the reference's codes and positions (R3)

- **Source:** dev-docs/VariadicTemplates-ImplementationPlan-DRAFT.md 567-573. **Rule:** section 3; R3. **Owning phase:** 3. **Closing stage:** 6. Departs from default: Not in defaults; Gate A template-diagnostic parity, core replay being the Phase 2 half; graph and report parity are Phase 6.
- **Shape:** The 1,701 context-free template queries, 35 setup-diagnostic programs and 1,458 core programs. **Expected:** Same code and position as the Python reference on every record, except approved R8 and P0-1 differences. **Pending:** none.
- **Tests:** native/resolver/tests/template_parity.rs::native_replay_preserves_the_query_denominator_and_emits_bound_identities (replay tool only); native/resolver/tests/template_parity.rs::replay_separates_existing_setup_errors_from_diagnostics_added_by_a_query (replay tool only).
- **State:** failing. 39 of 1,701 queries differ, 3 of them current-phase defects (queries 1780, 17036, 17056); 35 setup-diagnostic programs untriaged (dev-docs/RustResolver-Phase3-Log.md:299-315); replay is ignored evidence, not the normal suite
- **Closure:** Stage 6 denominators 1, 3 and 4: every difference approved or moved by dated decision, and 0 core differences
- **History:** 2026-11-01 03:40 AEDT created as failing (Stage 0 draft).

### P3-154: More than one pack in a primary or family-formal header gives E_PACK_MULTIPLE; specialization headers may declare several

- **Source:** dev-docs/VariadicTemplates-ImplementationPlan-DRAFT.md 828. **Rule:** section 7; D2. **Owning phase:** 2. **Closing stage:** 6. Departs from default: Not in defaults; Phase 2 declaration check (plan 246); Gate A covers Phase 2, so closing stage 6, not later.
- **Shape:** module F[...Xs, ...Ys] {}; module G[module M[...A, ...B]] {}; specialize[...A, type T, ...B] module F2[Tuple[A...], Tuple[T, B...]] {}. **Expected:** E_PACK_MULTIPLE positioned at the second pack in primary and family-formal headers; the specialization header is accepted. **Pending:** none.
- **Tests:** native/resolver/tests/packs.rs::header_shape_d2 (code and column); native/resolver/tests/packs.rs::valid_pack_uses_are_accepted (several specialization packs).
- **State:** passed. native/resolver/tests/packs.rs:74-76 assert codes and column 17; packs.rs:39-40 with 46-49 accept several specialization packs without diagnostics
- **Closure:** Passed: both tests run in the normal suite
- **History:** 2026-11-01 03:40 AEDT created as passed (Stage 0 draft).

### P3-155: Two pack tails in one pattern sequence, or a tail not last, gives E_PACK_PATTERN

- **Source:** dev-docs/VariadicTemplates-ImplementationPlan-DRAFT.md 829. **Rule:** section 7; D4. **Owning phase:** 2. **Closing stage:** 6. Departs from default: Not in defaults; D4 shape at declaration (plan 246); 5.3 default puts it in Phase 3; closing stage 6 for Gate A.
- **Shape:** specialize[...A, ...B] module C[A..., B...] {}; specialize[...A] module D[Tuple[A..., Integer]] {}. **Expected:** E_PACK_PATTERN positioned at the second or non-last tail. **Pending:** none.
- **Tests:** native/resolver/tests/packs.rs::specialization_pattern_shape_d4 (codes only).
- **State:** unverified. native/resolver/tests/packs.rs:118-119 assert codes only; position from native/resolver/src/declarations/packs.rs:376-384 unasserted
- **Closure:** Assert code, line and column for both shapes
- **History:** 2026-11-01 03:40 AEDT created as unverified (Stage 0 draft).

### P3-156: A pack default gives E_PACK_DEFAULT

- **Source:** dev-docs/VariadicTemplates-ImplementationPlan-DRAFT.md 830. **Rule:** section 7; D2. **Owning phase:** 2. **Closing stage:** 6. Departs from default: Not in defaults; D2 declaration rule (plan 246); R2 disposition O1 routes it to Stage 6.
- **Shape:** module F[...Xs = Integer] {}. **Expected:** E_PACK_DEFAULT, positioned. **Pending:** none.
- **Tests:** native/resolver/tests/packs.rs::a_pack_default_is_a_parse_error (asserts a syntax error instead).
- **State:** failing. Parse error, not E_PACK_DEFAULT (native/resolver/tests/packs.rs:85-91; dev-docs/RustResolver-Phase2-Log.md:59; dev-docs/RustResolver-Phase3-Log.md:289-291)
- **Closure:** Operator language decision, then a test of the decided positioned outcome
- **History:** 2026-11-01 03:40 AEDT created as failing (Stage 0 draft).

### P3-157: public ...Args gives E_PACK_PUBLIC

- **Source:** dev-docs/VariadicTemplates-ImplementationPlan-DRAFT.md 831. **Rule:** section 7; D1; D2. **Owning phase:** 2. **Closing stage:** 6. Departs from default: Not in defaults; Phase 2 declaration check (plan 246); Gate A covers Phase 2, so closing stage 6, not later.
- **Shape:** module F[public ...Xs] {}; module C[...Xs]; specialize[public ...R] module C[R...] {}. **Expected:** E_PACK_PUBLIC positioned at the pack formal. **Pending:** none.
- **Tests:** native/resolver/tests/packs.rs::header_shape_d2 (code and column).
- **State:** passed. native/resolver/tests/packs.rs:78-79 assert (E_PACK_PUBLIC, 10) and the specialization-header code
- **Closure:** Passed: packs.rs::header_shape_d2 runs in the normal suite
- **History:** 2026-11-01 03:40 AEDT created as passed (Stage 0 draft).

### P3-158: Re-expanding a pack inside an already expanded pattern gives E_PACK_NESTED_EXPANSION

- **Source:** dev-docs/VariadicTemplates-ImplementationPlan-DRAFT.md 832. **Rule:** section 7; D3. **Owning phase:** 2. **Closing stage:** 6. Departs from default: Not in defaults; Phase 2 declaration check (plan 246); 5.2 default puts D3 errors in Phase 3; closing stage 6 for Gate A.
- **Shape:** module F[...Xs] { create Tuple[Box[Xs...]...] as t }; contrast Tuple[Pair[Ks, Tuple[Vs...]]...] with distinct packs. **Expected:** E_PACK_NESTED_EXPANSION positioned at the outer expansion; the distinct-pack form is accepted. **Pending:** none.
- **Tests:** native/resolver/tests/packs.rs::expansion_sites_d3 (codes only); native/resolver/tests/packs.rs::valid_pack_uses_are_accepted (distinct inner pack).
- **State:** unverified. native/resolver/tests/packs.rs:110-112 assert codes only; packs.rs:37 accepts the distinct case; position unasserted
- **Closure:** Assert code, line and column
- **History:** 2026-11-01 03:40 AEDT created as unverified (Stage 0 draft).

### P3-159: An elementwise pattern in a specialization pattern gives E_PACK_PATTERN

- **Source:** dev-docs/VariadicTemplates-ImplementationPlan-DRAFT.md 833. **Rule:** section 7; D3; D4. **Owning phase:** 2. **Closing stage:** 6. Departs from default: Not in defaults; D4 shape at declaration (plan 246); 5.3 default puts it in Phase 3; closing stage 6 for Gate A.
- **Shape:** module D[type X]; specialize[...A] module D[Tuple[Box[A]...]] {}; body create Tuple[Box[A]...] as b accepted. **Expected:** E_PACK_PATTERN positioned at the elementwise expansion; the same form in the body is accepted. **Pending:** none.
- **Tests:** native/resolver/tests/packs.rs::specialization_pattern_shape_d4 (code; body accepted).
- **State:** unverified. native/resolver/tests/packs.rs:120 asserts the code and 123-124 the accepted body; position (native/resolver/src/declarations/packs.rs:325-327) unasserted
- **Closure:** Assert code, line and column
- **History:** 2026-11-01 03:40 AEDT created as unverified (Stage 0 draft).

### P3-160: Expansion inside an index bracket (xs[Args...]) gives E_PACK_EXPANSION_CONTEXT

- **Source:** dev-docs/VariadicTemplates-ImplementationPlan-DRAFT.md 835. **Rule:** section 7; D3; H3. **Owning phase:** 3. **Closing stage:** 6. Departs from default: Not in defaults; receiver dispatch is Phase 3 (plan 250).
- **Shape:** module Open[value xs:list[Integer], ...Args] {public alias R = xs[Args...]}; Open.R. **Expected:** E_PACK_EXPANSION_CONTEXT, positioned; the grammar accepts the form. **Pending:** pending receiver stays pending; rechecked after binding.
- **Tests:** native/resolver/tests/template_sources.rs::a_value_receiver_rejects_expansions_before_any_pack_length_is_known (code only); tests/test_pack_syntax.py::PackSyntaxTests::test_accepted_forms_produce_their_roles (parses).
- **State:** unverified. native/resolver/tests/template_sources.rs:535-546 asserts the code only; position (native/resolver/src/templates/constants.rs:228-237) and pending receiver untested
- **Closure:** Assert code and position; pending-receiver recheck test
- **History:** 2026-11-01 03:40 AEDT created as unverified (Stage 0 draft).
- **History:** 2026-11-01, G6AU continuation approval: D-16 decided; Apply the qualified approved ruling(s) to the expectation and closure test; earlier source observations remain historical. No test result or state change is implied.


### P3-161: Constraint implication beyond token identity is not proved; family-signature mismatch gives E_FAMILY_SIGNATURE

- **Source:** dev-docs/VariadicTemplates-ImplementationPlan-DRAFT.md 841. **Rule:** section 7; H2. **Owning phase:** 3. **Closing stage:** 6. Departs from default: Not in defaults; H2 family matching is Phase 3 (plan 254-255).
- **Shape:** module Types {public alias Count = Integer}; module Different[value N:Types.Count] {}; module Takes[module F[value N:Integer]] {public alias R = F[1]}; Takes[Different].R. **Expected:** E_FAMILY_SIGNATURE naming the constraint rule and formal position, positioned at the argument; Takes[Exact].R resolves. **Pending:** none.
- **Tests:** native/resolver/tests/template_sources.rs::family_constraint_proof_uses_exact_tokens_instead_of_resolved_alias_identity (code and rule text).
- **State:** unverified. native/resolver/tests/template_sources.rs:364-378 asserts the code and "constraint" in the message; formal-position text (native/resolver/src/templates/binding.rs:286-293) and source position unasserted
- **Closure:** Assert the full message with position 1 and the diagnostic line and column
- **History:** 2026-11-01 03:40 AEDT created as unverified (Stage 0 draft).

### P3-162: Compile-time scope: template arguments and pack elements never run runtime code

- **Source:** dev-docs/VariadicTemplates-ImplementationPlan-DRAFT.md 845-846. **Rule:** section 8; H3. **Owning phase:** 3. **Closing stage:** 6. Departs from default: Not in defaults; H3 classification is Phase 3 (plan 250); constant contexts are Phase 4.
- **Shape:** module Pack[...Xs] {}; Pack[x.f(1)]; module F[value N:Integer] {}; F[x.f(1)]. **Expected:** Pack element: E_PACK_ELEMENT_RUNTIME; scalar: the reference's code and position (R3); nothing executed. **Pending:** pending receiver stays pending, classified after binding.
- **Tests:** native/resolver/tests/probe_sources.rs::declared_value_types_stay_independent_of_the_supplied_payload (E_CONSTANT_RUNTIME inside a probe).
- **State:** unimplemented. E_PACK_ELEMENT_RUNTIME absent at c46fa30; a call step gives E_TYPE_FORM (native/resolver/src/templates/indexing.rs:65-71) or E_CONSTANT_UNSUPPORTED in causal uses (native/resolver/src/templates/reference_uses.rs:336-343)
- **Closure:** H3 runtime classification implemented; positioned element and scalar tests, scalar matching the reference
- **History:** 2026-11-01 03:40 AEDT created as unimplemented (Stage 0 draft).

### P3-163: No arbitrary intent-predicate evaluation: unsupported constraints on pack consumption fail closed like scalars

- **Source:** dev-docs/VariadicTemplates-ImplementationPlan-DRAFT.md 845-846. **Rule:** section 8; D8. **Owning phase:** 3. **Closing stage:** 6. Departs from default: Not in defaults; D8 consumption is Phase 3 (plan 256), like the 5.6 D8 bullet.
- **Shape:** Intent-typed value formal module Uses[value N:Small] {}; module Forward[...Xs] {public alias R = Uses[Xs...]}; Uses[1] versus Forward[1].R. **Expected:** Scalar and pack element give the same hard positioned E_CONSTANT_UNSUPPORTED; never silent acceptance. **Pending:** none.
- **Tests:** native/resolver/tests/template_sources.rs::captured_value_admission_matches_scalar_admission_without_reforming (scalar/pack parity for Integer).
- **State:** unverified. Fail-closed paths exist (native/resolver/src/templates/admission.rs:140-145; binding.rs:213-217); no test uses an intent-typed or unsupported constraint
- **Closure:** Paired scalar and pack test asserting the same hard positioned E_CONSTANT_UNSUPPORTED
- **History:** 2026-11-01 03:40 AEDT created as unverified (Stage 0 draft).
- **History:** 2026-11-01, G6AU continuation approval: D-22 decided; Separate supported nominal incompatibility (E_CONSTRAINT) from genuinely unsupported checks (hard E_CONSTANT_UNSUPPORTED); neither silently accepts the base scalar.


### P3-164: Errors in explicitly written arguments stay hard, never candidate rejection

- **Source:** dev-docs/VariadicTemplates-ImplementationPlan-DRAFT.md 847-849. **Rule:** section 8; P0-1 rule 1; D5. **Owning phase:** 3. **Closing stage:** 3. Departs from default: Not in defaults; candidate rejection is Phase 3 selection (plan 252-253).
- **Shape:** module Pick[...Xs] {R = Integer}; specialize[type H, ...T] module Pick[H, T...] {R = Text}; module Use[...Args] {R = Pick[Args...[2]].R}; Use[Integer].R. **Expected:** Hard E_PACK_INDEX at the written index; no candidate rejection or primary fallback. **Pending:** none.
- **Tests:** native/resolver/tests/template_sources.rs::pack_index_errors_and_pending_lengths_are_positioned (explicit errors, no candidates); native/resolver/tests/probe_sources.rs::alias_template_failure_cannot_hide_an_independent_later_argument (probe context).
- **State:** unverified. No unguarded test of an explicit-argument error on an application with candidates; native/resolver/tests/template_sources.rs:587-602 has none; probe_sources.rs:605-629 is a Phase 4 context
- **Closure:** Unguarded Session test with candidates, also reordered, asserting the hard error and its position
- **History:** 2026-11-01 03:40 AEDT created as unverified (Stage 0 draft).

### P3-165: Only argument-dependent failures in immediate substitution reject a candidate

- **Source:** dev-docs/VariadicTemplates-ImplementationPlan-DRAFT.md 847-849. **Rule:** section 8; P0-1 rule 1. **Owning phase:** 3. **Closing stage:** 3. Departs from default: Not in defaults; Phase 3 selection; F1 itself is reserved row P3-001.
- **Shape:** F1 program (targeted review 60-75) and its dependent variant; a failure under a nested interface token. **Expected:** Dependent failure in the current interface rejects; independent, closed or nested-boundary failure stays hard. **Pending:** pending obligation keeps its boundary and is rechecked when concrete.
- **Tests:** native/resolver/tests/substitution.rs::only_current_immediate_context_evidence_can_reject_and_bodies_are_barriers (kernel can_reject); native/resolver/tests/probe_sources.rs::alias_template_unused_arguments_cannot_soften_closed_or_ordinary_body_errors (probe context).
- **State:** failing. F1 turns an independent E_MEMBER into fallback once a second inapplicable candidate exists (dev-docs/RustResolver-ConvergenceReview-2026-11-01.md:52-81; native/resolver/src/templates/argument_uses.rs:250-255, 291-295)
- **Closure:** P3-001 passes, plus an unguarded source test contrasting permitted dependent rejection with independent hard failure
- **History:** 2026-11-01 03:40 AEDT created as failing (Stage 0 draft).

### P3-166: Selected-body errors are a hard barrier; no fallback to the primary or another candidate

- **Source:** dev-docs/VariadicTemplates-ImplementationPlan-DRAFT.md 847-849. **Rule:** section 8; P0-1 rule 1. **Owning phase:** 3. **Closing stage:** 3. Departs from default: Not in defaults; selection is Phase 3 (plan 252-253).
- **Shape:** module Choice[type T] {R = Integer}; specialize module Choice[Text] {R = Missing}; pack variant specialize[type H, ...T] module C[H, T...] {R = Missing}. **Expected:** Hard E_NAME at Missing in both; other applications still resolve. **Pending:** none.
- **Tests:** native/resolver/tests/template_sources.rs::a_selected_body_error_never_falls_back_to_the_primary_body (scalar); native/resolver/tests/substitution.rs::only_current_immediate_context_evidence_can_reject_and_bodies_are_barriers (kernel body barrier).
- **State:** unverified. native/resolver/tests/template_sources.rs:923-932 asserts hard E_NAME for a scalar specialization only; no pack variant, position or warm repeat
- **Closure:** Pack-specialization variant with position, repeated warm
- **History:** 2026-11-01 03:40 AEDT created as unverified (Stage 0 draft).

### P3-167: Ambiguity, cycles and budget exhaustion inside candidate substitution stay hard, never mismatches

- **Source:** dev-docs/VariadicTemplates-ImplementationPlan-DRAFT.md 848-849. **Rule:** section 8; R4. **Owning phase:** 3. **Closing stage:** 3. Departs from default: Not in defaults; selection is Phase 3 (plan 252-253).
- **Shape:** Candidate default or non-deduced replay that hits E_SPECIALIZATION_AMBIGUOUS, E_ALIAS_CYCLE or E_ALIAS_LIMIT during selection. **Expected:** The hard diagnostic propagates; candidate not dropped; no leftover frames; no cached success. **Pending:** none.
- **Tests:** native/resolver/tests/substitution.rs::only_current_immediate_context_evidence_can_reject_and_bodies_are_barriers (limit and ambiguity codes cannot reject); native/resolver/tests/templates.rs::resource_failure_is_an_error_rather_than_candidate_rejection (kernel budget); native/resolver/tests/probe_sources.rs::alias_probe_cycles_are_hard_and_leave_no_active_boundary (cycle in a probe); native/resolver/tests/template_sources.rs::resource_and_cycle_failures_do_not_leave_active_frames_or_poison_other_queries (top level).
- **State:** unverified. Kernel list omits cycle codes (native/resolver/tests/substitution.rs:161-178); the source cycle case is a Phase 4 probe (probe_sources.rs:651-673); no unguarded candidate-substitution case
- **Closure:** Unguarded source tests for ambiguity, cycle and budget inside candidate substitution, each hard with later queries unaffected
- **History:** 2026-11-01 03:40 AEDT created as unverified (Stage 0 draft).

### P3-168: Seam: the selection record keeps guard rejections before ranking and ranks by pattern only

- **Source:** dev-docs/VariadicTemplates-ImplementationPlan-DRAFT.md 850-851. **Rule:** section 8; D4. **Owning phase:** 3. **Closing stage:** 3. Departs from default: Phase 3 seam row for a Phase 4 item (R2 Stage 0 step 6); decision-record stage guard.
- **Shape:** The two guarded F[1] candidates above; inspect the selection record. **Expected:** One entry per candidate: false guard rejected at stage guard; ranking sees viable candidates only; no condition tiebreak. **Pending:** pending guard recorded as pending, not as a rejection.
- **Tests:** none yet.
- **State:** unimplemented. No decision record at c46fa30; failed candidates are skipped without reasons (native/resolver/src/templates/specializations.rs:628-681)
- **Closure:** Stage 3 slice 3 record test on guarded candidates showing stage, reason and one entry per candidate
- **History:** 2026-11-01 03:40 AEDT created as unimplemented (Stage 0 draft).
- **History:** 2026-11-01, G6AU continuation approval: D-20 decided; Apply the qualified approved ruling(s) to the expectation and closure test; earlier source observations remain historical. No test result or state change is implied.


### P3-169: Specializations belong to the family's source package; aliases do not transfer ownership

- **Source:** dev-docs/VariadicTemplates-ImplementationPlan-DRAFT.md 852. **Rule:** section 8; R3. **Owning phase:** 3. **Closing stage:** 6. Departs from default: Not in defaults; specialization registration is Phase 3 (plan 252).
- **Shape:** a.garns: export module F[type T]; b.garns: import "a.garns" as p; specialize module p.F[Text] {}. **Expected:** E_SPECIALIZATION_OWNER at the specialization with the reference's message, position and family note; a same-package alias may specialize. **Pending:** none.
- **Tests:** native/resolver/tests/data/templates/alias_patterns.garns:family_alias (same-package alias registers); tests/test_specialization.py::SpecializationTests::test_imported_alias_retains_family_identity (reference).
- **State:** unverified. Check at native/resolver/src/templates/specializations.rs:136-137 has no Rust test; the reference adds a family note (garns/frontend/specialization.py:156-158) that Session::fail does not (native/resolver/src/templates/resolve.rs:176-187)
- **Closure:** Two-file Rust test asserting code, message, position and note against the reference
- **History:** 2026-11-01 03:40 AEDT created as unverified (Stage 0 draft).

### P3-170: Seam: binding a family to a family formal does not evaluate the family's requires

- **Source:** dev-docs/VariadicTemplates-ImplementationPlan-DRAFT.md 853-854. **Rule:** section 8; H2. **Owning phase:** 3. **Closing stage:** 6. Departs from default: Phase 3 seam row for a Phase 4 item (R2 Stage 0 step 6); H2 binding is Phase 3 (plan 254-255).
- **Shape:** module Guarded[type T] requires evaluate(false) {}; module Takes[module F[type T]] {}; Takes[Guarded]. **Expected:** Binding succeeds; satisfies checks the signature only. **Pending:** none.
- **Tests:** none yet.
- **State:** unverified. satisfies compares length, kinds, constraints and nested signatures only (native/resolver/src/templates/binding.rs:269-330); no test
- **Closure:** Rust test: binding succeeds and the failure appears only when F is applied
- **History:** 2026-11-01 03:40 AEDT created as unverified (Stage 0 draft).

### P3-171: Authored ASTs are shared and immutable

- **Source:** dev-docs/VariadicTemplates-ImplementationPlan-DRAFT.md 855. **Rule:** section 8. **Owning phase:** 3. **Closing stage:** 6. Departs from default: Not in defaults; templates read the authored CST (Rust plan 158, 248-256).
- **Shape:** Box[Integer] and Box[Text] from one family body; one specialization body reached by two applications. **Expected:** Both instances read the same authored nodes; no per-instance syntax copy or mutation. **Pending:** none.
- **Tests:** none yet.
- **State:** unverified. Session holds borrowed CST references (&'a Value; diagnostics record the node pointer, native/resolver/src/templates/resolve.rs:176-186); no test asserts sharing
- **Closure:** Test asserting identical syntax node identities across instances and no syntax storage growth per instance
- **History:** 2026-11-01 03:40 AEDT created as unverified (Stage 0 draft).

### P3-172: Zero, one and many actuals bind a pack-only family in order

- **Source:** dev-docs/VariadicTemplates-DRAFT.md 394. **Rule:** D2 (draft rule 2, draft 76-79; Rust plan 249). **Owning phase:** 3. **Closing stage:** 6.
- **Shape:** module Tuple[...Items] {}; Outer[].Inner[].Result; Tuple[Outer]; Forward[Integer, Boolean].Result = Tuple[Text, Xs..., Integer, Xs...]. **Expected:** Tuple[]; Tuple[Outer]; Tuple[Text, Integer, Boolean, Integer, Integer, Boolean]; no E_ARITY. **Pending:** none.
- **Tests:** native/resolver/tests/data/templates/expansions.garns:empty (zero actuals give Tuple[]); native/resolver/tests/data/templates/expansions.garns:captured_family (one actual); native/resolver/tests/data/templates/expansions.garns:forward (two actuals bound in order); native/resolver/tests/data/templates/peeling.garns:many (three actuals); native/resolver/tests/templates.rs::fixed_defaults_use_prior_bindings_and_the_pack_keeps_one_slot (kernel empty and two-element tail).
- **State:** passed. template_goldens.rs:57 asserts expansions.expected:1,3,4 and peeling.expected:2 in the normal suite (140 passed, RustResolver-Continuation-Log.md Stage 0 step 1)
- **Closure:** Already passed; same golden results in the frozen-ledger run
- **History:** 2026-11-01 03:40 AEDT created as passed (Stage 0 draft).

### P3-173: Fixed prefix with and without defaults binds fixed slots first, remainder to the pack

- **Source:** dev-docs/VariadicTemplates-DRAFT.md 394. **Rule:** D2 (draft 76-79, 240-254); hold (RustResolver-Phase3-Log.md 275). **Owning phase:** 3. **Closing stage:** 6.
- **Shape:** FixedPrefix[type A, type B = Integer, ...Rest] with [Text], [Text, Boolean], [Text, Boolean, "tail"], [Text, "tail"]; Required[type A, ...Rest] with [], [Text]. **Expected:** Rest empty, B=Integer; B=Boolean, Rest empty; Rest=("tail"); E_ARGUMENT_KIND at "tail" (never moved into Rest); Required[] E_ARITY at the bracket; Required[Text] Rest empty. **Pending:** none.
- **Tests:** native/resolver/tests/templates.rs::fixed_defaults_use_prior_bindings_and_the_pack_keeps_one_slot (kernel only: defaults and tail; no source, no E_ARITY, no wrong-kind actual); native/resolver/tests/templates.rs::consumption_uses_one_admission_service_for_defaults_and_elements (kernel E_ARGUMENT_KIND).
- **State:** unverified. Kernel tests only (templates.rs:80-111, 170-195). Scratch probe at c46fa30 gave every expected result (E_ARGUMENT_KIND 8:40, E_ARITY at the bracket 9:39); not in tree
- **Closure:** Source test or golden with all six applications passing in the normal suite
- **History:** 2026-11-01 03:40 AEDT created as unverified (Stage 0 draft).

### P3-174: Mixed type, module and value elements keep kind and identity through capture and forwarding

- **Source:** dev-docs/VariadicTemplates-DRAFT.md 395-396. **Rule:** H3 (variadic plan 445-474); draft 110-117; draft rule 3 (80-89). **Owning phase:** 3. **Closing stage:** 6.
- **Shape:** Arguments[...Args]; Forward[...Args] { Result = Arguments[Args...] }; Arguments[Integer, "name", 42, true, Example] vs Forward[same].Result; Arguments[Integer] vs [42] vs ["42"]. **Expected:** Forwarded result is the direct application's instance; Integer type, "name", 42, true and Example keep order and stay pairwise distinct. **Pending:** none.
- **Tests:** native/resolver/tests/data/templates/expansions.garns:forward (types only); native/resolver/tests/template_sources.rs::expansion_elements_do_not_receive_scalar_auto_application (forwarded Store[] equals direct; module only); native/resolver/tests/data/templates/family_patterns.garns:captured_family (family versus application, one element).
- **State:** unverified. No mixed-kind sequence test in tree. Scratch probe at c46fa30: direct, forwarded and alias-forwarded results share one TermId; Integer, 42, "42", true and Example have distinct TermIds
- **Closure:** Source test asserting direct == forwarded identity and distinct identities for the five kinds
- **History:** 2026-11-01 03:40 AEDT created as unverified (Stage 0 draft).

### P3-175: Typed unpacking: type, Integer, Boolean, Text and module patterns each consume only their kind

- **Source:** dev-docs/VariadicTemplates-DRAFT.md 395-396. **Rule:** D8, H1; draft 106-108, 304-307, 336-341; D4 registration (variadic plan 228-229). **Owning phase:** 3. **Closing stage:** 6.
- **Shape:** Pick[...Args] with specialize[type T] Pick[T], [value N:Integer] Pick[N], [value F:Boolean] Pick[F], [value L:Text] Pick[L], [module M] Pick[M]; Pick[Integer], [42], [true], ["42"], [Example]; both declaration orders. **Expected:** Candidates register as distinct; each query selects its own kind's candidate; no reinterpretation; same result in both orders. **Pending:** none.
- **Tests:** native/resolver/tests/template_sources.rs::deduced_arguments_share_admission_and_missing_candidate_defaults_form_in_order (one value candidate: accepts 1, rejects "text"); native/resolver/tests/data/templates/family_patterns.garns:captured_family (module M rejects a family; family pattern selected); native/resolver/tests/data/templates/family_patterns.garns:captured_application (module M accepts Store[]).
- **State:** failing. Scratch probe at c46fa30 (/private/tmp/claude-501/-Volumes-projects-limbo-garns-wz/21c7da24-f4c0-46fc-a29c-eb0ec52aada9/scratchpad/c46/native/resolver/tests/ledger_probe.rs, log /private/tmp/claude-501/-Volumes-projects-limbo-garns-wz/21c7da24-f4c0-46fc-a29c-eb0ec52aada9/scratchpad/probe-all.log): value N:Integer, F:Boolean and L:Text candidates give E_DUPLICATE_SPECIALIZATION at the second value candidate for every query, both orders, also as sequence prefixes [value N:Integer, ...R] vs [value B:Boolean, ...R]. Pattern key keeps only the variable's domain (matching.rs:613-615; specializations.rs:181-210); a registration error then fails every query (specializations.rs:14-37). Type, one value and module candidates select correctly
- **Closure:** Normal-suite source test with the five competing candidates selecting each kind in both declaration orders
- **History:** 2026-11-01 03:40 AEDT created as failing (Stage 0 draft).
- **History:** 2026-11-01, G6AU continuation approval: D-15 decided; Apply the qualified approved ruling(s) to the expectation and closure test; earlier source observations remain historical. No test result or state change is implied.


### P3-176: Integer versus Boolean: 1 and true stay distinct in identity and admission

- **Source:** dev-docs/VariadicTemplates-DRAFT.md 397. **Rule:** Draft 125-127 (amendment rule 1); D8 (variadic plan 316-322). **Owning phase:** 3. **Closing stage:** 6.
- **Shape:** Arguments[1] vs Arguments[true]; Forward[1] into UsesB[value B:Boolean]; Forward[true] into UsesI[value N:Integer]; scalar UsesB[1]. **Expected:** Distinct instances; each cross admission is E_CONSTANT_OPERAND_TYPE, scalar and forwarded alike; no truthiness. **Pending:** none.
- **Tests:** native/resolver/tests/template_sources.rs::captured_value_admission_matches_scalar_admission_without_reforming (true into Integer, scalar and forwarded); native/values/tests/evaluation.rs::literals_and_arithmetic_are_exact_and_boolean_is_not_integer (evaluator only).
- **State:** unverified. Only Boolean-into-Integer admission asserted (template_sources.rs:454-465). Scratch probe at c46fa30: distinct TermIds; both directions E_CONSTANT_OPERAND_TYPE. Competing Integer and Boolean patterns: typed-unpacking row
- **Closure:** Source test asserting distinct identities and both admission directions
- **History:** 2026-11-01 03:40 AEDT created as unverified (Stage 0 draft).

### P3-177: Canonical string values: equal canonical Text shares one identity, other Text stays distinct

- **Source:** dev-docs/VariadicTemplates-DRAFT.md 397. **Rule:** Draft 153-155; D6 identity (variadic plan 287-289); R1 interning (Rust plan 52-55). **Owning phase:** 3. **Closing stage:** 6.
- **Shape:** Arguments["é"], Arguments["é"], Arguments["é"], Arguments["e"], Arguments["42"] vs Arguments[42]. **Expected:** First three are one instance; "e" differs; Text "42" differs from Integer 42. **Pending:** none.
- **Tests:** native/values/tests/evaluation.rs::strings_normalize_and_reject_prohibited_code_points (evaluator NFC only, no pack identity).
- **State:** unverified. No resolver test of Text identity in packs. Scratch probe at c46fa30: the three spellings share one TermId; "e" and "42" distinct
- **Closure:** Resolver source test of these equalities and inequalities
- **History:** 2026-11-01 03:40 AEDT created as unverified (Stage 0 draft).

### P3-178: Dependent value elements stay pending, then become concrete values when bound

- **Source:** dev-docs/VariadicTemplates-DRAFT.md 397. **Rule:** Draft 93-95, 141-144; D6 (variadic plan 273-278); hold (RustResolver-Phase3-Log.md 277). **Owning phase:** 3. **Closing stage:** 6.
- **Shape:** module Open[value N:Integer] { R = Arguments[N, N + 1, "x"] }; Open.R; Open[1].R vs Arguments[1, 2, "x"]. **Expected:** Open.R is a known-length 3 pack with N and N + 1 pending; Open[1].R is the instance of Arguments[1, 2, "x"]. **Pending:** Elements stay pending, never evaluated, guessed or cached as completed; rechecked when N binds.
- **Tests:** native/resolver/tests/template_sources.rs::pending_pack_expansion_is_retained_for_rechecking_after_binding (pending type expansion, not value elements); native/resolver/tests/template_sources.rs::value_formation_and_defaults_see_the_earlier_fixed_bindings (dependent values in fixed formals).
- **State:** unverified. No dependent value pack element test. Scratch probe at c46fa30: Open.R holds Variable and PendingValue elements; Open[1].R equals the direct TermId
- **Closure:** Source test asserting the pending elements and the bound identity
- **History:** 2026-11-01 03:40 AEDT created as unverified (Stage 0 draft).

### P3-179: Forwarding nonempty and empty packs through direct applications

- **Source:** dev-docs/VariadicTemplates-DRAFT.md 398. **Rule:** D3 direct forwarding (variadic plan 136); draft 216-231. **Owning phase:** 3. **Closing stage:** 6.
- **Shape:** Forward[...Xs] { Result = Tuple[Text, Xs..., Integer, Xs...] }; Count[Tail...] with empty Tail; Outer[].Inner[].Result. **Expected:** Elements forwarded in order with repeats kept; an empty pack forwards zero arguments and selects Count[]. **Pending:** none.
- **Tests:** native/resolver/tests/data/templates/expansions.garns:forward (nonempty, order, concatenation); native/resolver/tests/data/templates/expansions.garns:empty (empty packs); native/resolver/tests/data/templates/peeling.garns:many (empty tail forwarded to Count[]); native/resolver/tests/template_sources.rs::recursive_peeling_with_pack_element_does_not_copy_the_remaining_sequence (count n).
- **State:** passed. expansions.expected:1,3, peeling.expected:2 and template_sources.rs:672-678 asserted in the normal suite
- **Closure:** Already passed; same results in the frozen-ledger run
- **History:** 2026-11-01 03:40 AEDT created as passed (Stage 0 draft).

### P3-180: Forwarding nonempty and empty packs through alias-mediated applications

- **Source:** dev-docs/VariadicTemplates-DRAFT.md 398. **Rule:** D3 (variadic plan 136); draft 216-231, 422-423. **Owning phase:** 3. **Closing stage:** 6.
- **Shape:** alias Fwd[...Xs] = Destination[Xs...]; module ViaAlias[...Xs] { R = Fwd[Xs...] }; Fwd[], Fwd[Integer, Text], ViaAlias[].R, ViaAlias[Integer, Text].R. **Expected:** Each is the instance of Destination[] or Destination[Integer, Text]. **Pending:** An alias application over an unbound pack stays pending (D6).
- **Tests:** native/resolver/tests/data/templates/argument_probes.garns:pack_present (alias PackKey forwarding, inside a guard); native/resolver/tests/probe_sources.rs::captured_probe_arguments_keep_linear_pack_and_default_work (alias Forward inside a guard; work only).
- **State:** unverified. Alias forwarding exercised only inside guards, with no identity assertion. Scratch probe at c46fa30: all four equal the direct TermIds
- **Closure:** Source test outside conditions asserting the four identities
- **History:** 2026-11-01 03:40 AEDT created as unverified (Stage 0 draft).

### P3-181: Pairs example selects for zero, one, two and four pairs

- **Source:** dev-docs/VariadicTemplates-DRAFT.md 399-400. **Rule:** D4, D8; draft 277-298. **Owning phase:** 3. **Closing stage:** 6.
- **Shape:** Draft 280-291 Pairs plus Count = Remaining.Count + 1; Pairs[], one, two and four type/Text pairs; ItemType, ItemLabel, Remaining.ItemType. **Expected:** Counts 0, 1, 2, 4; ItemType Integer, ItemLabel "id", second ItemType Text; recursion ends at Pairs[]. **Pending:** none.
- **Tests:** native/resolver/tests/data/templates/peeling.garns:many (type-only peeling, not Pairs); native/resolver/tests/prototype.rs::pack_peeling_resolves_to_the_empty_specialization (Gate 0 prototype, not production).
- **State:** unverified. No Pairs fixture in tree. Scratch probe at c46fa30: 0, 1, 2, 4; Integer, "id", Text
- **Closure:** Golden or source test of the Pairs program with these results
- **History:** 2026-11-01 03:40 AEDT created as unverified (Stage 0 draft).

### P3-182: Pairs odd-length and wrong-kind inputs have no viable specialization

- **Source:** dev-docs/VariadicTemplates-DRAFT.md 399-400. **Rule:** Draft 297-302, 343-345; D4. **Owning phase:** 3. **Closing stage:** 6.
- **Shape:** Pairs[Integer]; Pairs[Integer, "id", Text].Remaining; Pairs[Integer, 5]; Pairs["id", Integer]. **Expected:** E_NO_SPECIALIZATION at the application, or for the odd tail at Pairs[Rest...] in the selected body; never E_ARGUMENT_KIND on the actuals; no primary body. **Pending:** none.
- **Tests:** native/resolver/tests/prototype.rs::cycles_and_missing_specializations_are_diagnosed (prototype only); native/resolver/tests/data/templates/family_patterns.garns:incompatible (E_NO_SPECIALIZATION for a signature mismatch, not Pairs).
- **State:** unverified. No production test of odd or wrong-kind sequences. Scratch probe at c46fa30: all E_NO_SPECIALIZATION; odd tail positioned in the body (3:170)
- **Closure:** Source test asserting the code and position for the four inputs
- **History:** 2026-11-01 03:40 AEDT created as unverified (Stage 0 draft).
- **History:** 2026-11-01, G6AU continuation approval: D-24 decided; Apply the qualified approved ruling(s) to the expectation and closure test; earlier source observations remain historical. No test result or state change is implied.


### P3-183: Alternative accepting patterns take inputs another Pairs pattern rejects

- **Source:** dev-docs/VariadicTemplates-DRAFT.md 399-400. **Rule:** Draft 299-302, 345. **Owning phase:** 3. **Closing stage:** 6.
- **Shape:** Pairs plus specialize[type T, type U, ...Rest] Pairs[T, U, Rest...]; Pairs[Integer, Text], Pairs[Integer, "id"]; both declaration orders. **Expected:** Integer, Text selects the type-pair candidate; Integer, "id" the label candidate; no error; order-independent. **Pending:** none.
- **Tests:** native/resolver/tests/data/templates/family_patterns.garns:captured_family (module M mismatch soft, family candidate selected); native/resolver/tests/data/templates/family_patterns.garns:captured_application (reverse case).
- **State:** unverified. Alternative acceptance asserted only for module versus family (family_patterns.expected:4-5). Scratch probe at c46fa30: Pairs alternatives select as expected in both orders
- **Closure:** Source test of the Pairs alternative in both declaration orders
- **History:** 2026-11-01 03:40 AEDT created as unverified (Stage 0 draft).
- **History:** 2026-11-01, G6AU continuation approval: D-24 decided; Apply the qualified approved ruling(s) to the expectation and closure test; earlier source observations remain historical. No test result or state change is implied.


### P3-184: Selected-body failure controls: errors inside a selected Pairs body are hard

- **Source:** dev-docs/VariadicTemplates-DRAFT.md 399-400. **Rule:** Section 8 barrier (variadic plan 847-849); draft 347, 350-352. **Owning phase:** 3. **Closing stage:** 6.
- **Shape:** Label candidate adds Bad = Destination[Label] for module Destination[type T]; Pairs[Integer, "id"].Bad with the type-pair candidate present. **Expected:** Hard E_ARGUMENT_KIND at Destination[Label] in the body; no retry of the other candidate or primary. **Pending:** none.
- **Tests:** native/resolver/tests/template_sources.rs::a_selected_body_error_never_falls_back_to_the_primary_body (scalar control); native/resolver/tests/template_sources.rs::expansion_elements_do_not_receive_scalar_auto_application (forwarded family hard in a body); native/resolver/tests/template_sources.rs::captured_value_admission_matches_scalar_admission_without_reforming (forwarded true hard).
- **State:** unverified. Controls cover scalar and forwarding bodies, not a selected Pairs candidate with an alternative. Scratch probe at c46fa30: E_ARGUMENT_KIND 4:139 in both orders
- **Closure:** Source test of the Pairs selected-body failure with the alternative present
- **History:** 2026-11-01 03:40 AEDT created as unverified (Stage 0 draft).
- **History:** 2026-11-01, G6AU continuation approval: D-23 decided; Apply the qualified approved ruling(s) to the expectation and closure test; earlier source observations remain historical. No test result or state change is implied.


### P3-185: Empty full specialization is selected exactly for the empty sequence

- **Source:** dev-docs/VariadicTemplates-DRAFT.md 401-402. **Rule:** D4 (variadic plan 217); draft 296-297. **Owning phase:** 3. **Closing stage:** 6.
- **Shape:** Count[...Xs]; specialize module Count[] { Result = 0 }; [type H, ...Tail] { Result = Count[Tail...].Result + pack_element[0, 1, Tail...] }. **Expected:** Count[] selects the empty specialization; nonempty sequences never do; recursion ends at []. **Pending:** none.
- **Tests:** native/resolver/tests/data/templates/peeling.garns:empty (Count[] selects it); native/resolver/tests/template_sources.rs::recursive_peeling_with_pack_element_does_not_copy_the_remaining_sequence (result n: [] only at the end); native/resolver/tests/data/templates/alias_patterns.garns:family_alias (through a family alias); native/resolver/tests/templates.rs::d4_ordering_has_no_fixed_count_or_declaration_order_tiebreak (kernel [] vs [T, Rest...]).
- **State:** passed. peeling.expected:1, alias_patterns.expected:7 and template_sources.rs:672-678 asserted in the normal suite
- **Closure:** Already passed; same results in the frozen-ledger run
- **History:** 2026-11-01 03:40 AEDT created as passed (Stage 0 draft).

### P3-186: Trailing-pack deduction binds First to the first actual and Rest to the rest, including empty

- **Source:** dev-docs/VariadicTemplates-DRAFT.md 401-402. **Rule:** D4 (variadic plan 179-183); draft 309-311, 315-316. **Owning phase:** 3. **Closing stage:** 6.
- **Shape:** specialize[type First, ...Rest] Split[First, Rest...] { Head = First; Tail = Tuple[Rest...] }; Split[Integer, Text, Boolean], Split[Integer]; [type A, type B, ...Rest] Need2 with Need2[Integer]. **Expected:** Head Integer; Tail Tuple[Text, Boolean]; Split[Integer].Tail Tuple[]; Need2[Integer] E_NO_SPECIALIZATION. **Pending:** none.
- **Tests:** native/resolver/tests/templates.rs::peeling_shared_packs_and_indexing_do_not_scan_or_copy_their_prefixes (kernel tail captures); native/resolver/tests/template_sources.rs::recursive_peeling_with_pack_element_does_not_copy_the_remaining_sequence (tail length via count); native/resolver/tests/data/templates/nested_probes.garns:selected_tail_present (Head and Tail inside a guard); native/resolver/tests/data/templates/family_patterns.garns:applied_pack (nested F[Xs...] deduces two).
- **State:** unverified. No source assertion outside conditions of the First binding or of shorter-sequence exclusion. Scratch probe at c46fa30: Integer, Tuple[Text, Boolean], Tuple[], E_NO_SPECIALIZATION
- **Closure:** Source test asserting Head, Tail, empty Tail and exclusion
- **History:** 2026-11-01 03:40 AEDT created as unverified (Stage 0 draft).

### P3-187: Repeated pack captures must bind equal sequences

- **Source:** dev-docs/VariadicTemplates-DRAFT.md 401-402. **Rule:** D4 (variadic plan 186-188). **Owning phase:** 3. **Closing stage:** 6.
- **Shape:** Same[module X, module Y]; specialize[...A] Same[Tuple[A...], Tuple[A...]]; equal, unequal-element, unequal-length and empty Tuple pairs. **Expected:** Equal and empty select the candidate; unequal elements or lengths fall back to the primary. **Pending:** none.
- **Tests:** native/resolver/tests/templates.rs::several_sequences_and_repeated_tails_deduce_without_leaked_captures (kernel repeated tail equality); native/resolver/tests/template_sources.rs::declared_type_references_preserve_names_while_matching_underlying_types (scalar repeated capture).
- **State:** unverified. Pack repetition only at kernel level (templates.rs:342-349). Scratch probe at c46fa30: same, different, different, same
- **Closure:** Source test of the four cases
- **History:** 2026-11-01 03:40 AEDT created as unverified (Stage 0 draft).

### P3-188: Overlapping patterns order by sequence subsumption; equivalent viable patterns are ambiguous

- **Source:** dev-docs/VariadicTemplates-DRAFT.md 401-402. **Rule:** D4 (variadic plan 200-224); hold (RustResolver-Phase3-Log.md 278). **Owning phase:** 3. **Closing stage:** 6.
- **Shape:** Pack-primary families: [T, Rest...] vs [T, U]; [T, R...] vs [Integer, R...]; [Integer, Rest...] vs [T, U]; [T, Label, Rest...] vs [T, Rest...]; two-sequence rows over module X, module Y. **Expected:** [T, U]; [Integer, R...]; E_SPECIALIZATION_AMBIGUOUS; [T, Label, Rest...]; row 6 Integer-prefixed candidate; row 7 ambiguous. **Pending:** none.
- **Tests:** native/resolver/tests/template_sources.rs::source_specialization_ordering_and_ambiguity_follow_sequence_subsumption (D4 rows 2 and 3); native/resolver/tests/templates.rs::d4_ordering_has_no_fixed_count_or_declaration_order_tiebreak (kernel rows 1-4).
- **State:** unverified. Source covers rows 2-3 only. Scratch probe at c46fa30 matched rows 1, 3, 5, 6, 7 with module X, module Y; the variadic plan's type X, type Y formals (variadic plan 222) give E_SPECIALIZATION_KIND
- **Closure:** Source tests for every D4 row
- **History:** 2026-11-01 03:40 AEDT created as unverified (Stage 0 draft).
- **History:** 2026-11-01, G6AU continuation approval: D-27 decided; Apply the qualified approved ruling(s) to the expectation and closure test; earlier source observations remain historical. No test result or state change is implied.


### P3-189: Genuine duplicate patterns, including sequence patterns, are registration errors

- **Source:** dev-docs/VariadicTemplates-DRAFT.md 401-402. **Rule:** D4 (variadic plan 228-229); R1 (Rust plan 61). **Owning phase:** 3. **Closing stage:** 6.
- **Shape:** Count[...Xs] with [type H, ...Tail] Count[H, Tail...] and [type First, ...Rest] Count[First, Rest...]; same pair with identical guards. **Expected:** E_DUPLICATE_SPECIALIZATION at the second with related notes for both; equal patterns with different guards are not duplicates. **Pending:** none.
- **Tests:** native/resolver/tests/template_sources.rs::unused_specialization_formals_and_equivalent_patterns_are_declaration_errors (scalar list[A]/list[B], two notes); native/resolver/tests/template_sources.rs::duplicate_guard_renaming_uses_pattern_order_instead_of_formal_declaration_order (guards distinguish); native/resolver/tests/templates.rs::duplicate_patterns_are_alpha_normalized_with_capture_equality_preserved (kernel).
- **State:** unverified. No sequence-pattern duplicate test. Scratch probe at c46fa30: E_DUPLICATE_SPECIALIZATION 3:1 with two notes for sequence and guarded pack pairs. False duplicates for typed value candidates: typed-unpacking row
- **Closure:** Source test with sequence-pattern duplicates
- **History:** 2026-11-01 03:40 AEDT created as unverified (Stage 0 draft).

### P3-190: Declaration-order independence of selection and ambiguity

- **Source:** dev-docs/VariadicTemplates-DRAFT.md 401-402. **Rule:** D4 (variadic plan 207-209); draft 307. **Owning phase:** 3. **Closing stage:** 6.
- **Shape:** Each overlapping, alternative and ambiguous candidate set above, declared in both orders. **Expected:** Identical selections, ambiguities and diagnostics in every order. **Pending:** none.
- **Tests:** native/resolver/tests/templates.rs::d4_ordering_has_no_fixed_count_or_declaration_order_tiebreak (kernel, one reversed pair).
- **State:** unverified. Kernel reversal only. Scratch probe at c46fa30: D4 rows and Pairs alternatives identical in both orders. Hard/soft under reordering is P3-001; header formal order affects defaults (default row)
- **Closure:** Source tests running each set in both orders
- **History:** 2026-11-01 03:40 AEDT created as unverified (Stage 0 draft).

### P3-191: Seam: ordering ranks only guard-filtered candidates, by pattern subsumption alone

- **Source:** dev-docs/VariadicTemplates-DRAFT.md 403-404. **Rule:** D4 (variadic plan 207-209); section 8 (variadic plan 850-851). **Owning phase:** 3. **Closing stage:** 3.
- **Shape:** Equal[Integer] from the condition-strength row: guard outcomes computed before Store::rank. **Expected:** Rank sees only guard-true candidates and compares patterns only (E_SPECIALIZATION_AMBIGUOUS); the selection record lists guard outcomes as decision causes. **Pending:** A pending guard keeps the selection pending; never ranked.
- **Tests:** native/resolver/tests/templates.rs::d4_ordering_has_no_fixed_count_or_declaration_order_tiebreak (kernel; rank has no guard input).
- **State:** unverified. Clauses filter before rank (specializations.rs:673-686); rank compares patterns only (matching.rs:379-413); no decision record yet
- **Closure:** Stage 3 selection-record test showing guard decision causes and pattern-only ranking
- **History:** 2026-11-01 03:40 AEDT created as unverified (Stage 0 draft).
- **History:** 2026-11-01, G6AU continuation approval: D-20 decided; Unknown guards that can alter the result keep selection pending. Opposing B/not B guards with B unbound must not establish ambiguity; true/false controls each select uniquely.


### P3-192: Dependent mismatch before or after an independent invalid explicit element stays hard

- **Source:** dev-docs/VariadicTemplates-DRAFT.md 405-406. **Rule:** Draft 192-194, 329-332; hold (RustResolver-Phase3-Log.md 277). **Owning phase:** 3. **Closing stage:** 6.
- **Shape:** F[...Xs] with specialize[value L:Text, ...Rest] F[L, Rest...]; F[5, Unknown], F[Unknown, 5]. **Expected:** E_NAME at Unknown in both orders; never a fallback to the primary. **Pending:** none.
- **Tests:** native/resolver/tests/probe_sources.rs::alias_template_failure_cannot_hide_an_independent_later_argument (later element, inside a guard); native/resolver/tests/template_sources.rs::validity_checks_independent_siblings_after_a_dependent_lookup_failure (operands, both orders, guard).
- **State:** unverified. Unguarded pack-element case absent. Scratch probe at c46fa30: E_NAME at the element (4:28, 5:26) in both orders
- **Closure:** Source test of both orders outside conditions
- **History:** 2026-11-01 03:40 AEDT created as unverified (Stage 0 draft).

### P3-193: Dependent mismatch before or after an independent invalid default stays hard

- **Source:** dev-docs/VariadicTemplates-DRAFT.md 405-406. **Rule:** Draft 329-331; P0-1 rules 1 and 4 principle (RustResolver-Phase0-Log.md 187-188). **Owning phase:** 3. **Closing stage:** 3.
- **Shape:** F[...Xs] with specialize[value L:Text, value J:Integer = Unknown] F[L], and the header order J then L; F[5]; primary G[value N:Integer, type D = Unknown, ...Rest] with G[5]. **Expected:** E_NAME at Unknown for F[5] in both header orders and for G[5]. **Pending:** none.
- **Tests:** native/resolver/tests/template_sources.rs::deduced_arguments_share_admission_and_missing_candidate_defaults_form_in_order (valid candidate defaults only).
- **State:** failing. Scratch probe at c46fa30 (/private/tmp/claude-501/-Volumes-projects-limbo-garns-wz/21c7da24-f4c0-46fc-a29c-eb0ec52aada9/scratchpad/c46/native/resolver/tests/ledger_probe.rs): with L before J, F[5] resolves to the primary and hides Unknown; J before L gives E_NAME 2:30. bind_captures returns Ok(None) on a soft admission code before forming later defaults (specializations.rs:791-803). G[5] gives E_NAME 8:36. Reference behavior unchecked
- **Closure:** Source test: F[5] reports E_NAME at the default in both header orders
- **History:** 2026-11-01 03:40 AEDT created as failing (Stage 0 draft).

### P3-194: No leaked captures, applied definitions or references after candidate rejection

- **Source:** dev-docs/VariadicTemplates-DRAFT.md 407-408. **Rule:** D4 rollback (variadic plan 198); draft 203-204, 311-312; hold (RustResolver-Phase3-Log.md 278). **Owning phase:** 3. **Closing stage:** 3.
- **Shape:** Same[Tuple[Integer], Tuple[Text]] rejecting the repeated-capture candidate; Pairs[Integer, 5] rejecting the label candidate; then accepted queries. **Expected:** Rejected candidates publish no captures, applied definitions, references or cached successes; later results unchanged. **Pending:** Failed or pending work is never cached as success.
- **Tests:** native/resolver/tests/templates.rs::several_sequences_and_repeated_tails_deduce_without_leaked_captures (kernel: mismatch returns no captures); native/resolver/tests/template_sources.rs::resource_and_cycle_failures_do_not_leave_active_frames_or_poison_other_queries (failures do not poison later queries).
- **State:** unverified. No source check after rejection. select_body_uncached stores a captured environment per candidate before its checks (specializations.rs:644-647); only successes are cached (583); speculative visibility awaits D-2
- **Closure:** Stage 3 test showing rejected candidates leave no published state, under the D-2 decision
- **History:** 2026-11-01 03:40 AEDT created as unverified (Stage 0 draft).

### P3-195: Receiver-specific identity: members resolve per receiving instance; equal receivers share identity

- **Source:** dev-docs/VariadicTemplates-DRAFT.md 407-408. **Rule:** Rust plan 168-171; draft 380-383. **Owning phase:** 3. **Closing stage:** 6.
- **Shape:** Fwd[...Xs] { R = Tuple[Xs...] }; Fwd[Integer].R twice, Fwd[Integer, Integer].R; Pairs[Integer, "id"].ItemType vs Pairs[Text, "t"].ItemType. **Expected:** Equal receivers give one identity; different receivers give their own bindings' results, never merged by spelling. **Pending:** none.
- **Tests:** native/resolver/tests/template_sources.rs::nongeneric_nested_modules_keep_the_enclosing_instance_bindings (receiver-specific members, scalar); native/resolver/tests/template_sources.rs::equal_receiver_terms_do_not_share_per_use_substitution_evidence (per-use evidence); native/resolver/tests/templates.rs::instance_identity_includes_creation_surface_and_role_owner (kernel key).
- **State:** unverified. No pack-receiver identity test. Scratch probe at c46fa30: Fwd[Integer].R stable and distinct from Fwd[Integer, Integer].R
- **Closure:** Source test comparing pack receivers' member identities
- **History:** 2026-11-01 03:40 AEDT created as unverified (Stage 0 draft).

### P3-196: Repeated elements are kept in order, never deduplicated

- **Source:** dev-docs/VariadicTemplates-DRAFT.md 407-408. **Rule:** Draft rule 4 (draft 90-92); D6. **Owning phase:** 3. **Closing stage:** 6.
- **Shape:** Forward[Integer, Boolean].Result = Tuple[Text, Xs..., Integer, Xs...]; Count over n Integer elements. **Expected:** Tuple[Text, Integer, Boolean, Integer, Integer, Boolean]; n identical elements count n. **Pending:** none.
- **Tests:** native/resolver/tests/data/templates/expansions.garns:forward (repeats kept in order); native/resolver/tests/template_sources.rs::recursive_peeling_with_pack_element_does_not_copy_the_remaining_sequence (n identical elements give n).
- **State:** passed. expansions.expected:1 and template_sources.rs:672-678 asserted in the normal suite
- **Closure:** Already passed
- **History:** 2026-11-01 03:40 AEDT created as passed (Stage 0 draft).

### P3-197: Shared authored-AST immutability across instantiation, matching and rejection

- **Source:** dev-docs/VariadicTemplates-DRAFT.md 407-408. **Rule:** Section 8 (variadic plan 855); draft 231. **Owning phase:** 3. **Closing stage:** 6.
- **Shape:** Parse a Pairs program once; resolve several instantiations and rejected candidates; compare the CST before and after. **Expected:** CST unchanged; every instance refers to the same authored nodes. **Pending:** none.
- **Tests:** native/resolver/tests/template_sources.rs::alias_queries_keep_authored_references_and_binding_consumes_their_targets (authored references kept; not CST immutability).
- **State:** unverified. No test. The resolver borrows the CST as &'a Value; garns_syntax Node/Value have no interior mutability (native/syntax/src/lib.rs:58-68); specializations.rs:1-2
- **Closure:** Test asserting CST equality before and after resolution and rejection
- **History:** 2026-11-01 03:40 AEDT created as unverified (Stage 0 draft).

### P3-198: Positioned declaration diagnostics for invalid pack and ellipsis use

- **Source:** dev-docs/VariadicTemplates-DRAFT.md 409-410. **Rule:** D2, D3, D4 shape rules; section 3 (variadic plan 557-565). **Owning phase:** 2. **Closing stage:** later. Departs from default: Defaults silent; Rust plan 246 puts declaration-time D2/D3/D4 checks in Phase 2; R2 names no Phase 2 ledger section.
- **Shape:** module F[...Xs, type T]; create Use[Xs] as u; Tuple[Integer...]; Tuple[Box[Xs...]...]; specialize[...A, ...B] C[A..., B...]. **Expected:** E_PACK_POSITION, E_PACK_UNEXPANDED, E_EXPANSION_NOT_PACK, E_PACK_NESTED_EXPANSION, E_PACK_PATTERN at the offending token with a note for the formal. **Pending:** none.
- **Tests:** native/resolver/tests/packs.rs::header_shape_d2 (positions and note); native/resolver/tests/packs.rs::expansion_sites_d3 (E_PACK_UNEXPANDED position and note; others code only); native/resolver/tests/packs.rs::specialization_pattern_shape_d4 (codes only).
- **State:** unverified. Positions asserted only for D2 codes and E_PACK_UNEXPANDED (packs.rs:73-82, 99-101)
- **Closure:** Position and note assertions for E_EXPANSION_NOT_PACK, E_PACK_NESTED_EXPANSION and E_PACK_PATTERN
- **History:** 2026-11-01 03:40 AEDT created as unverified (Stage 0 draft).

### P3-199: Positioned E_ARITY with packs: excess, missing fixed prefix, forwarded excess

- **Source:** dev-docs/VariadicTemplates-DRAFT.md 409-410. **Rule:** D6 arity (variadic plan 279-281); section 3 (variadic plan 567). **Owning phase:** 3. **Closing stage:** 6.
- **Shape:** Box[Integer, Text]; Required[] for Required[type A, ...Rest]; Forward[...Xs] { R = Box[Xs...] } with Forward[Integer, Text]; Box[Xs...] in an open template. **Expected:** Hard E_ARITY at the receiving application's bracket (forwarded: at the expansion site); open template pending unless written actuals already exceed. **Pending:** Unknown-length expansion stays pending until concrete, then rechecked (D6).
- **Tests:** native/resolver/tests/templates.rs::unknown_expansions_remain_pending_but_obvious_excess_arity_is_hard (kernel, no position); native/resolver/tests/probe_sources.rs::written_pack_length_is_independent_of_its_dependent_elements (guard, code only); native/resolver/tests/probe_sources.rs::declared_kind_and_arity_errors_in_application_probes_stay_hard (guard, code only).
- **State:** unverified. No position assertion. Scratch probe at c46fa30: 5:28 and 6:33 at the brackets; forwarded at 2:45 in the body with no related note for the caller (draft 385-386)
- **Closure:** Source test asserting codes and positions for the four shapes
- **History:** 2026-11-01 03:40 AEDT created as unverified (Stage 0 draft).
- **History:** 2026-11-01, G6AU continuation approval: D-16, D-23 decided; Preserve receiver/signature, pack-length and nested-failure causes separately. First-provenance/notes are the final rule; bracket anchors are a temporary Phase 3 limitation under L-022.


### P3-200: Long-pack bounded behavior: linear work and no per-element recursion up to 65,536 elements

- **Source:** dev-docs/VariadicTemplates-DRAFT.md 409-410. **Rule:** R1, R2 (Rust plan 70, 79-85); H4 flat packs (variadic plan 494-495); 5.7 (variadic plan 788-796). **Owning phase:** 3. **Closing stage:** 6.
- **Shape:** Forward[...Xs] { R = Tuple[Xs...]; N = pack_length[Xs...] } with 256, 1,024 and 65,536 Integer actuals at max depth 4,096. **Expected:** Work counters at most 4.5x per 4x; 65,536 captured and forwarded with N = 65536 and no budget diagnostic. **Pending:** none.
- **Tests:** native/syntax/tests/linear.rs::flat_argument_lists_parse_in_linear_time (parse 8,192 to 32,768); native/resolver/tests/templates.rs::binding_expansion_registration_and_instances_have_linear_work_counts (kernel 256/1,024); native/resolver/tests/template_sources.rs::indexing_a_long_elementwise_pattern_forms_only_one_element (source 256/1,024); native/resolver/tests/template_sources.rs::recursive_peeling_with_pack_element_does_not_copy_the_remaining_sequence (source 64/256); native/resolver/tests/probe_sources.rs::causal_selected_peeling_shares_capture_tails_and_keeps_linear_work (guard 256/1,024).
- **State:** unverified. No 65,536-element source capture and forward test. Scratch probe at c46fa30 (debug, depth 4,096): N = 65536 in 0.84 s
- **Closure:** Normal-suite test forwarding 65,536 elements within the depth budget, plus 256/1,024 counter ratios
- **History:** 2026-11-01 03:40 AEDT created as unverified (Stage 0 draft).

### P3-201: Parity across every promised templatable node kind, in the single Rust route

- **Source:** dev-docs/VariadicTemplates-DRAFT.md 411. **Rule:** H5 as amended (Rust plan 37-38; variadic plan 499-506); draft 101-102; hold (RustResolver-Phase3-Log.md 276). **Owning phase:** 3. **Closing stage:** 6.
- **Shape:** Pack formal, capture, expansion and a sequence specialization for modules, worlds, builds, deployments, types, intents, records, traits, values, recipes, profiles, aliases, concepts and family formal headers. **Expected:** Same pack services and results for every kind; an unsupported kind is an acceptance failure, not a skip. **Pending:** none.
- **Tests:** native/resolver/tests/data/templates/expansions.garns:forward (module); native/resolver/tests/data/templates/argument_probes.garns:pack_present (alias template, inside a guard); native/resolver/tests/packs.rs::valid_pack_uses_are_accepted (module and family formal headers); native/resolver/tests/template_sources.rs::family_result_surfaces_bind_the_formals_completed_arguments_including_packs (family formal packs).
- **State:** unverified. No per-kind matrix (RustResolver-Phase3-Log.md 276, 285-286); registration maps 13 written kinds (specializations.rs:112-127). 'Both frontend routes' reads as the one Rust route (Rust plan 37-38); public entry points are Phase 6
- **Closure:** Filed per-kind matrix test with pack cases for every kind
- **History:** 2026-11-01 03:40 AEDT created as unverified (Stage 0 draft).

### P3-202: Type, Integer, Boolean, module elements with competing patterns; order reversal; no second-kind formation (instrumented)

- **Source:** dev-docs/VariadicTemplates-DRAFT.md 415-418. **Rule:** H3; D4 (draft 106-121, 304-307). **Owning phase:** 3. **Closing stage:** 6.
- **Shape:** Pick[...Args]{R=0}; specialize[type T]/[value N:Integer]/[value F:Boolean]/[module M] Pick[x]{R=1/2/3/4}; Pick[Integer], Pick[42], Pick[true], Pick[Mod]; repeat with candidate order reversed. **Expected:** R=1,2,3,4 in both declaration orders; a formation counter on the shared former shows one formation per element and no second-kind attempt after mismatch. **Pending:** none.
- **Tests:** native/resolver/tests/template_sources.rs::deduced_arguments_share_admission_and_missing_candidate_defaults_form_in_order - one Integer-value pattern, Text falls back; no 4-kind competition, no counter; native/resolver/tests/data/templates/family_patterns.garns:captured_family - family vs module patterns only; native/resolver/tests/data/templates/family_patterns.garns:captured_application - module pattern for Store[] only; native/resolver/tests/templates.rs::d4_ordering_has_no_fixed_count_or_declaration_order_tiebreak - kernel, type patterns, reversed order; native/resolver/tests/template_sources.rs::source_specialization_ordering_and_ambiguity_follow_sequence_subsumption - ordering on type patterns only.
- **State:** failing. Scratch repro on a git-archive export of c46fa30 (/private/tmp/claude-501/-Volumes-projects-limbo-garns-wz/21c7da24-f4c0-46fc-a29c-eb0ec52aada9/scratchpad/c46fa30/native/resolver/tests/probe_ledger.rs [b1-*]): value N:Integer + value F:Boolean candidates give E_DUPLICATE_SPECIALIZATION (5:1) on every query, both orders. Pattern key ignores the value constraint (matching.rs:613-616); duplicate at specializations.rs:179-213; registration failure returned on every resolve (specializations.rs:14-37). Type/Integer/module subset gives 1/2/0/4 in both orders. No formation counter (model.rs:181-196); the former is source_binding.rs:654-703.
- **Closure:** Value patterns differing only in declared constraint register separately (or a decision request settles the D4 duplicate rule); formation counter or spy on form_actual/form_actual_use; direct source test named with the row ID asserting the four selections in both orders and one formation per element.
- **History:** 2026-11-01 03:40 AEDT created as failing (Stage 0 draft).

### P3-203: Near-scope value shadows outer type, no outer-type fallback; duplicate declarations and inherited/import ambiguities stay positioned errors

- **Source:** dev-docs/VariadicTemplates-DRAFT.md 419-421. **Rule:** H3 (draft 157-168). **Owning phase:** 3. **Closing stage:** 6. Departs from default: Duplicate and import-collision parts are Phase 2 core (plan 244-245); inherited ambiguity needs Phase 5 inheritance (plan 264; Phase2-Log 50). Kept as one Phase 3 row per source bullet..
- **Shape:** Outer{public type Item=Integer; public module Inner{public alias Item=(5); R=Pick[Item].R}} with type-only and type+Integer-value Pick candidates; Test{type X=Integer; alias X=(1); module Y{}; type Y=Text}; two imports select {X}. **Expected:** Inner.R = Integer-value candidate (primary with type-only candidates), never the outer type; E_DUPLICATE at each second declaration with related note; import collision E_DUPLICATE at the second import. **Pending:** none.
- **Tests:** native/resolver/tests/declarations.rs::diagnostic_provenance_is_linear_in_files - module/module E_DUPLICATE codes only, no positions or mixed kinds; native/resolver/tests/packs.rs::a_nearer_binding_shadows_a_pack - declaration-time pack shadowing, not classification; native/resolver/tests/template_sources.rs::pack_builtin_shadowing_uses_normal_lexical_binding - builtin shadowing, not value over type.
- **State:** unverified. Scratch probe [b2-*] at c46fa30: Inner.R=2 (type+value candidates), 0 (type only); E_DUPLICATE at 1:47 and 1:88; import collision E_DUPLICATE c.garns:2:31. Nearest-scope lookup declarations/mod.rs:112-135; duplicate declarations/mod.rs:183-193; collision declarations/link.rs:147-152. No suite test asserts these; inheritance absent from the core (Phase2-Log 50).
- **Closure:** Direct source test with the row ID asserting the shadowing selections and each E_DUPLICATE code, line, column and related note; inherited-ambiguity case tested once Phase 5 inheritance exists or assigned later by dated operator decision.
- **History:** 2026-11-01 03:40 AEDT created as unverified (Stage 0 draft).
- **History:** 2026-11-01, G6AU continuation approval: D-26 decided; Only the inherited-ambiguity subcase is assigned to Phase 5 L-054. Shadowing, duplicate/import diagnostics and their positions remain this Gate A row.


### P3-204: Transparent aliases preserve type/value/module/family/component categories; Foo[X] yields its selected category, not AST shape

- **Source:** dev-docs/VariadicTemplates-DRAFT.md 422-423. **Rule:** H3 (draft 128-136). **Owning phase:** 3. **Closing stage:** 6.
- **Shape:** Names{alias T=Integer; V=(42); M=Mod; F=Fam; Num[value N:Integer]=N+1; Ty[type T]=T; Mo[module X]=X; type Named=Integer}; create Box as b; alias Cb=b; Pick[each] vs type/Integer-value/module/family/component candidates. **Expected:** T, Ty[Text], Named -> type candidate; V, Num[1] -> Integer-value; M, Mo[Mod] -> module; F -> family; b, Cb -> component. **Pending:** none.
- **Tests:** native/resolver/tests/template_sources.rs::alias_queries_keep_authored_references_and_binding_consumes_their_targets - type/value/family aliases resolve; no pack consumption; native/resolver/tests/template_sources.rs::declared_type_references_preserve_names_while_matching_underlying_types - declared type matches underlying type in a pattern; native/resolver/tests/data/templates/alias_patterns.garns:successor_match - alias-template value in a pattern position, not a captured element; native/resolver/tests/data/templates/alias_patterns.garns:family_alias - family alias keeps ownership.
- **State:** unverified. Scratch probe [b3-aliases], [b3-component] at c46fa30: selections 1,2,4,5,2,1,4,1 and component 6 as expected. Alias and declared results unalias to targets (resolve.rs:337-368, 949-958; Store::category model.rs:591-616). No suite test captures aliases of each category in a pack.
- **Closure:** Direct or golden source test with the row ID covering every category and alias-template result, captured directly and forwarded through Args...
- **History:** 2026-11-01 03:40 AEDT created as unverified (Stage 0 draft).

### P3-205: Unapplied family and its explicit empty application captured together keep distinct bindings, identity, admissible consuming formals

- **Source:** dev-docs/VariadicTemplates-DRAFT.md 424-425. **Rule:** H1; H3; D6 identity (draft 170-182). **Owning phase:** 3. **Closing stage:** 6.
- **Shape:** module Generic[...Items]{}; Pair2[...Args]; specialize[module F[...Xs], module M] Pair2[F, M]; Pair2[Generic, Generic[]], Pair2[Generic[], Generic]; Tuple[Generic, Generic[]]. **Expected:** First selects the candidate; reversed order E_NO_SPECIALIZATION (no auto-apply or reinterpretation); element identities Generic != Generic[]. **Pending:** none.
- **Tests:** native/resolver/tests/template_sources.rs::pack_indexing_preserves_an_unapplied_family_and_its_explicit_empty_application - captured together, identities distinct; no typed consumption; native/resolver/tests/data/templates/family_patterns.garns:captured_family - family formal selected, separate capture; native/resolver/tests/data/templates/family_patterns.garns:captured_application - module formal selected, separate capture; native/resolver/tests/template_sources.rs::expansion_elements_do_not_receive_scalar_auto_application - forwarded family hard E_ARGUMENT_KIND; native/resolver/tests/templates.rs::captured_families_are_never_reformed_or_auto_applied - kernel only.
- **State:** unverified. Scratch probe [b4-family-and-empty] at c46fa30: R=1; reversed E_NO_SPECIALIZATION 5:83; Tuple keeps Generic and Generic[]. Suite asserts together-capture identity only (template_sources.rs:573-585); consumption by formal kind only for separate captures (family_patterns.garns:22-23).
- **Closure:** Direct source test with the row ID capturing both in one pack and consuming each through family and module formals in both orders, asserting identities and selections.
- **History:** 2026-11-01 03:40 AEDT created as unverified (Stage 0 draft).
- **History:** 2026-11-01, G6AU continuation approval: D-24 decided; Apply the qualified approved ruling(s) to the expectation and closure test; earlier source observations remain historical. No test result or state change is implied.


### P3-206: Failing concrete nested application in explicit pack is hard despite outer fallback; dependent one pends, rechecks; barriers, budgets preserved

- **Source:** dev-docs/VariadicTemplates-DRAFT.md 426-429. **Rule:** section 8; D6; R4 (draft 184-204). **Owning phase:** 3. **Closing stage:** 3.
- **Shape:** Only[type T]; specialize Only[Text]; Pick[...Args]{R=0}+[module M]{R=1}; Pick[Only[Boolean]].R; Open[type X]{R=Pick[Only[X]].R}; elements Bad[Integer].Item (body E_NAME), Loop[T].Item cycle, C[N-1] chain at max depth 64. **Expected:** Pick[Only[Boolean]] hard E_NO_SPECIALIZATION at the nested application, no fallback; Open.R pending; Open[Text].R=1; Open[Boolean].R E_NO_SPECIALIZATION; body E_NAME, E_ALIAS_CYCLE, E_ALIAS_LIMIT stay hard; later queries unaffected. **Pending:** Dependent nested application stays pending, never completed or cached as success; rechecked when X is bound.
- **Tests:** native/resolver/tests/template_sources.rs::dependent_applications_defer_selection_until_the_enclosing_formals_are_bound - pend then recheck, not as a pack element; native/resolver/tests/template_sources.rs::pending_pack_expansion_is_retained_for_rechecking_after_binding - pending retained; recheck not asserted; native/resolver/tests/template_sources.rs::a_selected_body_error_never_falls_back_to_the_primary_body - body barrier outside packs; native/resolver/tests/template_sources.rs::resource_and_cycle_failures_do_not_leave_active_frames_or_poison_other_queries - limit/cycle hard outside packs; native/resolver/tests/substitution.rs::only_current_immediate_context_evidence_can_reject_and_bodies_are_barriers - kernel can_reject refuses limit/ambiguity/unsupported.
- **State:** unverified. Scratch probe [b5-*] at c46fa30: Pick[Only[Boolean]] E_NO_SPECIALIZATION 6:41; Open.R a Member term; Open[Text]=1; Open[Boolean] E_NO_SPECIALIZATION; body E_NAME and E_ALIAS_CYCLE hard; C[200] at depth 64 E_ALIAS_LIMIT. Elements form before outer selection (resolve.rs:924-945; source_binding.rs:215-240); shared budget model.rs:619-631. No pack-element suite test.
- **Closure:** Direct source tests with the row ID for each case, plus the Stage 3 decision record showing an argument-formation boundary (not candidate rejection) and no cached success.
- **History:** 2026-11-01 03:40 AEDT created as unverified (Stage 0 draft).

### P3-207: Untyped versus already-typed empty list: no later candidate retroactively assigns a different canonical element identity

- **Source:** dev-docs/VariadicTemplates-DRAFT.md 430-431. **Rule:** D7 (draft 146-150). **Owning phase:** 3. **Closing stage:** 6.
- **Shape:** module Typed[public value V:list[Integer]]; Pick[...Args]{R=0}; specialize[value L:list[Text]] Pick[L]{R=1}; Pick[Typed[[]].V].R; Pick[[]].R; separate program with a list[Integer] candidate. **Expected:** Pick[Typed[[]].V].R=0 (list[Integer] kept, list[Text] nonviable); list[Integer] candidate selects; Pick[[]] E_PACK_ELEMENT_UNTYPED at the [] element. **Pending:** none.
- **Tests:** native/resolver/tests/template_sources.rs::a_pack_capture_cannot_infer_an_empty_list_type_from_a_later_consumer - code only; no position, consumer or typed counterpart; native/resolver/tests/template_sources.rs::an_empty_list_default_gets_its_type_after_the_earlier_type_formal_is_bound - typed empty-list identity, scalar not pack; native/resolver/tests/template_sources.rs::source_constants_use_exact_arithmetic_typed_empty_lists_and_h6_indexing - typed empty list, scalar.
- **State:** unverified. Scratch probe [b6-*] at c46fa30: A=0; Pick[[]] E_PACK_ELEMENT_UNTYPED at element 4:75 (source_binding.rs:277-284); Typed[[]].V=[]. list[Text]+list[Integer] candidates together give E_DUPLICATE_SPECIALIZATION, the same key defect as the 415-418 row.
- **Closure:** Direct source test with the row ID asserting both outcomes and the untyped diagnostic line and column; two-candidate form after the 415-418 key fix.
- **History:** 2026-11-01 03:40 AEDT created as unverified (Stage 0 draft).

### P3-208: Defaults: all three FixedPrefix applications plus the wrong-kind second actual

- **Source:** dev-docs/VariadicTemplates-DRAFT.md 432. **Rule:** D2 (draft 240-254). **Owning phase:** 3. **Closing stage:** 6.
- **Shape:** module FixedPrefix[type A, type B = Integer, ...Rest]{First=A; Second=B; Count=pack_length[Rest...]}; FixedPrefix[Text], [Text, Boolean], [Text, Boolean, "tail"], [Text, "tail"]. **Expected:** B=Integer, Rest=(); B=Boolean, Rest=(); B=Boolean, Rest=("tail"); FixedPrefix[Text, "tail"] hard E_ARGUMENT_KIND for B, "tail" never moved into Rest. **Pending:** none.
- **Tests:** native/resolver/tests/templates.rs::fixed_defaults_use_prior_bindings_and_the_pack_keeps_one_slot - kernel binder, not source; native/resolver/tests/templates.rs::consumption_uses_one_admission_service_for_defaults_and_elements - kernel E_ARGUMENT_KIND; native/resolver/tests/template_sources.rs::value_formation_and_defaults_see_the_earlier_fixed_bindings - source defaults without a pack; native/resolver/tests/data/templates/defaults.garns:dependent_default - default without a pack.
- **State:** unverified. Scratch probe [b7-fixedprefix] at c46fa30: Second Integer/Boolean/Boolean, Count 0/0/1; [Text, "tail"] E_ARGUMENT_KIND at the application '[' 2:356, not the element 2:363 (binding.rs:146-157). No source FixedPrefix test; kernel tests are not source acceptance (R2 271).
- **Closure:** Direct source test with the row ID asserting all bindings, Rest identity and the E_ARGUMENT_KIND line and column, with the position checked against R3 and plan section 3.
- **History:** 2026-11-01 03:40 AEDT created as unverified (Stage 0 draft).
- **History:** 2026-11-01, G6AU continuation approval: D-23 decided; Apply the qualified approved ruling(s) to the expectation and closure test; earlier source observations remain historical. No test result or state change is implied.


### P3-209: Pairs matches zero/two/four elements via one primary pack slot; fixed prefix cannot be omitted or replaced by sequence

- **Source:** dev-docs/VariadicTemplates-DRAFT.md 433-434. **Rule:** D4; D2 (draft 258-298). **Owning phase:** 3. **Closing stage:** 6.
- **Shape:** Draft Pairs (specialize Pairs[]; [type T, value Label:Text, ...Rest] Pairs[T, Label, Rest...]) at 0/2/4/6 elements, odd, wrong-kind; Labeled[type K, ...Rest] with specialize Labeled[] and specialize[...Xs] Labeled[Xs...]. **Expected:** Pairs counts 0/1/2/3, odd and wrong-kind E_NO_SPECIALIZATION; Labeled[] E_SPECIALIZATION_ARITY; Labeled[Xs...] positioned declaration pattern error at Xs... (code not named by plan; E_SPECIALIZATION_ARITY or E_PACK_PATTERN). **Pending:** none.
- **Tests:** native/resolver/tests/data/templates/peeling.garns:many - type-only peeling, no Label:Text pairs; native/resolver/tests/packs.rs::specialization_pattern_shape_d4 - sequence shape errors, no fixed-prefix case; native/resolver/tests/template_sources.rs::source_pack_peeling_does_not_compare_tail_elements - peeling work, not Pairs; native/resolver/tests/prototype.rs::pack_peeling_resolves_to_the_empty_specialization - prototype only.
- **State:** unimplemented. Scratch probe [b8-*] at c46fa30: Pairs 0/1/2/3, Odd/Wrong E_NO_SPECIALIZATION, ItemLabel "id"; Labeled[] E_SPECIALIZATION_ARITY 2:1 (specializations.rs:226-235); Labeled[Xs...] E_CONSTANT_UNSUPPORTED 'unsupported constant expression pack_expansion' 2:34 via specializations.rs:300-310, 340-347 and values/src/evaluate.rs:176-183, failing every query; D4 check declarations/packs.rs:370-385 misses it.
- **Closure:** Defined positioned diagnostic for an expansion in a fixed primary slot (code settled by decision request) replacing E_CONSTANT_UNSUPPORTED; Pairs golden or direct test and direct tests for both prefix cases, named with the row ID.
- **History:** 2026-11-01 03:40 AEDT created as unimplemented (Stage 0 draft).

### P3-210: Same Text element: pattern rejection versus selected-body forwarding rejection outcomes; unsupported intent admission hard, never base scalar

- **Source:** dev-docs/VariadicTemplates-DRAFT.md 435-437. **Rule:** D8; H1; section 8 (draft 336-359). **Owning phase:** 3. **Closing stage:** 3.
- **Shape:** Destination[type T]; Choose[...Args]{R=0}+[type T]{R=1}; Forward[...Args]{R=Destination[Args...]}; Choose["x"].R, Forward["x"].R; Types{intent Small:Integer requires $<=10}; Uses[value N:Types.Small] via Forward[5].R; specialize[value N:Types.Small] Pick[N]. **Expected:** Choose["x"].R=0 (type pattern nonviable); Forward["x"].R hard E_ARGUMENT_KIND in the selected body with capture-site note; intent consumption hard positioned E_CONSTANT_UNSUPPORTED, never soft rejection or base Integer acceptance. **Pending:** none.
- **Tests:** native/resolver/tests/template_sources.rs::deduced_arguments_share_admission_and_missing_candidate_defaults_form_in_order - Text rejected by a value pattern, falls back; native/resolver/tests/template_sources.rs::captured_value_admission_matches_scalar_admission_without_reforming - forwarded Boolean hard; different element; native/resolver/tests/template_sources.rs::module_surface_admission_checks_public_members_and_family_signatures - forwarded module constraint E_CONSTRAINT; native/resolver/tests/substitution.rs::only_current_immediate_context_evidence_can_reject_and_bodies_are_barriers - kernel: E_CONSTANT_UNSUPPORTED never soft.
- **State:** unverified. Scratch probe [b9-*] at c46fa30: Choose["x"]=0; Forward["x"] E_ARGUMENT_KIND 4:55 (body bracket); intent scalar/forwarded/candidate E_CONSTANT_UNSUPPORTED 6:36, 3:48, 6:93 (binding.rs:197-219; kept hard by bind_captures specializations.rs:791-805). No suite test; capture-site note unchecked; scalar Uses[5] parity with Python unverified.
- **Closure:** Direct source tests with the row ID for the same Text element (fallback vs hard, positions, note) and intent consumption (hard E_CONSTANT_UNSUPPORTED), with the Stage 3 record showing pattern-stage rejection versus the body boundary.
- **History:** 2026-11-01 03:40 AEDT created as unverified (Stage 0 draft).
- **History:** 2026-11-01, G6AU continuation approval: D-22, D-24, D-25 decided; Concrete Text forwarding remains hard; a transparent member alias may reject a genuinely dependent enclosing probe, without retrying the inner selection. Nominal intent mismatch is E_CONSTRAINT and a constrained candidate can be nonviable. Keep genuinely unsupported checks hard.


### P3-211: Audit the complete scalar-versus-captured admission matrix across every admission check.

- **Source:** dev-docs/RustResolver-Phase3-Log.md 275. **Rule:** D8; H1. **Owning phase:** 3. **Closing stage:** 6.
- **Shape:** module Uses[value N:Integer] / [module M] / [module F[type T]] / [module D:I.Surface]; module Forward[...Xs] { public alias R = Uses[Xs...] }; compare Uses[a] with Forward[a].R. **Expected:** Same code and message for scalar and captured element on kind, type, constraint, family-signature, component and projection checks; only the H1 bare-family case differs (E_ARGUMENT_KIND).. **Pending:** dependent element: same check deferred until bound.
- **Tests:** native/resolver/tests/templates.rs::consumption_uses_one_admission_service_for_defaults_and_elements - kernel shared admission only; native/resolver/tests/template_sources.rs::captured_value_admission_matches_scalar_admission_without_reforming - value type only; native/resolver/tests/template_sources.rs::expansion_elements_do_not_receive_scalar_auto_application - H1 divergence; native/resolver/tests/template_sources.rs::module_surface_admission_checks_public_members_and_family_signatures - captured E_CONSTRAINT; native/resolver/tests/data/templates/family_patterns.garns:captured_family, captured_application - deduction kind.
- **State:** unverified. Only value type, kind and surface E_CONSTRAINT are compared (template_sources.rs:454-466, 101-121); no filed matrix; family signature, intent, component and projection not compared scalar versus captured.
- **Closure:** Filed matrix with one direct scalar-versus-captured test per check, cited by row ID, passing in the normal suite.
- **History:** 2026-11-01 03:40 AEDT created as unverified (Stage 0 draft).
- **History:** 2026-11-01, G6AU continuation approval: D-26 decided; Only component/projection service cells are assigned to Phase 5 L-052. Kind, type, nominal intent, family-signature and supported structural comparisons remain Gate A.


### P3-212: H1 kind-mismatch diagnostic names the actual family, suggests its empty application, notes the capture site.

- **Source:** dev-docs/RustResolver-Phase3-Log.md 275. **Rule:** H1. **Owning phase:** 3. **Closing stage:** 6.
- **Shape:** module Store[type T = Integer] {} module Uses[module M] {} module Forward[...Xs] { public alias R = Uses[Xs...] } module Test { public alias Bad = Forward[Store].R }. **Expected:** Hard E_ARGUMENT_KIND at the forwarding site; message names Store and suggests Store[]; related note at the Store element of Forward[Store].. **Pending:** none.
- **Tests:** native/resolver/tests/templates.rs::captured_families_are_never_reformed_or_auto_applied - asserts the generic F[] substring only; native/resolver/tests/template_sources.rs::expansion_elements_do_not_receive_scalar_auto_application - same generic substring.
- **State:** unimplemented. Hint is fixed text with placeholder F[] and no family name (binding.rs:148-149); Failure carries no notes (model.rs:200-204); resolution diagnostics start with empty related (resolve.rs:184).
- **Closure:** Direct test asserting the family name, the Store[] suggestion and the capture-site note position, passing.
- **History:** 2026-11-01 03:40 AEDT created as unimplemented (Stage 0 draft).
- **History:** 2026-11-01, G6AU continuation approval: D-23, D-25 decided; Concrete forwarding has the required hard diagnostic; aliases remain transparent under a genuinely dependent enclosing probe. Retain capture/formal/forwarding origins for L-022's shared final presentation.


### P3-213: Binding errors certain from declared kinds or arity are reported at the declaration, without any use.

- **Source:** dev-docs/RustResolver-Phase3-Log.md 275. **Rule:** D6; P0-1 rule 1. **Owning phase:** 3. **Closing stage:** 6.
- **Shape:** module Pair[type K, type V] {} module F[...Xs] { public alias R = Pair[Integer, Integer, Text, Xs...] } with no create or use of F. **Expected:** Hard E_ARITY at the Pair application (variadic plan D6 279-281) with no create or use; likewise certain E_ARGUMENT_KIND.. **Pending:** arity that depends on the pack stays pending until bound.
- **Tests:** native/resolver/tests/templates.rs::unknown_expansions_remain_pending_but_obvious_excess_arity_is_hard - kernel bind only, needs a binding call.
- **State:** unimplemented. Resolution is query-driven (resolve.rs:215-223); registration checks only specialization headers (specializations.rs:139-214); kernel E_ARITY (binding.rs:250-254) runs only when a query binds the application.
- **Closure:** Direct no-use source test reports the positioned hard diagnostic, passing.
- **History:** 2026-11-01 03:40 AEDT created as unimplemented (Stage 0 draft).

### P3-214: Form union and optional type expressions as type entities in template-argument positions.

- **Source:** dev-docs/RustResolver-Phase3-Log.md 276. **Rule:** H3. **Owning phase:** 3. **Closing stage:** 6.
- **Shape:** module Box[type T] {} module F[type X] { public alias A = Box[optional[X]]; public alias B = Box[Integer / Text]; public alias C = Box[optional X] }. **Expected:** Type entities (H3 row 1, resolve_type for argument); F[Integer].A, B and C resolve with the reference type_expression identities.. **Pending:** dependent X keeps the expression pending until bound.
- **Tests:** none yet.
- **State:** unimplemented. Non-reference syntax goes to constant evaluation (resolve.rs:271-273) and fails as unsupported (native/values/src/evaluate.rs:176-183); probe path E_CONSTANT_UNSUPPORTED (reference_uses.rs:299-310).
- **Closure:** Direct tests per H3 row-1 form, scalar and pack element, ordinary and probe paths, passing; the query 1780 row passes.
- **History:** 2026-11-01 03:40 AEDT created as unimplemented (Stage 0 draft).

### P3-215: Runtime call, runtime list and catalogue indexing in a pack element give defined positioned diagnostics.

- **Source:** dev-docs/RustResolver-Phase3-Log.md 276. **Rule:** H3; section 3. **Owning phase:** 3. **Closing stage:** 6.
- **Shape:** module Tuple[...Xs] {} module F[module M] { public alias A = Tuple[M.compute()]; public alias B = Tuple[M.rows[0]] } with rows a runtime list or catalogue. **Expected:** E_PACK_ELEMENT_RUNTIME positioned at the element (H3 454, 466-468), also for a non-constant index on a constant list.. **Pending:** pending receiver stays pending and is classified after binding (H3 469-470).
- **Tests:** none yet.
- **State:** unimplemented. E_PACK_ELEMENT_RUNTIME is constructed nowhere at c46fa30 (git grep); call steps give E_TYPE_FORM (indexing.rs:65-72); non-template receivers E_TYPE_FORM (resolve.rs:916-921); probes E_CONSTANT_UNSUPPORTED (reference_uses.rs:338-348).
- **Closure:** Direct tests per H3 runtime row asserting code and position, with the scalar route unchanged under R3.
- **History:** 2026-11-01 03:40 AEDT created as unimplemented (Stage 0 draft).
- **History:** 2026-11-01, G6AU continuation approval: D-16 decided; Apply the qualified approved ruling(s) to the expectation and closure test; earlier source observations remain historical. No test result or state change is implied.


### P3-216: Filed per-templatable-kind matrix instead of assuming the category mapping proves H5.

- **Source:** dev-docs/RustResolver-Phase3-Log.md 276. **Rule:** H5. **Owning phase:** 3. **Closing stage:** 6.
- **Shape:** world, build, deployment, intent, record, trait, recipe, profile, alias, concept and module-family headers with [...Xs], expanded at reference, create, inherits, alias target, field type, guard and pattern sites. **Expected:** Each kind binds, expands and indexes packs through the shared owners; an unsupported route is an acceptance failure, not a skip.. **Pending:** create and inherits sites need Phase 5 composition: blocked rows or a dated decision.
- **Tests:** native/resolver/tests/template_sources.rs::concepts_evaluate_specializations_defaults_and_recursive_value_arguments - concept templates; native/resolver/tests/probe_sources.rs::declared_value_types_stay_independent_of_the_supplied_payload - the only record template; native/resolver/tests/data/templates/alias_patterns.garns:wrapped - type alias template.
- **State:** unverified. Only the category mapping (resolve.rs:71-99); resolver tests contain no world, build, deployment, intent, trait, recipe or profile template.
- **Closure:** Filed matrix row per kind and site, each citing a passing source test or a named-service block.
- **History:** 2026-11-01 03:40 AEDT created as unverified (Stage 0 draft).

### P3-217: General pending-to-concrete rechecking of applications, expansions and indices.

- **Source:** dev-docs/RustResolver-Phase3-Log.md 277. **Rule:** D3. **Owning phase:** 3. **Closing stage:** 6.
- **Shape:** module Outer[...Ks] { public module Inner[...Vs] { public alias R = Tuple[Pair[Ks, Vs]...] } }; query Outer.Inner.R, then Outer[A].Inner[B, C].R and Outer[A, B].Inner[C, D].R. **Expected:** Open query pending, never empty; equal lengths give Tuple of Pairs; unequal give hard E_PACK_LENGTH_MISMATCH at the expansion.. **Pending:** pending length or receiver retained; rechecked on binding.
- **Tests:** native/resolver/tests/template_sources.rs::pending_pack_expansion_is_retained_for_rechecking_after_binding - asserts the pending term only; native/resolver/tests/template_sources.rs::dependent_applications_defer_selection_until_the_enclosing_formals_are_bound - selection recheck; native/resolver/tests/templates.rs::forwarding_zip_elementwise_and_indexing_preserve_element_identity - kernel pending and mismatch.
- **State:** unverified. No source test binds a retained pending expansion or index and asserts the concrete result and the hard mismatch (template_sources.rs:705-717 checks only the pending term).
- **Closure:** Direct source tests per form (direct, elementwise, zipped, concatenated, indexed): pending, concrete success, concrete mismatch; passing.
- **History:** 2026-11-01 03:40 AEDT created as unverified (Stage 0 draft).

### P3-218: Partial binding and recovery when another expansion or prefix-dependent operand fails.

- **Source:** dev-docs/RustResolver-Phase3-Log.md 277. **Rule:** D3; draft 329-331, 405-406. **Owning phase:** 3. **Closing stage:** 6.
- **Shape:** module F[...Xs]; specialize[module H, value M:Integer = Unknown] module F[H] {}; F[Integer] (H mismatch depends on the call, Unknown is independent). **Expected:** Hard E_NAME at Unknown; the dependent kind mismatch does not hide the independent invalid default slot.. **Pending:** defaults and constraints after an incomplete prefix rechecked when the prefix completes.
- **Tests:** native/resolver/tests/probe_sources.rs::alias_template_failure_cannot_hide_an_independent_later_argument - scalar siblings in probes only; native/resolver/tests/template_sources.rs::validity_checks_independent_siblings_after_a_dependent_lookup_failure - operand siblings in probes.
- **State:** unimplemented. bind_captures returns at the first rejected capture before later defaults form (specializations.rs:791-803); causal recovery skips incomplete-prefix defaults and prefix-dependent constraints (source_binding.rs:469-471, 522-529).
- **Closure:** Direct tests for a failed expansion or capture plus an independent sibling or default, and for prefix-dependent default and constraint, passing.
- **History:** 2026-11-01 03:40 AEDT created as unimplemented (Stage 0 draft).
- **History:** 2026-11-01, G6AU continuation approval: D-24 decided; Apply the qualified approved ruling(s) to the expectation and closure test; earlier source observations remain historical. No test result or state change is implied.


### P3-219: Explicit coverage of every required pending receiver and default combination.

- **Source:** dev-docs/RustResolver-Phase3-Log.md 277. **Rule:** D3; D2. **Owning phase:** 3. **Closing stage:** 6.
- **Shape:** module F[module M, ...Args] { public alias A = M.Items[Args...]; public alias B = M.Make[] }; module G[type T, type U = T, ...Xs] {} applied with a pending Xs. **Expected:** Each stays pending, never guessed or treated as empty, then resolves or fails exactly as the concrete form after binding (5.2; H3 469-470).. **Pending:** pending receiver or default retained with syntax and environment; rechecked on binding.
- **Tests:** native/resolver/tests/template_sources.rs::dependent_applications_defer_selection_until_the_enclosing_formals_are_bound - pending receiver selection; native/resolver/tests/template_sources.rs::an_empty_list_default_gets_its_type_after_the_earlier_type_formal_is_bound - default after prefix.
- **State:** unverified. No enumerated combination list; pending receiver with expansion, F[] on a pending receiver and defaults before a pending pack have no test (template_sources.rs:773-790 covers selection only).
- **Closure:** Filed combination list, each entry with a passing direct or golden test.
- **History:** 2026-11-01 03:40 AEDT created as unverified (Stage 0 draft).

### P3-220: Complete declaration-time P0-1 rules, including errors in programs with no create or use.

- **Source:** dev-docs/RustResolver-Phase3-Log.md 278. **Rule:** P0-1 rules 1, 3, 4, 5. **Owning phase:** 3. **Closing stage:** 6.
- **Shape:** module Target[type T] {} module C[module M] {} specialize[module M] module C[M] requires supports(Target[M]) {}; type X = Y; type Y = X; no create or use. **Expected:** Hard at the declaration: E_ARGUMENT_KIND or E_ARITY (rule 1), E_DUPLICATE (rule 3), E_UNBOUND_SPECIALIZATION_PARAMETER (rule 4), E_ALIAS_CYCLE (rule 5).. **Pending:** none.
- **Tests:** native/resolver/tests/template_sources.rs::unused_specialization_formals_and_equivalent_patterns_are_declaration_errors - rule 4 without use, position unasserted; native/resolver/tests/probe_sources.rs::declared_kind_and_arity_errors_in_application_probes_stay_hard - rule 1 only on use; native/resolver/tests/template_sources.rs::resource_and_cycle_failures_do_not_leave_active_frames_or_poison_other_queries - cycle only on use.
- **State:** unimplemented. Registration checks patterns, rule 4 and duplicates only (specializations.rs:139-214); rule 1 probes and type cycles fire only on resolution (resolve.rs:239); rule 3 only at selection (specializations.rs:699-714).
- **Closure:** Direct no-use source test per rule asserting code and declaration position, passing.
- **History:** 2026-11-01 03:40 AEDT created as unimplemented (Stage 0 draft).
- **History:** 2026-11-01, G6AU continuation approval: D-26 decided; Rules 1, 4 and 5 retain their applicable declaration/no-use checks. Rule 3 checks duplicate declarations when that body is selected; do not reject never-selected bodies solely for this rule.


### P3-221: Audit the seven D4 worked ordering rows, each as a test.

- **Source:** dev-docs/RustResolver-Phase3-Log.md 278. **Rule:** D4. **Owning phase:** 3. **Closing stage:** 6.
- **Shape:** module F[...Xs] and module F[type X, type Y] with the candidate pairs and actuals of variadic plan 212-220, including [T, Label, Rest...] and the two-sequence Tuple rows. **Expected:** Rows 1, 2, 4, 5 and 6 select the stated candidate; rows 3 and 7 give E_SPECIALIZATION_AMBIGUOUS; no declaration-order tiebreak.. **Pending:** none.
- **Tests:** native/resolver/tests/templates.rs::d4_ordering_has_no_fixed_count_or_declaration_order_tiebreak - kernel rows 1-4; native/resolver/tests/template_sources.rs::source_specialization_ordering_and_ambiguity_follow_sequence_subsumption - source rows 2-3.
- **State:** unverified. Rows 5-7 absent; rows 1 and 4 kernel-only (templates.rs:368-387); second review P2-3 (ConvergenceReview-20261101.md:459-463).
- **Closure:** One golden or direct source case per row, cited by row ID, passing.
- **History:** 2026-11-01 03:40 AEDT created as unverified (Stage 0 draft).

### P3-222: Several specialization packs bind empty, one and many elements independently.

- **Source:** dev-docs/RustResolver-Phase3-Log.md 278. **Rule:** D4. **Owning phase:** 3. **Closing stage:** 6.
- **Shape:** module F[type X, type Y]; specialize[...A, ...B] module F[Tuple[A...], Tuple[B...]] {}; F[Tuple[], Tuple[Integer, Text]] and the other length combinations. **Expected:** A and B bind their own sequences for each empty/one/many combination; neither binding depends on the other's length.. **Pending:** none.
- **Tests:** native/resolver/tests/templates.rs::several_sequences_and_repeated_tails_deduce_without_leaked_captures - one-element kernel case; native/resolver/tests/packs.rs::valid_pack_uses_are_accepted - declaration shape only.
- **State:** unverified. Only one-element sequences are deduced (templates.rs:322-350); no source case with empty or many elements per pack.
- **Closure:** Source test over empty/one/many for each pack independently, passing.
- **History:** 2026-11-01 03:40 AEDT created as unverified (Stage 0 draft).

### P3-223: Complete template-only speculative-state invariants for rejected candidates.

- **Source:** dev-docs/RustResolver-Phase3-Log.md 278. **Rule:** D4 (198); section 8. **Owning phase:** 3. **Closing stage:** 3.
- **Shape:** Two candidates; the first captures H and forms a default, then fails admission; the second is selected; repeat warm, then query an unrelated alias. **Expected:** Same selection and results cold and warm; no leaked captures or active frames; failed work never cached as success (Stage 3 closure cases 6-7).. **Pending:** related to D-2 (speculative visibility of decision records).
- **Tests:** native/resolver/tests/templates.rs::several_sequences_and_repeated_tails_deduce_without_leaked_captures - kernel match rollback; native/resolver/tests/template_sources.rs::resource_and_cycle_failures_do_not_leave_active_frames_or_poison_other_queries - frames after failure; native/resolver/tests/probe_sources.rs::alias_probe_cycles_are_hard_and_leave_no_active_boundary - boundary cleanup.
- **State:** unverified. No enumerated invariant list; Session.queries keeps successful sub-results of rejected candidates (resolve.rs:243-252) with no test of outcome independence.
- **Closure:** Filed invariant list with a direct cold and warm test per invariant, passing.
- **History:** 2026-11-01 03:40 AEDT created as unverified (Stage 0 draft).

### P3-224: File every H2 worked satisfies row as a test.

- **Source:** dev-docs/RustResolver-Phase3-Log.md 279. **Rule:** H2. **Owning phase:** 3. **Closing stage:** 6.
- **Shape:** module Takes[module M[sig]] {} with Box, Tuple, Opt, Pair, Head and W[module G[...]] per variadic plan 429-443. **Expected:** satisfies, or E_FAMILY_SIGNATURE at the argument, exactly as each of the thirteen rows states.. **Pending:** none.
- **Tests:** native/resolver/tests/templates.rs::family_matching_handles_pack_positions_defaults_and_reversed_nested_signatures - kernel subset; native/resolver/tests/data/templates/family_patterns.garns:fixed, variadic, incompatible - signature ordering; native/resolver/tests/template_sources.rs::module_surface_admission_checks_public_members_and_family_signatures - surface E_FAMILY_SIGNATURE.
- **State:** unverified. Kernel subset only (templates.rs:198-250); no source case per row and no positions (second review P2-3, ConvergenceReview-20261101.md:459-463).
- **Closure:** One golden or direct source case per row, passing.
- **History:** 2026-11-01 03:40 AEDT created as unverified (Stage 0 draft).

### P3-225: H2 completion with a pending expansion waits for the length, then completes against the formal.

- **Source:** dev-docs/RustResolver-Phase3-Log.md 279. **Rule:** H2. **Owning phase:** 3. **Closing stage:** 6.
- **Shape:** module Pair[type T, type U = Integer] {} module C[module M[type T, type U = Text], ...Xs] { public alias R = M[Xs...] }; open C.R, C[Pair, Boolean].R, C[Pair, A, B, D].R. **Expected:** Open query pending; C[Pair, Boolean].R is Pair[Boolean, Text]; three elements give E_ARITY against the formal's signature.. **Pending:** completion and length check deferred until the length is concrete.
- **Tests:** none yet.
- **State:** unverified. Pending completion returns PendingApplication (resolve.rs:997-1004) but no test covers it or the recheck.
- **Closure:** Direct tests for pending then concrete completion and for E_ARITY, passing.
- **History:** 2026-11-01 03:40 AEDT created as unverified (Stage 0 draft).

### P3-226: Close the causal admission and result-contract seams needed by Phase 3 selection consumers.

- **Source:** dev-docs/RustResolver-Phase3-Log.md 279. **Rule:** H2; section 8. **Owning phase:** 3. **Closing stage:** 3.
- **Shape:** selected candidate with a constrained or structural formal (module D:Iface.Surface) or a family result contract, reached inside requires supports(Sel[X].Key). **Expected:** Selection record carries each admission decision and its cause; result contracts carry structural evidence; these seams no longer report E_CONSTANT_UNSUPPORTED.. **Pending:** pending admission recorded as a deferred obligation.
- **Tests:** none yet.
- **State:** unimplemented. E_CONSTANT_UNSUPPORTED at capture_uses.rs:87, 172, 211, 316; result-surface failures take closed evidence in the causal path (family_uses.rs:56-60, 186-189).
- **Closure:** Stage 3 slice 3 admission rows pass with these seams removed and no new seam without a table row.
- **History:** 2026-11-01 03:40 AEDT created as unimplemented (Stage 0 draft).
- **History:** 2026-11-01, G6AU continuation approval: D-14 decided; Apply the qualified approved ruling(s) to the expectation and closure test; earlier source observations remain historical. No test result or state change is implied.


### P3-227: Distinguish later ownership and policy contract semantics from the Phase 3 template contract.

- **Source:** dev-docs/RustResolver-Phase3-Log.md 279. **Rule:** H2; section 8. **Owning phase:** 3. **Closing stage:** 6.
- **Shape:** family-formal contracts with callable, collection, target/role, inherited and policy-signature requirements. **Expected:** Filed list separating Phase 3 checks (satisfies, completion, result surface, structural) from Phase 5 services; each later contract fails with a positioned E_CONSTANT_UNSUPPORTED, never passes.. **Pending:** none.
- **Tests:** none yet.
- **State:** unverified. Fail-closed paths exist (admission.rs:140-145, 239-246, 255-260) but no filed separation and no test (Phase4-Log.md:23-24).
- **Closure:** Filed list plus a direct test per later contract asserting the explicit failure.
- **History:** 2026-11-01 03:40 AEDT created as unverified (Stage 0 draft).

### P3-228: Complete the D5 cross-form result, diagnostic and pending matrix.

- **Source:** dev-docs/RustResolver-Phase3-Log.md 280. **Rule:** D5. **Owning phase:** 3. **Closing stage:** 6.
- **Shape:** module Index[...Args] { public alias A = Args...[I]; public alias B = pack_element[I, Args...] } for I first, last, far, negative, Text and pending. **Expected:** Identical result identity, code, position class and pending state for both forms in every index case (D5 247-251).. **Pending:** pending index or pack stays pending in both forms.
- **Tests:** native/resolver/tests/template_sources.rs::source_pack_indexing_builtins_and_elementwise_indexing_share_identities - mixed forms, different indices; native/resolver/tests/template_sources.rs::pack_index_errors_and_pending_lengths_are_positioned - errors; pending only for ...[0]; native/resolver/tests/template_sources.rs::pack_indexing_preserves_an_unapplied_family_and_its_explicit_empty_application - family identity; native/resolver/tests/templates.rs::forwarding_zip_elementwise_and_indexing_preserve_element_identity - kernel only.
- **State:** unverified. No same-index pairwise comparison; pending pack_element not asserted (template_sources.rs:588-603).
- **Closure:** Matrix test comparing both forms per case, passing.
- **History:** 2026-11-01 03:40 AEDT created as unverified (Stage 0 draft).

### P3-229: All Phase 3 D5 pending rechecks and immediate-substitution cases.

- **Source:** dev-docs/RustResolver-Phase3-Log.md 280. **Rule:** D5. **Owning phase:** 3. **Closing stage:** 6.
- **Shape:** module Index[...Args] { public alias A = Args...[2] }: Index[Integer].A explicit, Index.A open, and the same index reached through a candidate's immediate substitution. **Expected:** Explicit: hard E_PACK_INDEX at the index; pending stays pending then resolves on binding; immediate substitution: candidate nonviable under the causal rule (D5 254-259).. **Pending:** pending index or pack rechecked when concrete.
- **Tests:** native/resolver/tests/template_sources.rs::pack_index_errors_and_pending_lengths_are_positioned - explicit hard and pending term.
- **State:** unverified. No recheck after binding; immediate-substitution cases exist only inside guards (nested_probes.garns:113-116), which are Phase 4 contexts.
- **Closure:** Direct tests for explicit hard, pending then concrete, and the immediate-context seam case, passing.
- **History:** 2026-11-01 03:40 AEDT created as unverified (Stage 0 draft).

### P3-230: Pending use-pack recipes for causal expansions, family completion, indices and builtins (Phase 3 seam).

- **Source:** dev-docs/RustResolver-Phase3-Log.md 281. **Rule:** D6. **Owning phase:** 3. **Closing stage:** 3.
- **Shape:** module Open[...Ys] { public alias R = Tuple[Box[Ys]...] } reached in a causal context before Ys binds. **Expected:** Pending use packs kept symbolically with shared slices, then rechecked when concrete; no E_CONSTANT_UNSUPPORTED.. **Pending:** deferred obligation with its semantic inputs in the decision record.
- **Tests:** none yet.
- **State:** unimplemented. E_CONSTANT_UNSUPPORTED at expansion_uses.rs:97, family_uses.rs:80, pack_index_uses.rs:69, pack_builtin_uses.rs:150, argument_uses.rs:241.
- **Closure:** Stage 3 closure case 5 rows pass with these seams removed and no flattened tails.
- **History:** 2026-11-01 03:40 AEDT created as unimplemented (Stage 0 draft).

### P3-231: Exact capture notes: pack diagnostics identify the element, its formal and its origin.

- **Source:** dev-docs/RustResolver-Phase3-Log.md 281. **Rule:** section 3; H1. **Owning phase:** 3. **Closing stage:** 6.
- **Shape:** module Forward[...Xs] { public alias R = Pair[Xs...] }; Forward[Integer].R (arity) and Forward[Store].R (kind). **Expected:** Positioned at the offending element with related notes for the formal and the capture site (variadic plan 559-560; draft 385-386).. **Pending:** none.
- **Tests:** native/resolver/tests/substitution.rs::distinct_capture_sites_share_semantic_terms_and_pack_tails_keep_their_use_sites - internal use sites, not diagnostics; native/resolver/tests/packs.rs::expansion_sites_d3 - declaration-time notes only.
- **State:** unimplemented. Resolution diagnostics carry no notes: Failure has none (model.rs:200-204) and related starts empty (resolve.rs:184).
- **Closure:** Direct tests asserting note positions for each pack diagnostic, passing.
- **History:** 2026-11-01 03:40 AEDT created as unimplemented (Stage 0 draft).

### P3-232: Type and constraint admission coverage for consumed elements, including intent rules and E_CONSTRAINT.

- **Source:** dev-docs/RustResolver-Phase3-Log.md 281. **Rule:** D8. **Owning phase:** 3. **Closing stage:** 6.
- **Shape:** module Uses[value N:Port] with Port a nominal intent over Integer; module Forward[...Xs] { public alias R = Uses[Xs...] }; Uses[5], Forward[5].R, Forward[true].R. **Expected:** Success, E_CONSTRAINT or hard E_CONSTANT_UNSUPPORTED, identical for scalar and captured (variadic plan 784-785).. **Pending:** dependent constraint deferred until bound.
- **Tests:** native/resolver/tests/template_sources.rs::captured_value_admission_matches_scalar_admission_without_reforming - value type; native/resolver/tests/template_sources.rs::module_surface_admission_checks_public_members_and_family_signatures - captured E_CONSTRAINT; native/resolver/tests/template_sources.rs::surface_formals_bind_in_order_and_selected_values_keep_their_identity - scalar E_CONSTRAINT.
- **State:** unverified. No intent-constrained test; non-equivalent value constraints fail closed (binding.rs:204-218).
- **Closure:** Direct tests for success, E_CONSTRAINT and unsupported, scalar and captured, passing.
- **History:** 2026-11-01 03:40 AEDT created as unverified (Stage 0 draft).
- **History:** 2026-11-01, G6AU continuation approval: D-22 decided; The nominal-intent example has the definite E_CONSTRAINT outcome for the base constant; test unsupported with a separate genuinely unsupported check, not a three-way allowed outcome.


### P3-233: Selected-component admission check on consumed pack elements.

- **Source:** dev-docs/RustResolver-Phase3-Log.md 281. **Rule:** D8. **Owning phase:** 3. **Closing stage:** 6.
- **Shape:** component-kinded formal receiving an element forwarded through Forward[...Xs]. **Expected:** Same selected-component outcome as scalar consumption (D8 316-319).. **Pending:** none.
- **Tests:** none yet.
- **State:** blocked. Needs the Phase 5 component and creation services; only the category mapping exists (resolve.rs:90, 120).
- **Closure:** Passing scalar and captured test after the Phase 5 service, or a dated operator decision assigning the row to Phase 5.
- **History:** 2026-11-01 03:40 AEDT created as blocked (Stage 0 draft).

### P3-234: D8 fail-closed: an unsupported receiving constraint gives a positioned hard E_CONSTANT_UNSUPPORTED.

- **Source:** dev-docs/RustResolver-Phase3-Log.md 281. **Rule:** D8. **Owning phase:** 3. **Closing stage:** 6.
- **Shape:** module Uses[value N:Pred] with a constraint the constant-type service cannot check; Uses[1] and Forward[1].R. **Expected:** Hard E_CONSTANT_UNSUPPORTED at the argument, same for scalar and captured; never silent acceptance.. **Pending:** none.
- **Tests:** none yet.
- **State:** unverified. Paths exist (binding.rs:213-218; admission.rs:140-145) and fire in 10 setup programs (plain-rust.jsonl); no test asserts code and position.
- **Closure:** Direct scalar and captured tests asserting code and position, passing.
- **History:** 2026-11-01 03:40 AEDT created as unverified (Stage 0 draft).
- **History:** 2026-11-01, G6AU continuation approval: D-22, D-23 decided; Keep this row specifically for a receiving constraint the service cannot decide; do not use nominal intent incompatibility as the unsupported witness.


### P3-235: Query 1780: optional[X] classified as a type expression instead of constant evaluation.

- **Source:** dev-docs/RustResolver-Phase3-Log.md 301. **Rule:** H3; R3. **Owning phase:** 3. **Closing stage:** 6.
- **Shape:** optional[X] in a template with type formal X (test_carried_programs_keep_their_promoted_outcome). **Expected:** Result type_expression:optional with argument X; no diagnostic.. **Pending:** none.
- **Tests:** none yet.
- **State:** failing. plain-differences.jsonl index 1780: E_CONSTANT_UNSUPPORTED unsupported constant expression optional_generic at 1:59; cause resolve.rs:271-273.
- **Closure:** Query 1780 matches in compare_plain.
- **History:** 2026-11-01 03:40 AEDT created as failing (Stage 0 draft).

### P3-236: Query 17036: constraint constructor row(R) classified and represented symbolically.

- **Source:** dev-docs/RustResolver-Phase3-Log.md 302. **Rule:** H3; R3. **Owning phase:** 3. **Closing stage:** 6.
- **Shape:** row(R) over formal R in a policy-signature constraint (test_policy_signature_constraint). **Expected:** Result constraint_constructor:row applied to R; no diagnostic; full policy compatibility stays Phase 5.. **Pending:** none.
- **Tests:** none yet.
- **State:** failing. plain-differences.jsonl index 17036: E_ARGUMENT row has no template argument classification at 1:258 (resolve.rs:390-395).
- **Closure:** Query 17036 matches in compare_plain.
- **History:** 2026-11-01 03:40 AEDT created as failing (Stage 0 draft).

### P3-237: Query 17056: constraint constructor row(R) classified and represented symbolically.

- **Source:** dev-docs/RustResolver-Phase3-Log.md 302. **Rule:** H3; R3. **Owning phase:** 3. **Closing stage:** 6.
- **Shape:** row(R) over formal R in a policy-signature constraint (test_policy_signature_constraint, second query). **Expected:** Result constraint_constructor:row applied to R; no diagnostic; full policy compatibility stays Phase 5.. **Pending:** none.
- **Tests:** none yet.
- **State:** failing. plain-differences.jsonl index 17056: E_ARGUMENT row has no template argument classification at 1:258 (resolve.rs:390-395).
- **Closure:** Query 17056 matches in compare_plain.
- **History:** 2026-11-01 03:40 AEDT created as failing (Stage 0 draft).

### P3-238: Replay emits the reference's dependent identity for 23 open dependent member results.

- **Source:** dev-docs/RustResolver-Phase3-Log.md 303. **Rule:** R3. **Owning phase:** 3. **Closing stage:** 6.
- **Shape:** open template member query, e.g. module Open[module X] { public alias R = X.Item }; query Open.R. **Expected:** Identity dependent:<Name> for queries 1514, 1520, 1632, 1634, 1638, 1646, 1650, 1660, 1667, 1673, 1676, 1683, 1690, 1695, 1703, 1710, 1712, 1748, 1768, 1774, 1783, 17369, 17948.. **Pending:** concrete replay of these results checked separately; a revealed mismatch becomes its own row.
- **Tests:** native/resolver/tests/template_parity.rs::native_replay_preserves_the_query_denominator_and_emits_bound_identities - bound identities only.
- **State:** failing. All 23 are unavailable: result identity needs a later-phase adapter (parity.rs:143); identity returns None for member and pending terms (parity.rs:266-268).
- **Closure:** All 23 queries match, or each revealed mismatch is filed as a row.
- **History:** 2026-11-01 03:40 AEDT created as failing (Stage 0 draft).

### P3-239: Query 6431: identity projection emits only the selected body's identity bindings.

- **Source:** dev-docs/RustResolver-Phase3-Log.md 304. **Rule:** R3. **Owning phase:** 3. **Closing stage:** 6.
- **Shape:** specialized world selected with primary formal Backend and candidate formal Id (test_specialized_world_retains_kind_and_has_root_body). **Expected:** Bindings list only the selected body's Id:Integer; arguments Text, Integer.. **Pending:** none.
- **Tests:** native/resolver/tests/template_parity.rs::native_replay_preserves_the_query_denominator_and_emits_bound_identities - single environment only.
- **State:** failing. Actual lists Backend, Id and Id: environment() flattens every parent (parity.rs:176-205).
- **Closure:** Query 6431 matches and a direct test shows selected-body binding availability unchanged.
- **History:** 2026-11-01 03:40 AEDT created as failing (Stage 0 draft).

### P3-240: Triage the 35 separately retained setup-diagnostic programs against the reference.

- **Source:** dev-docs/RustResolver-Phase3-Log.md 313-315. **Rule:** R3. **Owning phase:** 3. **Closing stage:** 6.
- **Shape:** registration diagnostics of replay programs 62 to 776: duplicates, undeducible parameters, kind changes, requires all, unsupported constraints. **Expected:** Each program matches the reference, is an approved difference, or is later-phase by a dated decision (Stage 6 exit 3).. **Pending:** needs the reference setup diagnostics from the A-3 host.
- **Tests:** native/resolver/tests/template_parity.rs::replay_separates_existing_setup_errors_from_diagnostics_added_by_a_query - separation only.
- **State:** unverified. Counted, never compared (tools/template_parity.py:305-310, 340-341); 11 are E_CONSTANT_UNSUPPORTED (10 constraint requires semantic admission, 1 optional_generic) in plain-rust.jsonl.
- **Closure:** Filed per-program classification of all 35, each accepted.
- **History:** 2026-11-01 03:40 AEDT created as unverified (Stage 0 draft).

### P3-241: E_PACK_DEFAULT: plan lists a semantic code, the approved grammar makes a pack default a parse error.

- **Source:** dev-docs/RustResolver-Phase3-Log.md 289-291. **Rule:** D2; section 3; section 7. **Owning phase:** 2. **Closing stage:** 6. Departs from default: Defaults do not cover it: a D2 declaration rule (plan 246) is Phase 2, and R2 350 closes O1 in Stage 6..
- **Shape:** module F[...Xs = Integer] {}. **Expected:** Per the operator's language decision: a positioned E_PACK_DEFAULT through a grammar alternative, or the code dropped and the parse error kept.. **Pending:** none.
- **Tests:** native/resolver/tests/packs.rs::a_pack_default_is_a_parse_error - pins the parse error.
- **State:** passed. Operator decision D-10 (b) dropped `E_PACK_DEFAULT` and kept the parse error; native/resolver/tests/packs.rs::a_pack_default_is_a_parse_error asserts that outcome and passes in the normal suite.
- **Closure:** Dated decision, then a test asserting the decided outcome, passing.
- **History:** 2026-11-01 03:40 AEDT created as blocked (Stage 0 draft). 2026-11-01 04:27 AEDT blocked to passed: decision D-10 (b) filed 04:12 and decided 04:27 (RustResolver-DecisionRequests.md); evidence: the test passes in the baseline suite (checkpoint S0-1, 140 passed) and in this session's combined Stage 2 and Stage 4 check (155 passed, 0 failed); authority: the operator's decision and the row's closure condition.

### P3-242: Selection record carries guard decisions for guarded candidates (Phase 3 seam).

- **Source:** dev-docs/RustResolver-Phase4-Log.md 505-506, 538. **Rule:** section 8. **Owning phase:** 3. **Closing stage:** 3.
- **Shape:** module Pick[value N:Integer] requires evaluate(N < 0); specialize[value K:Integer] module Pick[K] requires evaluate(K > 0); Pick[1], Pick[-1], Pick[0]. **Expected:** One entry per candidate with stage guard, reason, guard position and input K; outcomes selected, primary and E_TEMPLATE_REQUIREMENT.. **Pending:** pending guard recorded as a deferred obligation.
- **Tests:** native/resolver/tests/template_sources.rs::explicit_value_conditions_control_primary_and_candidate_requirements - outcomes only, no record.
- **State:** unimplemented. No decision record: select_body_uncached drops guarded candidates without a reason (specializations.rs:673-680).
- **Closure:** Stage 3 slice 2-3 record tests pass with one entry per candidate per memoized selection.
- **History:** 2026-11-01 03:40 AEDT created as unimplemented (Stage 0 draft).
- **History:** 2026-11-01, G6AU continuation approval: D-19 decided; Guard rejection entries are slice 3. Registered candidates all rejected plus a false primary gives E_NO_SPECIALIZATION; primary-only behavior is separate. Unknown guards retain recheck obligations.




## G6AU acceptance amendment, 1 November 2026

The operator's D-12 through D-27 decisions govern the dated history entries above. The **242 frozen rows and their current states are unchanged**: 33 passed, 21 failing, 35 unimplemented, 152 unverified and 1 blocked. Policy approval is not passing evidence.

D-26 divides subcases, not whole rows: inherited ambiguity from P3-203 is Phase 5 L-054; component/projection admission from P3-211 is Phase 5 L-052; callable supports from T-S16 is Phase 4 P4-047. All other Gate A obligations remain. The 458 contextual records stay in the inventory; Stage 5 reports later-service dispositions by exact record ID without changing the frozen filters.

D-23 gives P3-104, P3-184, P3-199, P3-208, P3-212 and P3-234 the shared final first-provenance anchor and complete notes. Their Phase 3 checks preserve the originating data and report any bracket-anchor limitation explicitly; Phase 6 L-022 owns complete presentation. This is not authority to call current diagnostics fully compatible.
