# Review of the proposed Rust resolver continuation instructions

Date: 1 November 2026, Australia/Sydney.

Status: review record. It supports [revision 2 of the continuation instructions](RustResolver-ContinuationInstructions-PROPOSED-2026-11-01-R2.md), whose change table cites it. It is not a gate verdict and does not adopt anything.

## Scope and method

Object of the first review: [the original proposal](RustResolver-ContinuationInstructions-PROPOSED-2026-11-01.md), committed in member `c46fa30`. The review was read-only. Five independent reviewers examined it on separate axes: governance and control, technical feasibility against the code, requirement provenance and scope, measurability, and factual consistency. A merge step deduplicated 34 raw findings into 27. One adversarial verifier per finding then tried to refute the 14 highest-ranked, and a completeness critic looked for what the panel missed. The drafter of revision 2 checked the remaining 13 findings directly against the files and re-examined the two refuted findings that had been graded most severe.

Object of the second review: the first draft of revision 2. Two peer-blind reviewers examined it, one for fidelity and accuracy and one for control, measurability and executability. Both returned NO-GO with text-level findings. All 34 findings were applied, one of them in part, and the applied fixes have not been re-reviewed.

Limits. Each verified finding had a single verifier, not a majority vote. The agents' full outputs are session files outside this repository; this record is their durable summary. Counts quoted from the Windows evidence directory are reproduced by revision 2's Stage 0.

## Verdict on the original proposal

Adopt with amendments, and only through Gate A. The original fixes the measurement problem behind the hold but not the control problem: the implementer would write its own ledgers and causal contract after adoption, then run to Gate A with no operator checkpoint, no effort budget and no stall rule. Its strengths were kept: the two-sided Gate A rule, the anti-gaming rules, containment without completion, reproduction before repair, the Stage 4 thresholds and the instrument validation.

## Findings on the original proposal

| ID | Finding | Raised | Outcome | Final | Addressed in revision 2 |
|---|---|---|---|---|---|
| F01 | Adoption authorizes the whole remaining program through Gate C in one decision | P1 | refuted by verifier, high confidence | P3 | Adoption, checkpoints and decisions; Gate A decision (substance kept) |
| F02 | 'Combines both reviews' misstates the second review's named change and reverses its order | P1 | upheld by verifier, high confidence | P3 | Objective and authority |
| F03 | Ledgers and causal contract are self-authored after adoption with no approval or interior decision point | P1 | upheld by verifier, medium confidence | P2 | Adoption, checkpoints and decisions; Checkpoint 1 |
| F04 | The 'bounded causal decision table' has no enumerated row universe; boundedness is not verifiable | P1 | refuted by verifier, high confidence | P3 | Stage 1.3 enumerated table (substance kept) |
| F05 | Stage 5 replay population is hand-picked by the implementer; a mechanical selection rule is available and omitted | P1 | upheld by verifier, high confidence | P2 | Stage 1.4 |
| F06 | Ledger and Gate A obligations are seeded from the agent's hold table, not the approved acceptance list; rows are missing and phase ownership is unfixed | P2 | upheld by verifier, medium confidence | P2 | Stage 0 steps 5 and 6 |
| F07 | Worktree, dirty-tree and commit statements describe a state that no longer exists | P2 | upheld by verifier, high confidence | P2 | Scope and operating rules; Stage 0 steps 1 and 2 |
| F08 | 'On Windows' as the production measurement platform has no plan provenance and names a host the lane has left | P2 | upheld by verifier, high confidence | P2 | Stage 7; D-5 |
| F09 | No named decider for Python-versus-principle disagreements or 'approved differences'; question 4 is answered rather than surfaced | P2 | upheld by verifier, medium confidence | P2 | Stage 1.3 decision requests |
| F10 | Line 97 protects the six facets from the evidence the second review proposed to test them with | P2 | refuted by verifier, high confidence | P3 | Stage 1.3 facets (corrected text adopted) |
| F11 | The 'existing ignored evidence area' and replay baseline are not in this checkout and cannot be regenerated from what the proposal records | P2 | refuted by verifier, high confidence | P3 | Stage 0 step 2; A-3 (corrected suggestion adopted) |
| F12 | No effort, session or checkpoint budget for any stage, and no overrun rule | P2 | upheld by verifier, high confidence | P2 | Effort control, reporting and stopping |
| F13 | The reporting discipline surfaces stagnation but obliges no one to act on it | P2 | upheld by verifier, high confidence | P2 | Effort control: checkpoint report and stall rule |
| F14 | Stage 3 is bounded only for deduction; for defaults, admission, replay and guards it is a redesign or a contradiction | P2 | upheld by verifier, high confidence | P3 | Stage 1.3 slices; Stage 3 |
| F15 | Stage 5 omits that neither side has the instrumentation contextual replay needs | P2 | upheld by direct check | P3 | Stage 1.2; Stage 5 |
| F16 | Line 20 pre-decides the variadic-priority question (Q3) and mischaracterizes its basis | P2 | upheld by direct check | P3 | Objective and authority; G-1 |
| F17 | The tree carries an unapproved third-party dependency (num-bigint) the proposal neither inventories nor flags | P2 | upheld by direct check | P3 | Stage 0 step 3; D-1 |
| F18 | Stage 7 depth measurement lacks sizes, thresholds, a path list, a method and a host, so it is not repeatable | P2 | upheld in part by direct check: sizes were referenced, not restated | P3 | Stage 7 protocol |
| F19 | Ledger rows cannot be audited: no frozen ID set, no dated transitions, no mechanical row-to-test link | P2 | upheld by direct check | P2 | Stage 0 row fields; checkpoint report |
| F20 | The outstanding Gate 0 dual review is deferred to Stage 7 although its object is already frozen and depends on nothing in Stages 1-6 | P3 | upheld by direct check | P3 | Stage 0 step 7 |
| F21 | Line 20 mischaracterizes the second review's estimate as a completion-date prediction and as inferring that all remaining work is small | P3 | upheld by direct check | P3 | Objective and authority |
| F22 | Stage 4's binder-local index option cannot meet its own condition | P3 | upheld by direct check | P3 | Stage 4 |
| F23 | The causal table must absorb three rejection-code lists and the code-to-facet selectors already in the selector | P3 | upheld by direct check | P3 | Stage 0 step 4; Stage 1.3; Stage 2 |
| F24 | The plain replay already observes some candidate rejections; Stage 5 should say which | P3 | refuted by direct check: 1 of the 1,701 context-free queries touches selection | none | none |
| F25 | Stage 2 and Stage 6 exits rely on implementer-authored tests and leave the denominators ambiguous | P3 | upheld by direct check | P3 | Stage 2 and Stage 6 exits |
| F26 | Authority order omits the plan's existing-behavior authority | P3 | upheld by direct check | P3 | Objective and authority |
| F27 | Work-order table does not say which table version binds Stage 3 when a Stage 5 observation contradicts a row | P3 | upheld in part by direct check: the original's reporting rule partly covers it | P3 | Work order contradiction rule; reopened-row stop rule |

F01 and F04 were refuted as misleading or unmeasured, but their substance was kept. F01's corrected form is that adoption resumes the whole plan through Gate C with no operator checkpoint, which repeats the regime under which the hold happened. F04's corrected form is that the table's operation axis is not enumerated, and that axis is the one that failed to converge.

## Critic: what the panel missed

| Item | Addressed in revision 2 |
|---|---|
| [P2] The proposal does not answer the operator's three questions; it is a work order that presupposes the answers | Assessment |
| [P2] The proposal never states what it costs the operator in review rounds, decisions and reads; at the concepts precedent, Stages 7-8 imply twenty-odd reviewer sessions | Effort control: review cost |
| [P2] No executor or agent configuration is named; under the configuration that wrote the fourteen continuation sections, Stages 0-2 and 4 will close and Stage 3 will reproduce the loop with a ledger attached | A-2 |
| [P3] The second review's question 3 (does the v2 pivot change this lane's priority) is closed by assertion at line 20, and the only off-ramp is gate failure | G-1 |
| [P3] Second-review findings with no disposition in the proposal: P2-1 (recipe eligibility domain for R1), P3-1 (hygiene), O2, O3, O5 | Disposition of review findings |

The critic recommended adopting only Stages 0 to 7, making the end of Stage 1 an operator checkpoint that gates the selection-contract work, and stating the proposal's cost to the operator. Revision 2 does all three.

## Additions not raised by the panel

- **Instrumented no-second-kind-retry test.** VariadicTemplates-DRAFT.md 415-418 requires a test that spies on the shared formation owner, and VariadicTemplates-ImplementationPlan-DRAFT.md 683 makes every draft case required. Neither the original proposal nor the hold table named it. Revision 2 names it in Stage 0 step 5 and Stage 6.
- **Decision record with structured rejection reasons in Phase 3.** The operator proposed this on 1 November 2026 so that failures carry their own diagnosis. The reference records rejections and selections in `candidate_rejections` and `selection_trace` (`garns/frontend/specialization.py:273-279`, `416-421`) and joins the reasons into its no-match message (`401-406`); the Rust resolver records neither (`native/resolver/src/templates/specializations.rs:628-682`, `735-743`). Revision 2 puts the schema in Stage 1.3 and the record in Stage 3, keeping message-text parity in Phase 6 unless the operator moves it.

## Findings on the first draft of revision 2

Fidelity reviewer: NO-GO. Revision 2 contains all seven amendments and every listed smaller correction. Its citations hold against c46fa30, with one misattributed quote, and I verified the counts 28,460, 1,701, 1,662, 39, 35, 140, 20 seams and the single selection query in the 1,701-query batch. It is NO-GO as written because several amendments are internally inconsistent or incomplete. Line 30 still misstates the second review's sequencing. The class rule quietly makes about 23,680 contextual records a Gate A exit, and the stated reason for D-4 is inaccurate. The "no matching implementation" message is assigned to both Phase 3 and Phase 6. The owning-phase defaults contradict themselves, the stall rule cannot be evaluated for three stages, and the rule-list inventory is incomplete. The capture has neither a host nor the fields that the required summary needs. The change list leaves out changes and drops content from the original. All of these are P2 text fixes; none is P0 or P1.

Control reviewer: NO-GO. Not ready to adopt as written. The control structure is sound: an operator checkpoint, budgets, stall and gate stops, numbered decision requests and a stop at Gate A. Three gaps defeat it. The closing exits can be met while known Phase 3 failures sit in added rows or in differences the implementer calls explained. The class-record exit cannot be met for records labelled Phase 3 that need later-phase services, which the hold's own triage shows exist. Stages 0 and 1 cannot produce their inputs on the named Mac checkout under the no-install rule. The P2 items are mostly one-sentence text changes; with them, someone other than the implementer could execute and check the work order.

| ID | Finding | Severity | Disposition |
|---|---|---|---|
| FID-1 | Class A makes about 23,680 contextual records a Gate A exit without saying so | P2 | Applied: Stage 1.4 parts, D-4, limit on historical records restored |
| FID-2 | Line 30 still misstates the second review's sequencing | P2 | Applied: Objective and authority |
| FID-3 | The 'no matching implementation' message is assigned to both Phase 3 and Phase 6 | P2 | Applied: message text is a Phase 6 row by default; the operator may move it |
| FID-4 | Owning-phase defaults conflict with the plan, the hold and the class rule, and with each other | P2 | Applied: Stage 0 step 6 proposals; D-6 |
| FID-5 | Class A can include rejections driven by `requires`, so D-4's stated reason is inaccurate | P2 | Applied: parts defined by the construct that opened the speculation |
| FID-6 | No host or Python environment is named for the reference capture | P2 | Applied: A-3 and the reference revision |
| FID-7 | The Stage 1.2 event fields cannot support the required summary | P2 | Applied: Stage 1.2 event fields |
| FID-8 | The rule-list and selector inventory is incomplete, so the single owner and the frozen table miss cases | P2 | Applied: Stage 0 step 4 inventory |
| FID-9 | The stall rule cannot be evaluated for Stages 2, 4 and 5 | P2 | Applied: stall rule for Stages 3, 5 and 6; closing-stage field |
| FID-10 | The Changes table leaves out changes and does not show which ones the operator requested | P2 | Applied: Authority column and added change rows |
| FID-11 | Content of value in the original was dropped without being listed | P2 | Applied: items (a) to (g) restored |
| FID-12 | The Assessment misattributes the 'existing causal-context rules' quote and overstates the gap | P3 | Applied: Assessment |
| FID-13 | Unfiled evidence behind the statistics table, the file names and the change list | P3 | Applied: statistics command recorded, Stage 0 reprint, this record filed |
| FID-14 | Minor internal inconsistencies | P3 | Applied: items 1 to 7 |
| FID-15 | The core replay is missing from the baseline and from the Gate A denominators | P3 | Applied: core replay in the baseline and the Stage 6 exit |
| FID-16 | The test package set for the 140-test baseline is unspecified | P3 | Applied: Stage 0 step 1 package set |
| FID-17 | The variadic-priority question is fixed at Gate A without being offered at adoption | P3 | Applied: G-1 may be decided at adoption |
| CTL-1 | Stage 3 and Stage 6 exits can be met while known Phase 3 failures remain | P1 | Applied: added rows block exits; Stage 3 and Stage 6 exits rewritten |
| CTL-2 | The class-record exit cannot be met when a record labelled Phase 3 needs a later-phase service | P1 | Applied: Stage 5 later-service rule |
| CTL-3 | Stages 0 and 1 cannot produce their inputs on the named Mac checkout | P1 | Applied: A-3; regeneration only on acceptance; Stage 0 reprint |
| CTL-4 | The implementer controls the default budget unit | P2 | Applied in part: every dated section is a checkpoint, due per step, session and exit, with hours and tokens reported. The default budget unit became working sessions, because a per-step checkpoint would turn a checkpoint budget into a step count |
| CTL-5 | The stall rule cannot be computed for most stages and cannot fire before Checkpoint 1 | P2 | Applied: closing stage, F1-F3 rows, stall measure, reopened rows |
| CTL-6 | Stage 2 may start before the causal table is enumerated, and reads a definition that has no authority until Checkpoint 1 | P2 | Applied: Stage 2 dependency and scope; Assessment wording |
| CTL-7 | The implementer can merge its own gate verdicts, and Gate 0 remediation is not authorized | P2 | Applied: a non-implementer briefs and merges gate reviews; Gate 0 remediation by decision |
| CTL-8 | Owning-phase defaults leave Gate A's scope to the implementer, and Checkpoint 1 sees only totals | P2 | Applied: proposals accepted at Checkpoint 1; source-item field; mapping counts |
| CTL-9 | The Phase 4 seam allowance is open-ended, which is how the hold's Phase 4 work was justified | P2 | Applied: Phase 4 seams enumerated |
| CTL-10 | Stage 3, including the slice 3 redesign, runs with no replay check, and the original's pilot was dropped without being listed | P2 | Applied: per-slice comparison during Stage 3 |
| CTL-11 | The exits of Stages 3, 4 and 7 cannot be checked by anyone but the implementer | P2 | Applied: closure-case rows in Stage 1.3; exits for Stages 3, 4 and 7 |
| CTL-12 | Class A is about 23,700 records, an unlisted widening of Gate A whose filter can be edited | P2 | Applied: four printed parts; predicates hashed at Checkpoint 1 |
| CTL-13 | Decision-request IDs and record locations are inconsistent or undefined | P3 | Applied: named record files; D-1 at adoption; D-5 filed in Stage 1.4 |
| CTL-14 | Stage 0 step 1 cannot pass as written, and the reproduction tests have no failing-test convention | P3 | Applied: tracked-files check; reproduction tests held behind #[ignore] |
| CTL-15 | Stage 0 step 4's inventory has no counting rule and omits a code-to-evidence selector | P3 | Applied: counting rule and the reference_uses.rs list |
| CTL-16 | Decision requests load the operator with no grouping or recommendations | P3 | Applied: grouped requests with recommended answers; D-1 at adoption |
| CTL-17 | The change list omits removals, fixes the Stage 3 slices in two places, and cites an unfiled review | P3 | Applied: alternative-structure allowance, facet-rule change row, slices as proposals, this record filed |

