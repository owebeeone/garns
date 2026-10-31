# Rust resolver continuation: decision requests and operator decisions

Record kept under [the continuation instructions, revision 2](RustResolver-ContinuationInstructions-PROPOSED-2026-11-01-R2.md). Every request states both outcomes, the evidence, the affected rows, the route (R8 or P0-1 where it applies) and the continuation's recommended answer. The operator decides; the continuation proposes. Entries are append-only and dated.

## Adoption, 1 November 2026, 02:58 AEDT

The operator instructed the continuation to start applying revision 2 and set the budget. Revision 2 is adopted for Stages 0, 1, 2 and 4 and the outstanding Gate 0 review. Stages 3, 5, 6 and 7 still wait for Checkpoint 1.

| ID | Decision | Source | Status |
|---|---|---|---|
| A-1 | Budget unrestricted until about 04:58 AEDT on 1 November 2026 ("for the next 2 hours infinite budget ... budget is unrestricted at the moment"). After that window the operator sets budgets again | Operator, explicit | Decided |
| A-2 | This session, which drafted revision 2 and did not build the reviewed code, does Stages 0 and 1, writes the causal contract, and briefs and merges the Gate 0 review. Resolver code in Stages 2 and 4 is written by separate implementer agents briefed from the plan; this session reviews their work but does not write it. Gate A is briefed and merged by the operator or this session | Recommended default, approved by the operator at about 03:00 AEDT ("For the rest of your recommendations, go for it. Yes, I agree. You have my approval.") | Decided |
| A-3 | This session copies the Windows evidence directory over SSH, reading only on that host. Reference runs use a fresh clone of the pushed `garns` commit on zt-magenta at `D:\projects\limbo\garns-ref-capture` with the Windows lane's existing `.venv`; the lane itself is not modified | Recommended default, approved by the operator at about 03:00 AEDT ("For the rest of your recommendations, go for it. Yes, I agree. You have my approval.") | Decided |
| D-1 | Approve `num-bigint` 0.4.8 in `native/values`: exact arbitrary-size integers are needed to match the reference | Recommended default, approved by the operator at about 03:00 AEDT ("For the rest of your recommendations, go for it. Yes, I agree. You have my approval.") | Decided |
| G-1 | Decide the variadic priority after the v2 pivot at Gate A | Proposed default, approved by the operator at about 03:00 AEDT | Decided: deferred to Gate A |

## Open requests

None yet. Requests D-2 to D-6 are filed in Stage 1; further requests are numbered from D-7.

## Requests for Checkpoint 1, filed 1 November 2026, 03:35 AEDT

| ID | Question | Options | Recommendation and reason | Affected rows |
|---|---|---|---|---|
| D-2 | Speculative visibility of decision records | (a) Immutable facts stored with the memoized selection; reports later list only selections reached by committed resolutions. (b) Transactional logs with exact rollback, as plan lines 177-178 describe | **(a).** Selections are already memoized by semantic term, so a record is a fact about that term, not an effect; the reference's logs are compared as deduplicated sets (RustResolver-Phase0-Log.md 65-68), so order does not need a journal. (a) departs from the plan's stated mechanism and needs your approval; Phase 6 then owes the committed-reachability walk | Decision-record rows; the Phase 6 report rows |
| D-3 | Mechanism for Stage 3 slice 3 | (a) `select_body` runs once under a projection seed, so the seeded run is the authoritative evaluation. (b) Keep the seeded re-run and add a differential test comparing both on every Stage 3 closure case | **(b) first.** (a) changes the context-free memo and the cost of every ordinary resolution, with no measurement yet; (b) keeps ordinary resolution unchanged and makes divergence observable. Choosing (b) is the exception to the Stage 3 rule against re-running decisions, for slice 3 only. Revisit (a) if the differential test finds a divergence | Closure cases 4, 5 and 7 |
| D-4 | Which contextual record parts belong to Gate A | The four parts printed by Stage 1.4, or subsets | **The speculative records opened by specialization selection, plus the other contextual records that touch `select` or `match_family`;** the rest are reported as measured quantities. Counts follow from the Stage 1.2 capture | Stage 5 rows |
| D-5 | Measurement host or hosts for Stage 7 | This Mac; the Windows 11 lane; both | **Both.** Measure on this Mac, where the work happens, and repeat the final Stage 7 run as a Windows 11 release build for comparability with Gate 0's go numbers (RustResolver-Gate0-Checkpoint.md 80-92) | Stage 7 rows |
| D-6 | H6 in value template arguments and pack elements as Phase 3 bridge rows, departing from the plan's Phase 4 placement of H6 (plan 259) | Accept, or keep all of H6 in Phase 4 | **Accept.** The hold names H6 a demonstrated dependency of Phase 3 (RustResolver-Phase3-Log.md 320-321) and the evaluator already implements it; the full every-constant-context matrix stays Phase 4 | H6 rows in both ledgers |

## Requests filed 1 November 2026, 03:47 AEDT, from the Gate 0 verdict

| ID | Question | Options | Recommendation and reason | Affected rows |
|---|---|---|---|---|
| D-7 | Authorize Gate 0 remediation round 1, and its scope | (a) Authorize one merged revision closing G0-1 to G0-7 and folding in the P3 corrections, including changes to these reference-only components: the Python reference (`templates.py` and `representations.py` chain guards; a fail-closed D1 check in the frontend), `tools/report_harness.py`, and the PyO3 binding of the prototype. (b) Authorize only the Rust and documentation corrections (G0-1, G0-6, G0-7 and the P3 text), and defer the Python and harness corrections. (c) Defer Gate 0 remediation | **(a), run as a separate implementer, in parallel with Stages 2 and 4.** Every correction is bounded and named by the reviewers; none changes a recorded baseline program. Each reference-only change fixes a demonstrated defect in the shipped validator or the parity instrument that Gates A to C depend on. Budget: within the unrestricted window, then as the operator sets | Gate 0 acceptance; the parity instrument for every later gate |
| D-8 | Rulings the Gate 0 findings require | (1) Ratify, or reject, the post-approval plan amendments of `46c327e`: the new `E_INHERITANCE_LIMIT` code in R4; canonicalization moved into the harness and widened from five logs to eight; open decision 6. (2) Add "decided P0-1 differences, listed like R8" as an R3 exception category. (3) If the corrected handoff measurement still misses 20% at 1,024 levels, choose a size-qualified target or a re-plan of the handoff design | **(1) Ratify all three**, each recorded with its evidence: the code is needed because runaway inheritance hangs today; set comparison is needed because tests read log order. **(2) Yes**: P0-1 rules 2, 3 and 5 already differ from the reference by your decision, and R3 has no category for them. **(3) Decide after the re-measurement**; no ruling is needed until then | G0-1; R3 and R4 rows in the ledgers |

## Corrections and requests filed 1 November 2026, 03:49 AEDT, from the Stage 1.2 and 1.4 results

**D-4 correction.** The recommendation filed at 03:35 contradicts revision 2, Stage 1.4: it also includes the part-2 records that touch `select` or `match_family`. Corrected recommendation, matching revision 2: part 1, the 260 speculative records opened by specialization selection, plus the records of parts 3 and 4 that touch `select` or `match_family` (12 and 186): **458 records**. Part 2 (5,132 records whose speculation was opened by a `requires` probe, 4,505; a `supports` probe, 567; or a concept probe, 60; of which 114 touch `select`) is Phase 4 under the owning-phase defaults and is reported as a measured quantity. Counts: `target/rust-takeover-01a19126/stage1-capture/parts.log`.

**D-2 evidence.** In the full capture, 13 speculative records carry 25 rejection entries and 19 carry 27 selection entries that a later rollback deletes from the reference's own logs. Under option (a), the Phase 6 report must exclude exactly these through committed reachability; under option (b), the journal must delete them. Either way they are the test cases.

| ID | Question | Options | Recommendation and reason | Affected rows |
|---|---|---|---|---|
| D-9 | On an existing-language program, the reference permits a candidate rejection whose cause does not depend on the substituted argument; the Rust resolver keeps it hard. Example (`stage1-capture/pilot-extra.log`): `Choose[Present]` with `requires supports(Need[Selected[Integer, Text, M]])`, where `Selected` falls back to its primary whatever `M` is, so `Need`'s `X.Key` is missing independently of `M`. The reference carries `M`'s token through the instance, permits the rejection and returns the primary of `Choose`; `native/resolver/tests/probe_sources.rs::nested_support_guards_cannot_borrow_an_unused_outer_argument` expects a hard `E_TEMPLATE_REQUIREMENT`. The pilot's `unused-argument` program shows the same class without packs | (a) List the class as an approved difference under P0-1 rule 1: a failure whose cause does not depend on the substituted argument stays hard even when the reference carries that argument's token. (b) Match the reference's dependence: carry every argument token through an instance | **(a), after sizing.** P0-1 rule 1 already decided that only failures that depend on the actual arguments may make a probe false, and F1 and F3 require exactly this precision. Matching the reference would make the Rust resolver reproduce an over-approximation the plan's principle rejects. Before approval, the Stage 5 replay lists every existing-language record in this class, so the difference is a counted set, not an open category | P3-001, P3-005, P3-006; the Stage 5 replay rows |

## Decisions, 1 November 2026, 04:03 AEDT

The operator answered "Approve both" to the question "Approve Gate 0 remediation (D-7 option a) and the D-8 rulings as recommended?".

| ID | Decision | Effect |
|---|---|---|
| D-7 | **(a)**, as recommended: one merged revision closing G0-1 to G0-7 and folding in the P3 corrections, run by a separate implementer in parallel with Stages 2 and 4 | Authorizes changes to these reference-only components, for the named corrections only: the Python reference (the `templates.py` and `representations.py` chain guards; a fail-closed D1 check in the frontend), `tools/report_harness.py`, and the prototype's PyO3 binding. Budget: within the unrestricted window, then as the operator sets |
| D-8 (1) | Ratify the three post-approval amendments of `46c327e`: the `E_INHERITANCE_LIMIT` code in R4; canonicalization moved into the harness and widened from five logs to eight; open decision 6 | The remediation revision marks each amendment in the plan with this date, its status and its evidence, and reconciles plan section 8 |
| D-8 (2) | Add "decided P0-1 differences, listed like R8" as an R3 exception category | The remediation revision adds the category to R3 and lists P0-1 rules 2, 3 and 5 under it |
| D-8 (3) | No ruling yet, as recommended | Decided after the corrected handoff measurement. If it still misses the target at 1,024 levels, remediation stops on G0-1 and files the result for a size-qualified target or a re-plan of the handoff |

## Budget, 1 November 2026, 04:09 AEDT

The operator wrote: "There's still plenty of budget left. Don't slow down for budgetary reasons yet." A-1's unrestricted budget therefore continues past about 04:58 until the operator says otherwise; this covers Gate 0 remediation round 1 and its re-verdict (D-7).

## Decisions, 1 November 2026, 04:11 AEDT

The operator answered "Approve all six" to the question "Approve D-2 to D-6 and D-9 as recommended now, ahead of Checkpoint 1?".

| ID | Decision | Effect |
|---|---|---|
| D-2 | **(a)** Decision records are immutable facts stored with the memoized selection; reports list only selections reached by committed resolutions | Departs from the transactional logs of plan lines 177-178 by operator decision. Phase 6 owes the committed-reachability walk; the 25 rejection and 27 selection entries that the reference's rollback deletes are its test cases |
| D-3 | **(b)** Stage 3 slice 3 keeps the seeded re-run, with a differential test comparing both runs on every Stage 3 closure case | The approved exception to Stage 3's rule against re-running decisions, for slice 3 only; option (a) is revisited if the differential test finds a divergence |
| D-4 | The Gate A contextual population is 458 records: part 1 (260 speculative records opened by specialization selection) plus the records of parts 3 and 4 that touch `select` or `match_family` (12 and 186) | Part 2 (5,132 records) and the rest of parts 3 and 4 are reported as measured quantities, not exit conditions. The phase sets and class predicates are hashed when Checkpoint 1 closes |
| D-5 | Stage 7 measures on both hosts | This Mac for the work; the final Stage 7 run repeated as a Windows 11 release build for comparability with Gate 0 |
| D-6 | Accept H6 in value template arguments and pack elements as Phase 3 bridge rows | The full every-constant-context H6 matrix stays in Phase 4 |
| D-9 | **(a), after sizing** | A failure whose cause does not depend on the substituted argument stays hard even where the reference carries that argument's token and permits the rejection. It is listed as an approved difference under P0-1 rule 1 once the Stage 5 replay has counted every existing-language record in the class; until then the class is approved in principle and its count is open |

Checkpoint 1 items still open: freezing the ledger totals, accepting the causal contract (its cells are being filled) and setting budgets for Stages 3, 5, 6 and 7.

## Request filed 1 November 2026, 04:12 AEDT, for Checkpoint 1

Ledger row P3-241 has been blocked since the Stage 0 draft on a language decision that was never filed as a request; this files it.

| ID | Question | Options | Recommendation and reason | Affected rows |
|---|---|---|---|---|
| D-10 | `E_PACK_DEFAULT` can never occur: the variadic plan lists it (VariadicTemplates-ImplementationPlan-DRAFT.md 120, 560, 830), but the approved D1 grammar makes a pack default such as `module F[...Xs = Integer] {}` a parse error (RustResolver-Phase2-Log.md 57-59; RustResolver-Phase3-Log.md 288-291; second review O1, RustResolver-ConvergenceReview-20261101.md 525). The test `native/resolver/tests/packs.rs::a_pack_default_is_a_parse_error` pins the parse error | (a) Add a grammar alternative that accepts a pack default so the resolver reports a positioned `E_PACK_DEFAULT`. (b) Drop `E_PACK_DEFAULT` from the plan and keep the parse error, stating in section 7 that the grammar rejects the form | **(b).** The grammar and parser are shared with the Python reference and reference-only under revision 2; (a) changes the grammar fingerprint, the parser table and the wheel, which revision 2 forbids replacing, to improve the message for a form that is excluded by design and already rejected at its position. Under (b) the closing test is the existing parse-error test, and the plan edit is three lines | P3-241 |

## Decision, 1 November 2026, 04:27 AEDT

The operator answered "Approve D-10 (b)" to the question "Approve D-10: drop E_PACK_DEFAULT from the plan and keep the parse error?".

| ID | Decision | Effect |
|---|---|---|
| D-10 | **(b)** Drop `E_PACK_DEFAULT` from the variadic plan and keep the parse error | VariadicTemplates-ImplementationPlan-DRAFT.md amended at its three mentions (the D2 rules bullet, the section 3 code list and the section 7 table), each marked with the date and this decision. Row P3-241 is unblocked; its closing test is the existing `native/resolver/tests/packs.rs::a_pack_default_is_a_parse_error` |

No decision request is open.

## Request filed 1 November 2026, 04:31 AEDT, from the Gate 0 remediation plan

| ID | Question | Options | Recommendation and reason | Affected rows |
|---|---|---|---|---|
| D-11 | Ratify the `garns_values` crate that commit `dd0e87a` (31 October 2026, Phase 2) added to plan section 4's crate list: "the compile-time constant evaluator (Phase 4, including H6), a pure library over `garns_syntax` that the resolver depends on", kept separate "so it can be built in parallel with Phases 2-3 (amended 31 October 2026)". No approval is recorded for it; D-1 approved only its `num-bigint` dependency. Safety P3-3 at Gate 0 requires every post-approval requirement-level change to carry an approval reference or an explicit pending status | (a) Ratify the crate as added, dated with this decision. (b) Reject it and re-plan where the constant evaluator lives | **(a).** The crate exists and is used by the resolver for H6 constant evaluation; revision 2 already names `native/values` adapters as editable components and D-6 placed H6 bridge rows in Phase 3, so rejecting it would undo decided work. Until decided, the plan marks the entry "pending ratification" and Safety P3-3 closes only in part | Gate 0 Safety P3-3; plan section 4 |

## Decision, 1 November 2026, 04:37 AEDT

The operator answered "Ratify D-11 (a)" to the question "Ratify the garns_values crate amendment (D-11, option a)?".

| ID | Decision | Effect |
|---|---|---|
| D-11 | **(a)** Ratify the `garns_values` crate added to plan section 4 in `dd0e87a` (31 October 2026) | The plan's crate entry cites this decision instead of a pending status, which lets Gate 0 Safety P3-3 close fully at the re-verdict |

No decision request is open.

## Request filed 1 November 2026, 05:10 AEDT, from the Stages 2 and 4 review

| ID | Question | Options | Recommendation and reason | Affected rows |
|---|---|---|---|---|
| D-12 | Accept the temporary footprint of the F1 containment until Stage 3 slice 1. Stage 2 makes a probe that falls back to a family's primary among two or more candidates fail closed with `E_CONSTANT_UNSUPPORTED` when its inputs carry evidence (after the Code P2-1 correction, only then). Some valid programs that `c46fa30` resolves correctly are affected; the reviewers' examples give `Text`, `Integer` or a positioned `E_MEMBER` at `c46fa30`. Count from the Stage 1.2 capture: of the 458 Gate A records (D-4), 11 fall back to the primary after two or more rejections (20 after one or more), all 11 non-speculative records with active frames only, from concept-registration tests; this is an upper bound, and the exact count needs the Stage 5 replay. The context-free replay is unaffected | (a) Accept the footprint as counted, with held-back tests asserting the correct outcomes, closed by Stage 3 slice 1. (b) Revert the containment, so F1-class programs again succeed silently until slice 1 | **(a).** Failing closed with an explicit implementation-limit error is safer than a wrong success, the population is small and counted, and slice 1, which replaces the containment with decision records, is the next stage | P3-001, P3-011; contract row T-S01; the Stage 5 replay rows |

## Checkpoint 1 closed, 1 November 2026, 05:21 AEDT

The operator answered "Close Checkpoint 1" to the question "Close Checkpoint 1 now and authorize Stages 3, 5, 6 and 7?", after the package in RustResolver-Checkpoint1.md and the recommendation to accept the contract with its cells landing afterwards.

| Item | Decision |
|---|---|
| Ledgers | Frozen as drafted: the Gate A ledger 242 rows (29 passed, 23 failing, 37 unimplemented, 152 unverified, 1 blocked), the Phase 4 ledger 46 rows and its Later phases section 53 rows, with every row's owning phase and closing stage. Totals, phases and closing stages change only by dated operator decision; states change by dated history lines with evidence and authority |
| Causal contract | Accepted: the enumerated table of 186 rows (frozen count), the decision-record schema (section 6) and the Stage 3 slice list (section 7). The cells are being filled by the Stage 1.3 workflow and land as a dated amendment; a cell that conflicts with an approved rule becomes a decision request. Contract row T-S21 (primary fallback among several candidates), which both Stages 2-4 reviewers asked for, is added pending D-12 and does not change the frozen count until D-12 is decided |
| Gate A population (D-4) | 458 records: part 1, 260; part 3, 12; part 4, 186. Manifest `target/rust-takeover-01a19126/stage1-capture/gate-a-population.tsv`, SHA-256 `47a4033342000495ee1dfc00df7b4d411378573ca5e97007db5f09e999ebe814`, over the capture `capture-records.jsonl` SHA-256 `b6efa8aa5ecccb03129863e76aa7338de0248492e3eb5a97d3203680067fe09a` |
| Phase sets and class predicates | Hashed: SHA-256 `0e302675f1c847bd5e2616ee591b8e7cf9f94e11d89afeeb86427cff5343f12d` over `_PHASE3`, `OPENERS`, `PROBES` and the `parts` function of `tools/template_parity.py` (file SHA-256 `f5d0b1d4a18becce97446fb93b938817f98c046d318f9b8c768509efe11733b6`). They change only by operator decision |
| Budgets | Unrestricted, as the operator set at 02:58, 04:09 and about 04:45; effort is reported at every checkpoint |
| Authorization | Stages 3, 5, 6 and 7 are authorized |

Open: D-12.

## Request filed 1 November 2026, 05:26 AEDT, from Gate 0 remediation step 1

| ID | Question | Options | Recommendation and reason | Affected rows |
|---|---|---|---|---|
| D-13 | In the Gate 0 handoff target ("the lazy handle adds at most 20% to resolution time"), does releasing the parsed syntax tree count as handoff cost? The corrected probe (frees outside the timed window, warm-up, resolution-only denominator, depths 1 to 65,536, both shapes, median of three runs on zt-magenta) prints both readings. Without the release in the numerator, the lazy handle meets at all 14 points, highest 12.6% (chain, 1,024). With it, peeling at 1,024 misses: 21.0% to 25.8% across runs (23.4% on the final build), and 20.7% at 4,096 in one run. The release costs the same in every mode, with or without a handoff, and the reviewed probe at `6f7fa8e` did not count it (its subtracted resolution time covered parse, resolution and release) | (a) The release is not handoff cost: G0-1 meets, the gate states the numerator and denominator and shows `release_ms`, and both readings are filed for the re-verdict. (b) The release is handoff cost: the D-8 (3) stop rule fires at peeling 1,024; the binding part of G0-7 waits unmerged and D-8 (3) needs a ruling (a size-qualified target or a re-plan of the handoff) | **(a).** The target measures what the handoff adds; a cost incurred identically without any handoff is not added by it, and (a) keeps the attribution the reviewed probe used rather than changing it after measurement. The two Gate 0 reviewers verify the reading at the re-verdict either way | Gate 0 G0-1 (Consistency P2-1, Safety P2-7); D-8 (3) |
