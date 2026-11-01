# Proposed Rust resolver continuation instructions, revision 2

Date: 1 November 2026, Australia/Sydney.

Status: **PROPOSED for operator adoption.** This is revision 2 of [the original proposal](RustResolver-ContinuationInstructions-PROPOSED-2026-11-01.md) and supersedes it if adopted; the original stays unchanged for comparison. It was prepared at the operator's request after a review of the original. Its first draft was reviewed by two peer-blind reviewers and all their findings were applied; the applied fixes have not been re-reviewed. [The review record](RustResolver-ContinuationInstructions-Review-2026-11-01.md) holds both reviews' findings and dispositions, and [Changes from the original proposal](#changes-from-the-original-proposal) lists every change with its basis and authority. Creating this document does not lift the implementation hold. Adoption authorizes only what [Adoption, checkpoints and decisions](#adoption-checkpoints-and-decisions) lists. It does not change the language, reduce the approved feature scope, or substitute for a formal review gate.

**Current execution record (1 November 2026):** revision 2 was adopted and Checkpoint 1 closed as recorded in RustResolver-DecisionRequests.md. Development now continues in `/Volumes/projects/limbo/garns-wz-G6AU` under the dated D-12 through D-28 rulings. D-28 replaces slice 3's production seeded re-run with retained async/contextual-frame execution and retains differential checks during migration. I2/I3/I4 retain their bounded GO decisions; I4-C1 records three reconstructed historical records with 455 unavailable. The operator has now authorized I5 concept migration and further reconstruction of the fixed 458 contexts in parallel, with autonomous continuation. G6AU-D28-I5 records the clean committed I4 base and new task boundary; I5 implementation/evidence and acceptance remain pending. Full slice 3 and Gate A remain open. The proposal and historical starting-point text below remain for provenance; the dated operator decisions control conflicts.

## Architecture completion requirement (operator, 1 November 2026)

**Binding user requirement, recorded as D-31 in RustResolver-DecisionRequests.md. It controls conflicts with every earlier statement in this work order.** The completed system has **one production resolver**, implemented in Rust and driven by the existing dependency scheduler. Parsed GARNS sources enter that resolver and produce a resolved GARNS graph built and owned by Rust. This is a completion requirement for the overall work, not an optional later integration milestone.

1. **One execution mechanism.**
   - Every production resolution entry point, nested requests included, uses the shared scheduler and the canonical dependency and result machinery.
   - Nested resolution joins the existing graph. It never creates a recursive resolver or an independent nested driver.
   - Bounded helpers (arithmetic, matching, indexing) may run synchronously inside tasks, but each semantic operation has exactly one implementation.
2. **Complete the migration.**
   - Legacy routes are temporary migration debt. Each entry point, its remaining source forms and its dependencies are inventoried, and each gets a bounded migration and removal step ([RustResolver-MigrationBacklog.md](RustResolver-MigrationBacklog.md)).
   - An increment's exclusion means unfinished coverage. It never authorizes a permanent fallback.
   - Once an operation is migrated and verified, its duplicate production implementation and its obsolete caches and adapters are retired.
   - Retained execution never begins a resolution and then restarts it through the legacy route.
   - Final production execution has no hidden legacy or Python semantic fallback.
3. **Authoritative results and causes.**
   - Evaluation produces its outcome and causal record together. Explanations consume those records and never replay resolution.
   - Binding-context identity, caller-specific failure permission, diagnostic origins, symbolic dependencies and existing semantic boundaries are preserved.
   - Structural-proof sharing uses the existing proof machinery or its smallest coherent extension, with no separate structural proof evaluator and no per-parent expansion of a whole shared child proof.
   - Final projection and reporting count in performance accounting.
4. **End-to-end acceptance.**
   - Parsed source enters the scheduler-based Rust resolver and produces the expected graph, diagnostics and explicit generic dependencies.
   - Root and nested operations are shown to use that path.
   - Semantic execution, preflight, proof processing, projection and storage are all counted.
   - Correctness and growth obligations hold. Intermediate milestones or unsupported errors do not establish complete coverage.
   - Python may remain for orchestration, reference comparison and tests, and contributes no production resolver semantics. The old resolver may serve only as an isolated migration oracle.
5. **Working boundary.**
   - Increments continue (I7 onward) toward this architecture, with an explicit migration and application-integration backlog.
   - Grammar, parser and external dependencies stay reference-only unless a demonstrated necessary change is separately scoped.
   - One implementer, one reviewer, focused checks, and no duplicate verification.

**Completion acceptance criteria.** These are added to the acceptance ledger as architecture rows. Added rows are not progress. Gate A remains the operator's checkpoint for authorizing further phases, but no gate or increment verdict establishes overall completion while any of these rows is open.

| Row | Criterion | Closing evidence |
|---|---|---|
| ARCH-1 | Every production resolution entry point, root and nested, runs on the shared scheduler and the canonical result graph | The entry-point inventory shows no production path outside the scheduler; route instrumentation on root and nested operations in the end-to-end suite |
| ARCH-2 | Each semantic operation has one production implementation; legacy duplicates, their caches and their adapters are retired | Every backlog item is closed or removed; legacy code is deleted or confined to an isolated oracle build that is not reachable from production |
| ARCH-3 | No retained execution restarts through the legacy route, and no hidden legacy or Python semantic fallback exists | A route audit test fails on any production fallback; the Python resolver is absent from the production path |
| ARCH-4 | Outcomes and causes come from the same execution, and explanations consume records without replay | The decision-record and projection tests across all migrated forms; no explanation path calls resolution |
| ARCH-5 | Shared proofs are not expanded per parent; projection and reporting are counted | Growth generators for fan-out, chains and shared tails within 4.5x on every counter, including projection, reporting and storage |
| ARCH-6 | Parsed GARNS sources produce the resolved graph, diagnostics and explicit generic dependencies end to end through the Rust resolver | An end-to-end suite from parsed source to graph, comparing graph, diagnostics and dependencies with the expected results |

## Assessment

The operator asked whether the implementation is taking too long, whether there is a design flaw, and whether the plan will converge. The answers rest on the two filed reviews ([targeted review](RustResolver-ConvergenceReview-2026-11-01.md), [second review](RustResolver-ConvergenceReview-20261101.md)) and on the review record.

- **Design.** There is no architectural flaw in the semantic core. Interned identities, shared pack slices, sequence deduction and ordering, H2 family matching, D5 indexing, the exact evaluator and memoized depth-counted recursion work and follow the plan (second review 4.1; targeted review Assessment). The defects are local and reproduced: matching decides a selection while a second traversal reconstructs its causes, and the two disagree (F1); one consumer projects type evidence as value evidence (F3); one environment lookup is quadratic (F2). The deeper gap is a missing specification. The principle is stated (P0-1 rule 1, RustResolver-Phase0-Log.md 161-167; VariadicTemplates-ImplementationPlan-DRAFT.md 847-849), but which operation, facet and probe nesting decide hard versus soft is left to "existing causal-context rules" (VariadicTemplates-DRAFT.md 331-332), so the implementation has been discovering it case by case (second review P1-1).
- **Time.** Phases 3 and 4 took about four hours of wall clock on 31 October (second review section 1). The problem is not elapsed time but the absence of an endpoint. The Phase 4 log has fourteen self-scoped continuation sections whose remaining-work lists did not shrink (second review 5.1). The replay used as evidence almost never reaches selection: 1 of the 1,701 replayed context-free queries passes through specialization selection, against 890 of the 28,460 recorded resolutions.
- **Convergence.** It is not established, and test counts cannot establish it. This work order makes it observable: frozen ledger counts, a causal table enumerated before any selection-contract code and accepted by the operator before Stage 3, budget and stall stops, and an operator decision at Gate A. The original proposal fixed measurement but left control with the implementer; this revision moves the control points to the operator.

## Objective and authority

Objective: reach Gate A of the [RustResolver implementation plan](RustResolver-ImplementationPlan-DRAFT.md) (Phases 2-3). First reproduce and contain the demonstrated defects (F1-F3), and make the causal failure rule a written, enumerated contract. Work after Gate A needs a separate operator decision ([Gate A decision](#gate-a-decision-operator)).

Keep the interned semantic identities, separate per-use provenance, shared pack slices, reusable evaluator, pure Rust resolver boundary and ordinary recursion unless a concrete experiment demonstrates a necessary change. The evidence does not justify restarting the resolver.

Authority order:

1. The operator's explicit instructions, including decisions recorded in `dev-docs/RustResolver-DecisionRequests.md`, and applicable repository rules.
2. The implementation plan with its section 2 authorities: the retained language rules (VariadicTemplates-DRAFT.md with its classification amendment; VariadicTemplates-ImplementationPlan-DRAFT.md sections 2, 3, 7 and 8), and for the existing language the Python promoted resolver at the Phase 0 baseline under R3, subject only to the listed R8 differences and the approved [P0-1 decisions](RustResolver-Phase0-Log.md#L159).
3. This work order once adopted, and its ledgers and causal contract once the operator accepts them at Checkpoint 1.
4. Review recommendations, and reference behavior observed for new variadic constructs, as evidence rather than independent authority.

On existing-language programs, Python behavior binds under R3 except for approved differences. On new variadic behavior it is evidence only, because the pre-variadic reference cannot exercise it. Keep direct semantic, identity, diagnostic and complexity tests alongside replay.

From the targeted review this revision adopts the reproduced defects F1-F3 and the repair directions for the selection contract and the environment. From the second review it adopts option 3(a) and (b) before any selection-contract code: the reference's rejection decisions are captured (Stage 1.2), and the table is enumerated and accepted at Checkpoint 1 before Stage 3. It departs from that review in four ways. Stages 2 and 4 change causal and environment code to contain the reproduced F1-F3 defects before the contract is accepted. Rust-side contextual comparison (option 3(c)) runs per slice during Stage 3 and in full after it, because it needs the Stage 3 decision record. Direct tests remain acceptance alongside replay, against option 3(d). Its option 2, narrowing Gate A to the hold's Phase 3 list now, becomes Stage 6 after Stages 1-5. This revision departs from the targeted review by putting an operator checkpoint between the defect containment and the selection contract.

## Adoption, checkpoints and decisions

| Point | Decider | What is decided | Inputs |
|---|---|---|---|
| Adoption | operator | Authorizes Stages 0, 1, 2 and 4 and the outstanding Gate 0 review; decides A-1 (budget unit and budgets), A-2 (executing configuration and who briefs and merges gate reviews), A-3 (evidence and reference host) and D-1 (`num-bigint`); optionally decides G-1 (variadic priority) now | this document |
| Checkpoint 1 | operator | Accepts or amends the frozen ledgers with their owning phases and closing stages, the causal contract (enumerated table, decision-record schema, Stage 3 slice list) and the Stage 5 record parts; decides D-2 to D-6 and any other open requests; sets the budgets for Stages 3, 5, 6 and 7; authorizes those stages | Stage 0 and 1 deliverables; Gate 0 verdict or status |
| Decision request | operator | Each numbered request in `dev-docs/RustResolver-DecisionRequests.md` | the request, with the continuation's recommended answer |
| Budget or stall stop | operator | Continue with a new budget, narrow the stage, or park it | the stopped stage's report |
| Gate 0 remediation | operator | Whether remediation runs, and its budget | the Gate 0 verdict |
| Gate A decision | operator | Whether and how Phases 4-7 continue, and G-1 if not decided at adoption | Gate A verdict, final ledger counts, measured effort |

Nothing in this work order authorizes Phases 4-7 beyond these Phase 4 seams: exact constants and type admission, D5 index expressions, H6 in value template arguments and pack elements if D-6 accepts it, the immediate-context failure seam (RustResolver-Phase3-Log.md 320-321; second review 5.3 option 2), and the guard and condition decisions recorded by Stage 3 slices 2 and 3. Any other seam is filed as a decision request, with the Phase 3 row that needs it, before work on it starts. The original proposal's Stage 8 is replaced by the Gate A decision.

## Scope and operating rules

The checkout is `/Volumes/projects/limbo/garns-wz` on the operator's Mac, member `garns`; Rust commands run in `garns/native`. The reviewed object is member commit `c46fa30` (parent `dd0e87a`, the review-era HEAD) with workspace root `be57e0e`; both are pushed, and the reviews' line numbers are valid against `c46fa30`. The ignored replay evidence still exists only in the Windows lane, under `D:\projects\limbo\garns-wz-variadic\garns\target\rust-takeover-01a19126` (RustResolver-Phase3-Log.md 259-264). The reference environment of record is that lane's `.venv` (Python 3.13.5, Lark 1.3.1, native parser wheel; RustResolver-Phase0-Log.md 192-193); this checkout has no Python environment that can import the reference. A-3 decides who copies the evidence and where every reference run happens. Use `gwz` for workspace-wide status and structural operations.

Records kept by this work order:

- `dev-docs/RustResolver-DecisionRequests.md`: numbered decision requests and the operator's decisions;
- `dev-docs/RustResolver-Continuation-Log.md`: checkpoints, one section each, tagged with the stage;
- `dev-docs/RustResolver-Continuation-Findings.md`: findings outside the authorized scope, each with evidence, impact, suggested change and whether it blocks the current work;
- `dev-docs/RustResolver-Phase3-Acceptance.md` and `dev-docs/RustResolver-Phase4-Acceptance.md`: the ledgers; rows owned by Phases 1, 5, 6 or 7 go in a Later phases section of the Phase 4 ledger;
- `dev-docs/RustResolver-CausalContract.md`: the causal contract.

Within the authorized stages these components may change:

- `native/resolver`, including its declarations and template interfaces, source tests, invariant tests, examples and synthetic golden fixtures;
- narrowly required `native/values` outcome and validity adapters and `native/syntax` borrowed-CST interfaces for approved behavior, each only after a concrete failing case and a feasibility check of the existing interface;
- `tools/template_parity.py` and narrowly scoped capture, replay and comparison helpers with their tests. Python behavior is instrumented only through wrappers installed at capture time and restored afterwards;
- the records listed above.

Reference-only: the Python semantic implementation, grammar, parser and PyO3 boundary, public graph API, backends and third-party dependencies. If a demonstrated defect there blocks a current requirement, file the failing example, its impact and the smallest scope change as a decision request before changing that component. State the exact files at the start of each step.

Do not install or upgrade tools, install a replacement wheel, repair the separately assigned `rust-split` tool, change workspace structure, add dependencies, revise public contracts or weaken a language requirement. The only exception is a Python environment for reference runs on the Mac, if the operator authorizes one under A-3. Commit, push, tag or merge only on the operator's instruction, through `gwz`. Preserve unrelated work in the tree.

Use synthetic examples. Generated captures, benchmark output and manifests go in the ignored `target/` evidence area with recorded SHA-256 hashes. Never commit generated output, private schemas or old repository history.

In new and modified C-style code, every control-flow body uses braces. Rust conditional sections use `cfg_if::cfg_if!` or enclosing platform modules; conditional attributes never attach to isolated imports or unbraced declarations, and attributes move with their declarations. Prefer syntax-aware checks that also inspect disabled branches. Physical file splitting happens at the end of the development cycle (RustResolver-ArchitectureReview.md 17-21), not in the middle of a repair.

Each step targets fewer than 500 changed lines. A step expected to exceed that is split, or the overrun and its reason are reported at the next checkpoint.

## Effort control, reporting and stopping

**Checkpoints.** Every dated section of the continuation log is a checkpoint and answers the report below; no other progress sections are written. A checkpoint is due at each completed step, at the end of each working session and at each stage exit, whichever comes first.

**Budget.** At adoption the operator sets the budget unit (A-1): working sessions (proposed), active hours or tokens. Proposed defaults: Stage 0, one working session; Stage 1, two; Stage 2, one; Stage 4, one. Budgets for Stages 3, 5, 6 and 7 are set at Checkpoint 1 from the frozen row counts.

**Checkpoint report.** Every checkpoint must answer:

1. For each ledger and closing stage, the counts by state (passed, failing, unimplemented, unverified, blocked) of the frozen rows, or of the Stage 0 draft before Checkpoint 1, and separately of the rows added since. Added rows never count as progress.
2. Each row state change since the last checkpoint, with its date, evidence and authority.
3. What remains failing, unsupported, pending or unverified in the current step, including reproduction tests still held back (Stage 1.1).
4. Any change of scope, assumption, reference version or acceptance criterion, and who authorized it.
5. Budget used and remaining in the adopted unit, plus active hours and, where the harness reports them, tokens since the previous checkpoint. These sums are the measured effort for the Gate A decision. Then the next bounded deliverable and its exit condition.

**Added rows.** A row added after Checkpoint 1 states its source, owning phase and closing stage in the checkpoint that adds it. An added Phase 3 row blocks its stage's exit and Gate A exactly as a frozen row does, unless the operator assigns it to a later phase by a dated decision.

**Stop rules.**

- **Budget:** a stage that reaches its budget without its exit evidence stops, files its ledger state and blocked rows, and waits for the operator. No stage that has not started may start meanwhile; stages already running continue.
- **Stall:** in Stages 3, 5 and 6, if the stage's measure does not exceed its highest earlier value for three consecutive checkpoints, the stage halts and reports to the operator. For Stages 3 and 6 the measure is the passed count among the frozen rows whose closing stage is that stage; for Stage 5 it is the count of records in the accepted parts whose outcome matches the approved expectation. Stages 2 and 4 are bounded by their budgets.
- **Reopened rows:** a row that a later observation reopens is reworked only under the decision that re-decides it, which names the stage and budget for the rework.
- **Counterexample:** if a Stage 3 slice cannot preserve semantics, caller separation and measured growth, record the counterexample and file a decision request before adding adapters.
- **Gate:** the plan's P0-P2 blocking policy applies, with at most two remediation rounds per gate. If blockers remain after those rounds, stop broad implementation, report the exact blocking requirements and evidence, and propose the smallest plan or scope correction. Do not begin a third sequence of fixes under a renamed milestone.

**Reporting discipline.** Report test methods, golden query results, replay queries and setup-diagnostic programs as separate quantities. Do not estimate completion from lines written, green test counts or time between test runs. Do not call an unsupported-service result a passed feature. Do not move a failing current-phase row to a later ledger; an owning-phase change needs a dated operator decision quoted in the row. Correct summaries without erasing evidence, date every log section, and append only.

**Review cost within this work order.** Gate 0 and Gate A each allow at most three review rounds, an initial review plus at most two re-reviews, of two peer-blind reviewers. That is at most six rounds and twelve reviewer reports, run serially under the operator's two-reviewer cap. For the whole plan through Gate C, the concepts precedent of eight rounds for three gates (Gate A four, Gates B and C two each) suggests ten to twelve rounds and about twenty reviewer reports.

## Work order

| Stage | Deliverable | Authorized | Dependencies and parallelism |
|---|---|---|---|
| 0 | Inventory, evidence import, records, dependency and rule-list inventory, draft ledgers; Gate 0 review started | at adoption | First. The Gate 0 dual review runs in parallel on its frozen object |
| 1 | Reproduction tests; reference rejection capture; causal contract with enumerated table, closure-case rows and decision-record schema; Stage 5 record parts | at adoption | After the Stage 0 inventory. Reproduction, capture and contract work may proceed together |
| Checkpoint 1 | Operator acceptance | operator | After Stage 1 exit; uses the Gate 0 verdict or its status |
| 2 | F1 containment, exhaustive facet projection, F3 fix | at adoption | After F1 and F3 reproduce and the Stage 1.3 table rows and rule-list owner are enumerated; cells may still be open. Does not wait for Checkpoint 1 |
| 3 | One authoritative selection record with rejection reasons, and its causal projection | at Checkpoint 1 | Builds on the accepted table, in the accepted slice order; the Stage 5 comparison tooling is built alongside slice 1 |
| 4 | Indexed binding-prefix repair (F2) | at adoption | After F2 reproduces. Coordinate shared environment edits with Stage 3 |
| 5 | Contextual comparison of the accepted record parts | at Checkpoint 1 | Uses the Stage 1 capture; per-slice comparisons during Stage 3, full comparison after it |
| 6 | Phase 3 closure against the frozen ledger | at Checkpoint 1 | After the services its rows need |
| 7 | Production measurements, Gate A object and Gate A review | at Checkpoint 1 | After the Stage 6 exit evidence |
| Gate A decision | Continue, narrow or park | operator | After the Gate A verdict |

Do not turn full Phase 4 Boolean and proof completion, or replay of all 28,460 historical records, into an unstated Gate A prerequisite. Do not demand completion of every historical contextual record before Gate A beyond the record parts the operator accepts at Checkpoint 1. Conversely, a current Phase 3 requirement is not passed merely because its dependency is labeled Phase 4: file the seam under the rule in [Adoption, checkpoints and decisions](#adoption-checkpoints-and-decisions), or keep that Phase 3 requirement and Gate A open.

When a Stage 5 observation contradicts an accepted table row, file a decision request. The affected Stage 3 rows return to failing or blocked until the row is re-decided.

## Stage 0 Establish the starting point and draft the ledgers

1. **Inventory.** Verify that tracked files under `native/` and `tools/` match member `c46fa30` (`git diff --stat c46fa30 -- native tools` is empty) and that the root is at `be57e0e`; record both HEADs and the untracked files. In `garns/native`, record `cargo check --locked --workspace --all-targets` and `cargo test --locked -p garns_resolver -p garns_values -p garns_syntax`: 140 test methods at the targeted review, and the second review's `--workspace` run on Windows also gave 140, with no tests from the PyO3 crate.
2. **Evidence.** Under A-3, copy the Windows evidence directory into this checkout's ignored `target/rust-takeover-01a19126/`: `programs.json`, `template-programs.json`, `template-records.jsonl`, `plain-batch.json`, `plain-rust.jsonl`, `plain-differences.jsonl`, `rust-core-latest.jsonl`, the pause manifests and the logs, as listed there on 1 November 2026. Record the SHA-256 of each file, and check the source manifest (SHA-256 `261e33da...`, RustResolver-Phase3-Log.md 259-262) against the tree. Regenerate only where A-3 says, labelled a regeneration with its own totals; regenerated totals replace the baseline below only when the operator accepts them at Checkpoint 1. Baseline quantities: 1,458 core programs with 0 differences; 28,460 recorded resolutions, of which 25,381 lie within the Phase 3 feature set; 1,701 context-free Phase 3 queries with 1,662 matches; 39 differences in the hold's classes (3 current-phase defects, 23 missing dependent projections plus 1 identity projection, 12 later-phase dependencies); 35 setup-diagnostic programs. Reprint the Stage 1.4 statistics with `tools/template_parity.py stats` and the record file's hash; the printed counts, not the table in Stage 1.4, are the baseline.
3. **Records and dependencies.** Create the records listed in [Scope and operating rules](#scope-and-operating-rules). Compare the Cargo manifests with plan section 4 (189-190) and Gate 0 decision 2 (RustResolver-Gate0-Checkpoint.md 101-104), and record the operator's adoption decision D-1 on `num-bigint` 0.4.8 (`native/values/Cargo.toml:9`, locked with `num-integer` and `num-traits`).
4. **Seams and rule lists.** List by file and line every construction of an `E_CONSTANT_UNSUPPORTED` diagnostic in `native/resolver/src/templates`: 20 at `c46fa30`, which is the 22 occurrences less the comparison at `reference_uses.rs:96` and the match arm at `reference_uses.rs:563`. List every `matches!` or equality test on a diagnostic code there that decides rejection, hardness or evidence. That includes at least `Substitution::can_reject` (`uses.rs:664-699`), its copy (`guard_uses.rs:111-130`), the admission codes in `bind_captures` (`specializations.rs:791-800`), the hard-code list at `reference_uses.rs:558-565`, the family-signature non-matches at `matching.rs:203` and `capture_patterns.rs:93-94`, the soft non-matches at `admission.rs:181` and `192`, and the code-to-evidence selectors at `source_binding.rs:251-257` and `532-541`, `index_uses.rs:107-118` and `pack_builtin_uses.rs:90-91`. Record the search commands so the counts can be repeated.
5. **Draft ledgers.** Seed the ledgers with one row per item of the approved acceptance list: plan section 6, VariadicTemplates-ImplementationPlan-DRAFT.md section 5 (5.1-5.9; its line 683 makes every draft case required), and VariadicTemplates-DRAFT.md's "Minimum acceptance examples" (392-411) and "Amendment-specific closure cases" (413-440). Add the hold table's rows (RustResolver-Phase3-Log.md 273-281), the three current-phase defects, one row each for F1, F2 and F3, and the R1/R2 dimensions reachable in Phase 3. Name the instrumented no-second-kind-retry case (draft 415-418) and the FieldsFrom fixture (variadic plan 5.8) explicitly. In the Phase 4 ledger, record the second review's P2-1 (the recipe eligibility domain) and NOT, mixed IMPLIES, recursive concepts and the other Phase 4 compositions; do not claim them complete from a few positive examples. In its Later phases section, add a Phase 6 row for the "no matching implementation" message text with its rejection reasons (R3/R6), unless the operator decides at Checkpoint 1 to move it into Phase 3.
6. **Owning phase and closing stage.** Propose both for every row, for acceptance at Checkpoint 1. The plan's phase list (plan 243-271) and the hold's map (RustResolver-Phase3-Log.md 266-291 and 318-328) control. Proposed defaults: variadic plan 5.2, 5.3, 5.7 and 5.8, the first two bullets of 5.5, and the bullets of 5.4 and 5.6 that do not run inside a condition are Phase 3. 5.1 is Phase 1 evidence already recorded, and 5.9 is Gate C. Every case evaluated inside a guard, a `requires` clause or a concept clause is a Phase 4 row, with a Phase 3 seam row where a Phase 3 requirement needs it; this covers `pack_length` in guards (variadic plan 734) and a supplied family's failing `requires` clause (782). H6 in value template arguments and pack elements is proposed as a Phase 3 bridge row on the basis of RustResolver-Phase3-Log.md 320-321, against the plan's Phase 4 placement of H6 (plan 259); that departure is decision request D-6. Pack graph views and `template_requirements` (5.5) are Phase 6.
7. **Gate 0.** Start the outstanding Gate 0 dual review on its frozen object (RustResolver-Gate0-Checkpoint.md 15-24, commits `6dd92bc` to `6f7fa8e`) with two peer-blind reviewers on the plan's Consistency and Safety axes (plan 297), in parallel with the rest of Stage 0. The operator, or a session named under A-2 that did not implement the reviewed object, writes the reviewer briefs and merges the verdict; the implementer supplies the frozen object and an evidence index. Gate 0 remediation starts only when the operator authorizes and budgets it.

Each ledger row records: a stable ID (`P3-001`, `P4-001`, ...); the source item it implements (document and line); the controlling rule or decision; owning phase; closing stage (2, 3, 4, 5 or 6), fixed at Checkpoint 1; concrete source shape; expected value or exact diagnostic and position; required pending and recheck behavior; the named test or golden query, whose name contains the row ID or which the row cites by exact path and name; state; evidence location; closure condition; and a dated history of state changes with evidence and authority. Valid states are passed, failing, unimplemented, unverified, blocked by a named service, and blocked by decision request D-n. A blocked row is not a passed row. Rows are append-only.

Do not shrink denominators, remove unsupported rows, regenerate expected output to match Rust, or change a requirement to make a row pass. New rows cite a requirement or the invariant they expose.

Exit evidence: the inventory and evidence hashes are recorded; the records exist; the draft ledgers exist with row totals by phase and closing stage, and for each seeding source the number of items and of rows mapped to them, with any unmapped item listed; D-1 is recorded; the Gate 0 review is running or finished.

## Stage 1 Reproduce the defects and write the causal contract

**1.1 Reproduction tests.** Add the complete synthetic sources from the targeted review as direct tests before changing the implementation. Use the existing source and session helper where appropriate. Hold each reproduction test behind `#[ignore]` with its row ID, or in a separate test target, until its stage closes it; run those tests by name in every checkpoint and count them separately. A row passes only when its test runs in the normal suite.

| Case | Baseline defect | Required final behavior |
|---|---|---|
| F1 (targeted review 52-90) | Adding a second provably inapplicable specialization changes an independent missing-member error into a successful outer fallback | Both variants, and candidate-order permutations, produce the same hard `E_MEMBER` at the authored missing-member access |
| F2 (92-133, generator at 100-110) | Two groups of distinct earlier defaults produce sixteen times the causal lookup work for four times the input | Correct result, with construction, semantic lookup, causal lookup and retained-state growth within R1/R2 |
| F3 (135-172) | A family-signature proof uses general value evidence instead of type evidence | The fixed-signature missing-member example stays hard; each evidence facet projects to its matching property |

**1.2 Reference rejection capture.** Run on the host A-3 names. The reference revision is the Python frontend at member `c46fa30`, unchanged since `239197f`. Extend the capture in `tools/template_parity.py` so that each outermost record also carries:

- the reference's new `candidate_rejections` and `selection_trace` entries added during the call, recorded the way new diagnostics already are (`tools/template_parity.py:137` and `150`);
- one event per rejection-permission decision, from a wrapper on `SubstitutionContext.can_reject` only (`garns/frontend/substitution_context.py:66-73`), so that a `reject` call yields one event rather than two. Each event records the decision; the active interface nesting and current token; the failure type, taken from the exception being handled at the call site; its normalized dependence tokens; the construct and source location of the call site; the candidate being tried and the construct that opened the innermost speculation, taken from a wrapper on `begin_effects` (`substitution_context.py:28-51`); and the outermost record it belongs to.

The second item is required because the reference deletes log entries written inside a speculative check that is later rolled back: `begin_effects` is opened over both logs at `garns/frontend/specialization.py:293-295` and `garns/frontend/concepts.py:20-24`. Before the full run, prove the extension on four synthetic existing-language programs: a permitted dependent rejection, an independent hard failure with an unused dependent sibling, one semantic instance under two callers, and a nested boundary. Note in the contract the successful-validity causes, needed under negation, that a permission capture cannot see. Normalize tokens and identities deterministically. Validate the instrument: the reference's semantic results are unchanged by instrumentation, repeated recordings are identical, and a deliberately changed or dropped row makes the comparison fail. Then run the capture and summarize the decisions by construct, boundary, decision and failure type. This is evidence for the table, not a new baseline.

**1.3 Causal contract.** Create `dev-docs/RustResolver-CausalContract.md` with the following parts.

- **Principle.** Only an actual-argument-dependent failure in an allowed immediate context may reject a candidate. Independent errors, reached selected-body errors, ambiguity, cycles, resource failures and unsupported semantic services keep their hard behavior. Mandatory independent-sibling validation still applies after a dependent failure.
- **Enumerated table.** Fix the rows before filling any cell: one per Phase 3 ledger row that involves candidate rejection, pending behavior or a failure boundary, plus one per fail-closed seam and per code test from Stage 0 step 4, each linked to the ledger row that owns it. Columns: the operation and property inspected (kind, type or signature, value or equality, sequence shape, interface validity, member selection); the semantic outcome (success, candidate rejection, pending obligation, hard failure); the permitted source of dependence and a contrasting closed or independent case; the immediate-interface or selected-body boundary and the diagnostic origin; the effect of repeated calls, caller changes and pending-to-concrete binding; the controlling rule and test; and the reference observation from 1.2 where one exists. Record the row count. It is frozen at Checkpoint 1 and changes only by a dated operator decision.
- **Closure-case rows.** Create the Stage 3 closure cases as ledger rows now and assign each to a slice before Checkpoint 1.
- **One owner for rule lists.** A single definition owns the code tests from Stage 0 step 4. Stage 2 implements it as one Rust definition that reproduces the current lists unchanged; changes to their contents wait for Checkpoint 1.
- **Facets.** The six evidence facets are an implementation vocabulary, not language axioms. Keep a distinction when a language rule, a P0-1 decision or a reproduced case requires it, as F3 does for type versus value. Distinguish type from payload, length from element value, and successful validity from failure where a row requires it. A facet that no row ties to an approved rule, and that the 1.2 capture never exercises on existing-language constructs, is filed as a decision request to remove it rather than kept or removed by default.
- **Decision-record schema** (operator's proposal, 1 November 2026). Each selection records its outcome (primary, selected specialization, pending, no implementation, ambiguity or hard failure), the captures with the input paths that supplied them, and for every rejected candidate a structured entry: the candidate, the stage that rejected it (pattern, admission, non-deduced replay, guard or ranking), the decisive reason code, its position and the inputs it depended on. The schema must be able to render the reference's `candidate_rejections` entries (`specialization.py:273-279`), its `selection_trace` entries (416-421) and the reasons it joins into its "no matching implementation" message (401-406). Phase 3 compares candidate, stage and reason category; rendering Python-compatible text is the Phase 6 row from Stage 0 step 5.
- **D-2, speculative visibility of decision records.** Option (a): records are immutable facts stored with the memoized selection, and reports later list only selections reached by committed resolutions. Option (b): the transactional logs with exact rollback that plan lines 177-178 describe. Option (a) departs from the plan's stated mechanism and needs the operator's approval.
- **Stage 3 slices,** proposed as a closed ordered list, each with the ledger rows that close it and the work generator its growth bound is measured on. Slice 1 is unguarded matching plus primary fallback: one traversal in `Store::match_at` with an optional path recorder, the `InputPath` interner moved or injected from `Session.guard_proofs`, and rejection causes taken from that traversal, closing F1 and its permutations. Slice 2 is conditions: one cache for condition results and condition proofs under their shared key of node, scope and environment (`resolve.rs:48`; `guard_proofs.rs:46-49`). It is proposed because the hold names those two caches as an unproven cache and boundary combination (RustResolver-Phase3-Log.md 343-346), and the contract may drop it if no row needs it. Slice 3 covers defaults, admission, non-deduced replay and guards. **Active mechanism, amended by D-28 on 1 November:** retained async/contextual-frame execution produces canonical outcomes and causes together; retain differential checks during migration. D-3 originally offered seeded authoritative execution or a seeded re-run and approved the latter; that production exception is superseded by D-28. Slice 3 remains a redesign with unchanged row coverage and growth obligations; no new numeric budget follows from this mechanism amendment.
- **Decision requests.** File a request for every conflict between observed reference behavior and the approved principle, every inconsistency within the reference, and every proposed difference from baseline behavior on an existing program. Group requests by construct and rule so that one request decides a class of observations. Each request states both outcomes, the evidence, the affected rows, the R8 or P0-1 route, and the continuation's recommended answer. Deliver requests in checkpoint reports unless a stage is blocked. The continuation proposes; the operator decides. Until a request is decided, its rows are blocked by it.

**1.4 Stage 5 record parts.** Define the Gate A contextual population as filters over the fields of the Stage 1.2 capture, implemented in `tools/template_parity.py`, and print every part with its denominator before any Rust replay, reconciled with the imported records file. Contextual records are those with bindings, frames or speculation whose touched features lie within the Phase 3 set (`tools/template_parity.py:51-56`). Print them in four parts: speculative records whose innermost speculation was opened by specialization selection; speculative records whose innermost speculation was opened by a `requires`, `supports` or concept probe; non-speculative records with bindings; and records whose only context is active frames. Decision request D-4 chooses which parts, or which subsets such as records touching `select` or `match_family`, belong to Gate A; the rest are reported as measured quantities, not exit conditions. Proposed default: the first part, plus the records of the third and fourth parts that touch `select` or `match_family`. The phase sets and class predicates are hashed at Checkpoint 1 and change only by operator decision. File D-5, the measurement host or hosts for Stage 7.

Baseline statistics from `..\.venv\Scripts\python.exe -B tools\template_parity.py stats target\rust-takeover-01a19126\template-records.jsonl`, run in the Windows lane on 1 November 2026, unverified here until Stage 0 step 2 reprints them:

| Recorded resolutions | Count |
|---|---|
| All | 28,460 |
| Within the Phase 3 feature set | 25,381 |
| Contextual within the Phase 3 set (25,381 less the 1,701 context-free) | 23,680 |
| With bindings | 7,472 |
| With active frames | 26,582 |
| Speculative | 5,855 |
| Passing through specialization selection | 890 |
| Passing through family matching | 17 |
| Selection queries in the 1,701-query context-free batch | 1 |

Exit evidence: the reproduction tests reproduce their defects and are held back as 1.1 requires; the capture extension has passed its four-program proof and its validation and has been run; the causal contract exists with its row count, closure-case rows assigned to slices, decision-record schema, slice list and generators; decision requests D-2 to D-6 are filed; the four parts are printed with their denominators.

## Checkpoint 1 (operator)

The operator receives: the frozen ledger totals by phase, closing stage and state; for each seeding source, the number of items and rows mapped to them, with every unmapped item and every row whose owning phase departs from or is not covered by the Stage 0 defaults; the causal table with its row count; the decision-record schema; the Stage 3 slice list with its rows and generators; the four contextual parts with their counts; the open decision requests with recommended answers; the Gate 0 verdict or status; the effort used by Stages 0, 1, 2 and 4; and proposed budgets for Stages 3, 5, 6 and 7 derived from the row counts.

The operator accepts or amends these, decides the requests, sets the budgets and authorizes Stages 3, 5, 6 and 7. None of those stages starts before this checkpoint, apart from the capture work already done in Stage 1.

## Stage 2 Contain incorrect behavior and unify facet projection

In `templates/argument_uses.rs`, stop using the joined evidence of all actual arguments (`argument_uses.rs:250-255`) as the explanation for primary fallback when several candidates exist (`291-295`). Use the rejection decisions the code already computes at `c46fa30`; Stage 2 adds no new decision representation. Where those decisions are not representable, report the existing explicit unsupported condition and keep the row open.

Centralize projection of an argument-use facet behind one operation with an exhaustive match, used by every consumer:

| Facet | Property |
|---|---|
| Value | `evidence` |
| Kind | `kind_evidence` |
| Type | `type_evidence` |
| Validity | `validity_evidence` |
| Shape | `shape_evidence` |
| Member | `member_evidence` |

Replace the catch-all mapping in `capture_uses.rs:153-157`, keep `guard_proofs.rs:246-253` consistent, and route every code-to-evidence selector listed in Stage 0 step 4 through the single Rust definition from Stage 1.3. Test each property with distinct evidence tokens, then run F3's source case. Do not fix hard or soft behavior by widening a code list or by tagging every supplied argument as causal.

Exit evidence: the F3 row passes; F1 no longer silently succeeds; the normal test suite passes; the context-free replay is unchanged at 1,662 of 1,701 with the same 39 query indices and no new unavailable rows; the count of fail-closed seams has not increased without a table row naming the new cell. A remaining unsupported F1 path is marked incomplete and proceeds to Stage 3.

## Stage 3 Make causal explanations follow authoritative decisions

Implement the decision record to the accepted schema, in the accepted slice order. The authoritative operations keep their explanations where they make their decisions: deduction, ordered defaults, admission, non-deduced replay, guard evaluation and ranking. Recording only `Store::deduce` is insufficient, and re-running those operations later to infer their causes recreates the current drift.

**D-28 implementation order and boundary.** Start with a bounded production vertical slice led by `g6au_slice1`, with the retained runtime supplied by `async_scheduler_probe`. Name its production operation and unmigrated paths before editing. This increment may change `native/resolver` template execution, associated tests/parity tools and documentation; grammar, parser and dependencies remain reference-only. D-7's separate Gate 0 work keeps its existing scope. Retain old/new differential checks while migrating each operation; the prior path is a comparison oracle, never an override of the authoritative result.

Retain continuations and contextual frames across waits and resume them without restarting completed prefixes. Preserve LIFO execution, ordered default visibility, mandatory known siblings, matching/admission/ranking and current caller projection. Treat scheduler `Poll::Pending` separately from a completed semantic pending outcome. Enforce D-20 before committing a winner, ambiguity or selected-body execution. Test contextual cycles, failure/cancellation retirement, shared fan-in and cold/warm caller order, counting queue/join maintenance and retained state as well as semantic work. The independent 18-test debug/release probe and its 65,536-node fixtures establish feasibility only; the production generators and closure cases below remain the acceptance evidence.

**First bounded handoff, 1 November 2026 (G6AU-D28-I1).** The first production route covers atomic scalar module-specialization captures, value defaults, builtin-type admission, non-deduced scalar replay and evaluated candidate guards. Eligibility is checked before creating tasks; ineligible applications use the legacy route, while a migrated execution never restarts that route after partial execution. At this checkpoint, primary requirements, general member/alias/support/concept evaluation, packs, structural/family admission, type defaults and metadata-bearing forwarding remained on the legacy path. The root independent review is **GO for this bounded integration and the next primary-requirement increment**, with the frozen object and final results recorded at G6AU-D28-I1. Full slice 3 and formal Gate A remain open.

The operator subsequently authorized continuing implementation in G6AU after the narrow integration review clears; that review has now cleared. Proceed within the same atomic scalar domain to **module primary evaluated requirements: the `requires all` entry guard first, then the primary-fallback requirement**, recording the authoritative outcome, causes and pending obligation. A false entry guard gives E_TEMPLATE_REQUIREMENT before candidate work. An unknown entry guard still permits mandatory candidate/default independent validation, including hard independent failures, while preventing a definitive winner, body or ambiguity until the entry obligation is resolved. Evaluate the fallback local requirement only after all registered candidates reject and the primary body is eligible. D-19 changes that false fallback case to E_NO_SPECIALIZATION; a primary-only or zero-candidate false requirement remains E_TEMPLATE_REQUIREMENT, and declaration-only exhaustion does not evaluate an unreachable local guard. Preserve D-20's pending/recheck rule. The implementer confirmed no narrower prerequisite for this domain. Keep differential controls, counted production work and per-caller projection; record any unsupported route explicitly. This continuation is already authorized under D-28; do not request the same approval again. Broader services, full Phases 4-7, and Gate 0 findings outside D-7 are not part of this increment.

**Accepted handoff (G6AU-D28-I2).** The atomic primary-requirement work above has bounded root-review GO. The continuation log records its accepted object, the earlier broad native runs, the targeted observer repair checks and final differential evidence separately. The single positive supports guard was proposed at that checkpoint; the subsequent I3 authorization below starts that work. Full slice 3, Gate A, the 458 historical contexts, X-5's broader registration-cache repair and Gate 0's separate findings remain open.

**I3 task brief (G6AU-D28-I3, 1 November 2026), now accepted within its bounded form.** The operator explicitly said “we can proceed with next slice.” The implemented form is one positive whole `supports(bareLexicalModule[atomic arguments])` **candidate guard**, with an I2-eligible, evaluated-only child and parent/child selections on the same scheduler. The child's authoritative result and canonical causes are retained and projected through the current caller context. General member/qualified operands, compound/negative/nested supports, candidate-local child declarations, concepts and structural forwarding remain on existing routes; an eligible inner component can still migrate under a legacy outer operation. Generic runtime cycle/deep-chain checks are mechanism evidence, not production nested-support coverage. G6AU-D28-I3-C1 records the precise source tests, growth bounds, final observer delta and independent GO.

The I3 component boundary was `native/resolver` execution and projection, associated tests/parity tools and these records in G6AU. Grammar, parser and dependencies remain reference-only; X-5's broader registration-cache repair remains separate and I2's registration eligibility boundary is preserved. `g6au_slice1` led implementation, `g6au_stage6_cases` supplied focused tests, `review_context` performed read-only source review, and the root reviewer independently validated the frozen object. Bounded I3 GO does not close the acceptance ledger, historical contexts or formal Gate A and does not authorize a commit.

**I4 task brief (G6AU-D28-I4, 1 November 2026), now accepted within its bounded form.** The operator said “Okay. Proceed” to nested positive-support migration. Continue autonomously from committed member `3649a2d4982800d8d30ce8ed91dcde04dc9c6d7a` and workspace `afc0547238ffa080bd3810fe90da456316f8201c`. The deliverable is nested execution of the existing positive atomic support form on the shared runtime, covering deep/shared graphs, contextual cycles, symbolic termination, pending/rebinding, hard and dependent failures, reliable retirement and measured growth. The implementation lead and test owner must state the exact admitted source forms and exclusions before claiming coverage. Preserve authoritative outcomes/causes, current caller boundaries, LIFO and batching, mandatory known siblings, the distinction between scheduler waiting and semantic pending, and existing resolution semantics.

**Confirmed I4 source contract.** Recursively repeat I3's whole positive `supports(bareLexicalModule[atomic scalar arguments])` candidate guard. Primary requirements remain evaluate-only, with the existing atomic formation/default/constraint rules; compound, member/qualified and concept forms and candidate-local child declarations remain excluded. A family with no candidates and neither an entry nor a fallback requirement is also currently ineligible, even as a plain atomic leaf. Iterative preflight certifies the entire reachable source closure before creating tasks, including unsupported edges leaving a cycle. Same-instance cycles remain hard; symbolic outcomes terminate as completed semantic pending. Required independent slots/replays remain mandatory, and guards are demanded only after no definite rejection or hard result remains. No partial legacy restart is allowed.

Child lookup consults reusable completed results and existing same-run jobs before applying the configured depth limit to new jobs. Existing jobs retain their original context/depth; same-run sharing of an already-failed contextual producer is allowed, without a minimum-depth scheduling guarantee. Contextual expansion-limit failures are non-reusable across independent roots, which can replace the affected records and retry; do not generalize that treatment to every resource diagnostic. Cycle retirement resumes ordinary continuations and preserves authored error ordering. Accepted evidence and its limits are recorded at I4-C1; root GO covers this bounded form and frozen object.

I4-D1 records a confirmed additional growth defect on committed I3: many parent guards sharing a child with many rejections repeat failure projection quadratically. The root assigned bounded reuse of the canonical combined failure proof within I4's authorized shared-support growth work. Preserve semantic causes and caller projection, re-run that exact generator after repair, and make no global complexity claim. The prior I3 measurements remain valid for their measured shapes; they did not cover this one.

**Accepted handoff (I4-C1), bounded root GO.** The final 152-input object preserves production/observer code from the previously reviewed object and changes only three tests. The root independently passed 313 native debug tests across 36 targets with five existing holds, and 169 targeted release tests across 17 targets with four existing holds; neither run had a failure. Nineteen new and 23 prior focused tests pass. The root also passed 104 Python tests, reran all 29 historical mutation controls and verified all 202 review evidence pins. The original four semantic holds and debug clock hold remain. Corrected propagation probes now repair both I4-D1's shared negative-child defect and I4-D2's ambient success/failure proof-growth defects on their pinned generators. The new production growth suite checks 61 counters; an independent actual legacy-consumer probe adds causal environment/evidence work for 63 counters, all within 4.5x at N=256/1,024. Zero repeated retained execution does not imply zero final legacy hard-caller projection. Historical replay reconstructs three of the fixed 458 records, leaving 455 unavailable; separate retained causal proof remains unavailable for one of the three. Preserve the older discovery checkpoints and all unavailable classifications. None of these bounded results establishes global resolver complexity or closes a formal acceptance row.

Historical replay of the fixed 458 contexts progresses in parallel under Stage 5. Keep their record identities, predicates and denominator; source-fixture comparisons do not substitute for reconstructed per-use contexts. Concepts follow after I4 review as later work; do not migrate concepts in this increment. Editable components are `native/resolver`, its tests, associated parity tools and documentation in G6AU. Grammar, parser and dependencies remain reference-only; X-5 and Gate 0 remain separate. `g6au_slice1` leads production work, `g6au_stage6_cases` coordinates source/growth tests, and the root reviewer validates the frozen result independently. I4 has bounded root GO; source restrictions, unconverted paths, historical unavailable records and formal gate work remain explicit at I4-C1. This handoff dispatches no new implementation phase and introduces no new operator approval hold. Existing acceptance states remain unchanged; earlier no-commit notes describe their historical checkpoints, while the committed starting point above is now authoritative. No new commit is part of this task brief.

**Active I5 task brief (G6AU-D28-I5, 1 November 2026).** The operator has subsequently authorized concept migration and parallel historical replay expansion, and requested autonomous continuation. Start from clean committed member `ef3da9dcf0bb994aa6ebdd4fe40c24aa3533e38e` and workspace `58be3427cdf45d2dddebee974811e04b5a02bee1`. These commits preserve accepted I4; they do not include or accept I5. Deliver a bounded migration of existing concept evaluation onto the shared retained runtime, preserving language semantics, defaults, symbolic outcomes, contextual cycles/failures and caller-specific causes. Before broad implementation, the lead must record exact admitted source forms, dependencies and exclusions; the general authorization is not a claim that every concept/reference path is implemented.

Editable components are the G6AU native resolver, focused tests, associated parity/replay tools and these records. Grammar, parser, dependencies and Python resolver semantics are reference-only. Preserve pre-execution eligibility, authoritative execution records, shared scheduling, LIFO/batching, mandatory independent checks, semantic pending versus scheduler waits, and existing selection/caller rules. Keep unsupported routes explicit and do not fall back by restarting legacy execution after partial retained work. Establish focused semantic/default/pending, depth, sharing, contextual-cycle/failure-retirement and proof-growth evidence for the admitted domain; include environment/evidence and final-consumer costs, the unchanged 4.5x fourfold-size threshold and cold/warm controls. Independent source and frozen-object review precede a bounded GO; no new operator approval hold is required for this authorized work.

In parallel, expand source/context reconstruction of the original 458 records without changing identities, predicates or denominator. Start from I4's three matched/455 unavailable, with one of the three retained causal recipes still unavailable. Do not use supplementary concept source tests as historical matches or treat unavailable facts as successful observations. `g6au_slice1` leads implementation, `g6au_stage6_cases` supplies focused tests, `g6au_stage5` owns replay/observation, and independent source/growth reviewers and the root validate the result. The proposed source contract is recorded below; implemented coverage, evidence and I5 acceptance remain pending. Full slice 3, Gate A, X-5, Gate 0 and all existing holds retain their states; no acceptance ledger change or commit/push is part of this brief.

**Proposed I5 source contract (I5-S1), not yet proven.** The lead's bounded form uses fixed tagged atomic concept/module families with I4's scalar builtin constraints, value defaults and scalar replay. Concept bodies and migrated condition positions allow explicit `evaluate` over scalar expressions containing bare lexical concept applications, `supports` over bare lexical module or concept applications, and Boolean `and`/`or`/`not`/`implies`/grouping with existing short-circuit and validation behavior. Bare defaulted `Enabled`, scalar recursion such as `Countdown[N - 1]` and concept/module-support graphs are intended cases. Selection and concept value are separate shared producers; a false concept value is distinct from invalid support, and pending selection blocks body entry. General member/qualified/family-formal paths, packs, structural arguments and concept calls inside default formation stay preflight-excluded. No partial legacy retry is allowed. The root has accepted this as a scope refinement; supported-route values-crate feasibility and implementation evidence remain pending, with dependencies reference-only.

Preserve the accepted Rust hard selected-concept-body boundary in I5, as the root directed after the comparison. [Finding X-6](RustResolver-Continuation-Findings.md#x-6-named-concept-boundary-expectations-1-november-2026) now records a confirmed pre-existing scalar parity defect as well as conflicting P4-019/TEMPLATES.md versus P4-037/T-C29 expectations: captured text failing inside `Positive[K]` rejects the consumer candidate in Python `521a8b0` but is hard in Rust `ef3da9d`; written text is hard in both. Preserve that current Rust behavior for migration compatibility without calling it full reference parity, an approved permanent divergence or a settled language rule. The broader list/index/structural routes remain excluded, but the measured defect is not confined to them. The finding does not authorize a separate semantic repair or block the bounded I5 migration under this explicit direction. Keep implemented coverage distinct from the planned form and leave all acceptance states unchanged.

**I5 growth accounting (I5-D1).** [Finding X-7](RustResolver-Continuation-Findings.md#x-7-pre-existing-pairwise-ranking-cost-on-pending-concept-candidates-1-november-2026) confirms pre-existing quadratic pairwise ranking on a legal O(N)-sized pending `Common` source: cold `ordering_pairs` grow 32,640 → 523,776 and `pattern_steps` 131,072 → 2,097,152 at 256 → 1,024 candidates on both I4 and preliminary I5. Report this work explicitly. Separate fixed-width fanout controls meet 4.5x across 71 counters, and retained runtime/proof work scales approximately fourfold, but the coupled varying-width workload is not linear. No ranking repair is authorized. The finding blocks a global linearity claim, not bounded migration by itself; final I5 acceptance remains pending the separate same-driver mixed-cycle and diagnostic-origin checks.

**Current provisional handoff (I5-C1).** The pre-fix `3b3880bf...` 173-input object has 353 root debug passes/five existing holds, 261 targeted release passes/four existing holds, a 30-test focused freeze and 69 independent semantic/warm probes. A distinct-cycle-component collision originally gave four wrong code/location observations. I5-C2 records its completed identity repair: the 31st focused regression passes all 32 observations, with independent bounded review and nine source pins verified. This repair postdates the full-suite freeze; broader verification was not repeated. The primary comparator also incorrectly accepts a top-level `unsupported` marker on an otherwise valid pending row as an approved difference with matched causes; supports handles it correctly. Stage 5 records the reproduction, and a targeted repair remains required. Do not mark I5 accepted from the earlier results; I5-C2 records the focused follow-up verdict and quota-driven stop. I5-C1 records the implemented source exclusions, including the distinction between excluded retained child-call argument syntax and later admission of already-formed atomic terms. [X-8](RustResolver-Continuation-Findings.md#x-8-excluded-legacy-conceptmember-argument-value-proof-1-november-2026) records the pre-existing direct legacy Value-proof limitation; the passing Parent-guard bridge is a separate supported consumer. Historical nine-of-458 reconstruction is currently an I4-plus-observer result awaiting integrated refresh. Preserve all unavailable cases, X-7's ranking failures, existing holds and ledger states; no commit or scope expansion follows from this handoff.

The internal record makes these distinctions available without prescribing a public API or a particular Rust enum:

| Part | Required information |
|---|---|
| Selection outcome | Primary, selected specialization, pending, no implementation, ambiguity or hard failure |
| Bindings | Selected semantic environment, captures and the input paths supplying them |
| Rejection reasons | For each rejected candidate: the rejecting stage, the decisive reason code, its position and the inputs it depended on |
| Decision causes | The facts sufficient for this outcome, including relevant admission, guard and ranking decisions |
| Failure boundary | Argument formation, immediate interface or reached body; intrinsically hard failures keep that classification |
| Diagnostic origin | Stable definition or source anchor and any per-use positioning requirement |
| Deferred work | The obligation and semantic inputs needed for concrete rechecking |

For primary fallback, justify every rejected candidate with its decisive failure, not every operand visited before it. Continue mandatory independent-sibling validation separately; choosing a rejection witness never permits skipping a hard error. The record carries the reasons the reference joins into its "no matching implementation" message (`specialization.py:401-406`); the Rust message at `specializations.rs:735-743` gains that text under the Phase 6 row unless the operator moved it into Phase 3.

Reuse the existing interned `InputPath`, recipe interner, evidence DAG, shared binder schedule, capture slices and lazy projection machinery. Make `selected_context_use` consume the retained result instead of deducing the selection again. The old proof walk may serve temporarily as a comparison oracle but must never override the authoritative result. Canonical recipes may contain semantic identities, property paths and shared recipe IDs, but never a previous caller's token, `UseId` or fully positioned diagnostic. Instantiate them through the current caller's use environment and boundary. Include semantically significant modes in semantic cache keys only where those modes affect the result, and keep caller-specific interpretation in the use layer. Preserve authored-reference identity separately from canonical comparison identity. An alternative structure is acceptable if it satisfies the same invariants and requirements.

Count recipe construction, projection, cache work, decision-record entries and retained storage. Store one record entry per candidate per memoized selection, with no extra matching passes. Do not copy full environments or prior causes at each recursion level, expand a shared DAG into a tree, or replace a shared pack tail with a fresh array.

After each slice, run the Stage 5 comparison on the records of the accepted parts that the slice's rows cover, and report matched over total in that checkpoint.

Closure cases for the current-phase subset, created as ledger rows in Stage 1.3:

1. No candidates, one rejection, several rejections, one viable specialization, several viable candidates with a unique winner, ambiguity and no implementation.
2. Decisive supplied input versus decisive closed input with an unused supplied sibling; fixed declared type or signature versus varying value.
3. Adding, removing or reordering a candidate provably inapplicable to the call, or replacing an argument unused by the decisive failure with another valid argument, changes no unrelated hard or soft classification.
4. Written scalar or default versus an already formed captured element; empty, one-element and many-element packs; shared tails and nested constructor captures.
5. Non-deduced success, mismatch, pending result and hard body failure; deferred applications, expansions, family completion and indexing rechecked when concrete.
6. The same semantic instance through distinct callers, soft then hard and hard then soft, warm and cold repeats, distinct capture sites and nested immediate contexts, with caller positions and cleanup preserved.
7. Selected-body errors, ambiguity, cycles, budget exhaustion and unsupported services stay hard, and failed work never becomes a cached success.

Exit evidence: every row of every accepted slice passes, including rows added to a slice after Checkpoint 1; F1 shows its final behavior; decision-record entries number one per candidate per memoized selection on the closure cases; work counters grow at most 4.5 times per fourfold increase (plan 79-82) on each slice's named generator; each slice's comparison shows no mismatch outside an approved difference or a filed decision request.

## Stage 4 Repair first lookup of binding prefixes

Use the F2 source generator from the targeted review, keeping both groups of defaults so that each second-group default first looks up a different earlier formal. Test direct application, application inside a probe, and formal constraints and nested family signatures that read the prefix (`source_binding.rs:564`).

The binder's own hash map (`binder.rs:38` and `47`) never reaches the lookups that matter. Defaults are formed through the prefix environment (`source_binding.rs:207-213`, extended one binding at a time at `261-265`), and formal names are looked up through `Store::binding` (`resolve.rs:285`) inside resolution memoized on node, scope and environment (`resolve.rs:225-254`). A purely binder-local index therefore cannot fix F2 without hidden state under unchanged environment IDs. Build the index into `Store` and `Uses` lookup, keyed by environment, for example an append-only index per binding chain filtered by prefix position, which keeps every published environment ID immutable. Run the feasibility experiment on that design first. Add no dependency and do not start a repository-wide environment redesign without demonstrated necessity and the operator's authorization.

Preserve earlier-only visibility, caller scope for written actuals, shadowing, the local-layer meaning of `Store::bindings`, immutable environment IDs, separate use provenance, explicit-use precedence over projected fallback, and binding-specific lazy decoration. Do not collapse equal terms' uses, mutate a published environment ID, flatten every prefix, eagerly decorate all bindings, or re-form captured elements.

Add semantic lookup accounting equivalent to the causal `environment_steps`. Count index updates, node visits, index entries, copying and decoration work, not only logical lookups. Keep the repeated-symbol test and add distinct present and absent symbols, oldest and nearest bindings, nested shadowing, and decoration before and after extension.

Run the plan's 256 and 1,024 total-formal sizes and the reproduced 512 and 2,048 total-formal case. A fourfold increase must stay within the plan's 4.5 times work and 6 times coarse timing bounds (plan 79-82). A different expected-growth model must be documented under the plan, never introduced by changing a test threshold.

Exit evidence: the F2 row passes with its correct result; semantic and causal lookup, index construction and retained state stay within 4.5 times work and 6 times time per fourfold increase at 256 to 1,024 and 512 to 2,048 total formals; visibility, identity and provenance tests pass.

## Stage 5 Measure causal behavior with contextual replay

Compare the record parts accepted at Checkpoint 1 against the Stage 1.2 capture. On the Rust side, use the Stage 3 decision record and a phase-scoped recorder of rejection-permission decisions at the `can_reject` call sites, normalized the same way as the capture. Prefer replay from the source operation that establishes the context. If direct contextual reconstruction is needed, show that it preserves binding uses and boundaries, not only semantic term identities.

Compare representation-independent outcomes: hard, soft and pending behavior; selections and rejection entries by candidate, stage and reason category; relevant source diagnostics; and the dependencies the approved rule requires. Do not compare a Rust proof DAG byte for byte with Python's internal sets. Keep reference observations separate from normative expectations, and file a decision request for a disagreement instead of treating every Python detail as a new requirement.

Keep unsupported, missing and error outcomes in the denominator, and keep setup diagnostics. Assign records to later phases by the part filters, not by hand. A record whose Rust outcome is unavailable because a named later-phase service is missing is listed by record index and service, grouped by service, and moves to that phase only by one dated operator decision per group, filed as a decision request. Repeat the instrument validation from 1.2 for the comparison.

Exit evidence: every record of the accepted parts has a retained outcome; its required behavior matches the approved expectation or an approved difference, or it was moved under the later-service rule, with the moved records counted by service; the accepted parts include caller changes, nested boundaries and pending rechecks where a row requires them, and otherwise that row has a direct test; determinism and sensitivity checks pass. A record still unsupported or unverified leaves its row open.

## Stage 6 Close Phase 3 against the frozen ledger

Close the remaining Phase 3 rows using their actual rule and source evidence, not by treating a kernel test as source-language acceptance:

- H3 union and optional type expressions, constraint constructors such as `row(R)`, runtime call, list and catalogue rejection, and exact diagnostic behavior;
- definition-time kind, arity, type-cycle and specialization validation, including programs with no create or use;
- all specified expansion forms with independent failure recovery, and pending applications, packs, indices and family defaults rechecked when concrete;
- H2 signature, admission and result contracts with formal-first completion, and H1/D8 scalar-versus-captured behavior with capture-site diagnostics;
- D2/D4 registration, deduction and ordering, with independent empty, one-element and many-element sequence cases and no declaration-order tiebreak;
- D5 cross-form result, identity and diagnostic behavior, builtin shadowing and immediate-context cases;
- D6 use representation and the reachable nonquadratic work requirements;
- the instrumented no-second-kind-retry case (VariadicTemplates-DRAFT.md 415-418), using a formation counter or spy on the shared formation owner rather than only final results;
- the FieldsFrom fixture (variadic plan 5.8), and the 5.7 limits: one budget shared across capture, alias expansion and nested applications, and a 65,536-element flat pack captured and forwarded without per-element recursion.

Map the specified worked examples to existing equivalent tests before declaring them absent from spelling or name searches, and cite such a test from its row by exact path and name. Routine observable examples may use the golden runner; exact causes, identities, positions, cleanup and complexity stay direct tests. Never add a bless mode that turns current Rust output into expected truth.

Repair the replay projections, keeping an adapter gap distinct from an underlying semantic defect: 23 missing dependent projections plus 1 identity projection, alongside the 3 current-phase defects and 12 later-phase dependencies. Preserve every row and every mismatch a repair reveals. Keep the `E_PACK_DEFAULT` grammar and diagnostic discrepancy filed; do not change the grammar to manufacture the semantic diagnostic without a language decision.

Exit evidence, against five denominators:

1. The 1,701 context-free queries: every difference is an approved difference or one of the 12 recorded later-phase rows, listed by query index; any other later-phase classification needs a dated operator decision.
2. The accepted Stage 5 parts: every difference is an approved difference or a record moved under the Stage 5 later-service rule.
3. The 35 setup-diagnostic programs: each matching, an approved difference, or assigned to a later phase by a dated operator decision.
4. The 1,458 core programs: 0 differences, the Phase 2 half of Gate A.
5. The Phase 3 ledger, frozen and added rows alike: every row passed, or later-phase by a dated operator decision.

## Stage 7 Establish production feasibility and complete Gate A

Measure on the host or hosts decided under D-5. Gate 0's go/no-go numbers came from a Windows 11 release build (RustResolver-Gate0-Checkpoint.md 80-92); include that platform if comparability with them is required. Keep the prototype measurements, the targeted review's one Mac production-alias probe (targeted review 309-317) and final production acceptance distinct.

Measurement protocol:

- **Paths.** One row per depth-counted recursion entry reachable at Gate A, grouped by the callers of `Store::frame` (`model.rs:619-631`), covering scalar and parameterized aliases and member references, pack peeling, non-deduced replay and the implemented guard and proof paths. List later-phase paths as such.
- **Depths.** 2, 40, 1,000 and 65,536 levels, and 65,537 for the positioned budget diagnostic (plan 290-291). State the mapping from generated input depth to counted levels.
- **Measures.** Stack bytes per level from `stack::position()` deltas on the sized thread (`stack.rs:16-21`), time per level, work counters and diagnostics, in a release build.
- **Criteria.** The budget diagnostic occurs before stack exhaustion. Re-measure the per-level stack cost, adjust the 16 KB reservation factor (`stack.rs:9-14`) as Gate 0 decision 3 requires (RustResolver-Gate0-Checkpoint.md 105-107), and remeasure. Work growth stays within 4.5 times per fourfold increase. Report any path above Gate 0's targets of 8 KB and 20 µs per level at 65,536 levels (plan 238-240) to the operator as a decision request. The test helper's fixed 8,192-level reservation (`native/resolver/tests/support/mod.rs:16`) is not evidence for a higher limit.
- **Method.** Run potentially aborting boundary probes in isolated child processes. Include success, rejection and cleanup.

Run the complete Rust tests and phase-scoped comparisons after focused repairs pass. Broaden testing when changed interfaces or failures justify it, but avoid repeated full runs whose only purpose is a higher milestone count.

Freeze a reproducible Gate A object: a commit if the operator authorizes one, otherwise exact content hashes. Run the plan's peer-blind Consistency and Safety reviews (plan 295-299) under the gate stop rule. The operator, or a session named under A-2 that did not implement the reviewed object, writes the reviewer briefs and merges the verdict; the implementer supplies the frozen object and an evidence index. Gate A closure requires its actual Phase 2 and Phase 3 obligations, not public CLI, report or graph acceptance or the Phase 5 recursion paths; keep those later obligations explicit.

Exit evidence: one measured row per reachable `Store::frame` caller at each protocol depth, or a stated reason; the budget diagnostic precedes stack exhaustion on every row; each target miss is filed as a decision request; the Gate A object's hashes are recorded; the Gate A verdict is filed.

## Gate A decision (operator)

At the Gate A verdict the work stops and returns to the operator with the verdict, the final ledger counts, the measured effort against each budget, the open decision requests and the Phase 4 ledger. Unless the operator decided it at adoption, it also carries G-1: whether the 11 October v2 pivot changes this lane's priority (second review section 1, question 3, and O8). The operator decides whether Phases 4-7 continue, and under what boundary and budget. The plan's Phases 4-7 and Gates B and C remain the authority for that later work; this work order does not authorize it. When that work introduces observable speculative effects, classify which effects commit, roll back or remain immutable memoized facts, and implement the plan's transactional behavior at the point the effects appear.

## Open operator decisions

| ID | When | Decision | Proposed default |
|---|---|---|---|
| A-1 | Adoption | Budget unit and the budgets for Stages 0, 1, 2 and 4 | Working sessions: one, two, one and one |
| A-2 | Adoption | Executing configuration: model and session shape; whether the contract author and the Stage 3 implementer are separate sessions; who briefs and merges gate reviews | Separate sessions for contract and implementation; the operator or a non-implementing session briefs and merges gate reviews |
| A-3 | Adoption | Who copies the Windows evidence to the Mac, and where the Stage 1.2 capture and any regeneration run | The operator copies the evidence; reference runs use the Windows lane's `.venv` |
| D-1 | Adoption | Approve or replace `num-bigint` | Approve: exact arbitrary-size integers are needed to match the reference |
| G-1 | Adoption, optionally; otherwise Gate A | Whether Phases 4-7 continue, and the lane's priority after the v2 pivot | Decide at Gate A |
| D-2 | Checkpoint 1 | Speculative visibility of decision records: immutable facts or transactional logs | Recommended in the contract |
| D-3 | Checkpoint 1 | Mechanism for Stage 3 slice 3: seeded authoritative run or kept re-run with a differential test | Recommended in the contract |
| D-4 | Checkpoint 1 | Which contextual parts belong to Gate A | Speculative records under specialization selection, plus other contextual records touching `select` or `match_family` |
| D-5 | Checkpoint 1 | Measurement host or hosts | Recommended at Checkpoint 1 |
| D-6 | Checkpoint 1 | H6 in value template arguments and pack elements as Phase 3 bridge rows, departing from plan line 259 | Accept, on RustResolver-Phase3-Log.md 320-321 |

Further decision requests are numbered from D-7.

## Disposition of review findings

| Source | Finding | Disposition |
|---|---|---|
| Targeted review | F1, F2, F3 | Stage 1 tests and ledger rows; Stage 2 for F1 and F3; Stage 3 for F1's final behavior; Stage 4 for F2 |
| Targeted review | Selection and proof contract; environment repair | Stages 3 and 4 |
| Targeted review | Fixed ledger; production depth; Gate 0 review | Stage 0; Stage 7; Stage 0 step 7 |
| Second review | P1-1 no causal specification | Stage 1.3 contract, accepted at Checkpoint 1 |
| Second review | P1-2 parity blind to the causal service | Stage 1.2 capture, Stage 1.4 parts, Stage 5 |
| Second review | P1-3 duplicated traversal | Stage 3 slice 1 |
| Second review | P2-1 recipe eligibility domain | Phase 4 ledger row |
| Second review | P2-2 rollback unimplemented | Decision request D-2 |
| Second review | P2-3 acceptance tables absent; P2-4 classification defects | Stage 0 ledger rows; Stage 6 |
| Second review | P2-5 depth unmeasured | Stage 7 |
| Second review | P3-1 hygiene: clippy warnings, whitespace findings now committed in `c46fa30`, `resolve.rs` size | End of the development cycle; findings record |
| Second review | P3-2 log structure | Reporting discipline |
| Second review | O1 `E_PACK_DEFAULT`; O6 setup diagnostics | Stage 6 |
| Second review | O2 type-cycle fix in the reference; O3 v2 documents outside this workspace; O5 unused NFC table checksums | Findings record, outside this work order |
| Second review | O4 Gate 0 review | Stage 0 step 7 |
| Second review | O7 uncommitted tree | Resolved by the operator's commit `c46fa30` |
| Second review | O8 variadic priority | G-1 |

## Changes from the original proposal

The review record lists the findings behind these changes. Authority values: **requested** means an amendment the operator asked to have drafted on 1 November 2026, after the assessment of the original listed it; **operator** means the operator's own proposal; **correction** means a finding upheld by the review record; **proposal** means the drafter's proposal, accepted or amended at adoption or Checkpoint 1.

| Change | Where | Basis | Authority |
|---|---|---|---|
| Assessment answering the operator's three questions | Assessment | The original was a work order without a diagnosis | correction |
| Adoption limited to Stages 0, 1, 2 and 4; Checkpoint 1 gates Stages 3, 5, 6 and 7 | Adoption; Checkpoint 1 | The implementer would author its own ledgers and contract with no approval point | requested |
| Stage 8 replaced by a Gate A decision | Gate A decision | The hold happened under the regime of continuing without stopping | requested |
| Causal table enumerated and frozen, with closure-case rows assigned to slices | Stage 1.3 | "Bounded" was not checkable; second review P1-1 | requested |
| Decision record with structured rejection reasons in Phase 3; message text stays Phase 6 by default | Stage 1.3; Stage 3; Stage 0 step 5 | Better decision records to diagnose failures; reference logs at `specialization.py:273-279`, `401-406` and `416-421` | operator |
| Reference capture of rejection decisions, with a four-program proof | Stage 1.2 | Second review option 3; the reference deletes log entries in rolled-back checks | requested |
| Ledgers seeded from the approved acceptance list, with source mapping counts | Stage 0 steps 5 and 6; Checkpoint 1 | The original seeded only from the hold table and omitted 5.7, 5.8 and the draft's closure cases, including the instrumented no-retry test | requested |
| Operator decides conflicts and differences through grouped decision requests with recommendations | Stage 1.3 | No decider was named; the second review's option 3 had the operator decide where the reference is inconsistent | requested |
| Budgets, mandatory checkpoint report, added-row blocking, budget and stall stops | Effort control | No effort bound or overrun rule existed, and the reporting rules obliged no one to act | requested |
| Contextual population defined by printed parts, with Gate A's share decided under D-4 | Stage 1.4 | The original left the population to the implementer; a plain class rule would have made 23,680 records a Gate A exit | correction |
| Later-service rule for contextual records | Stage 5 | A Phase 3 label does not prove a later-phase dependency is absent (RustResolver-Phase3-Log.md 295-297) | correction |
| Phase 4 seams enumerated; other seams by decision request | Adoption | The open seam allowance is how the hold's Phase 4 work was justified | correction |
| Per-slice comparison during Stage 3, replacing the original's feasibility pilot | Stage 3; Stage 5 | Slices would otherwise pass with no replay check | correction |
| State refreshed: Mac checkout, pushed commits, evidence import and reference host (A-3) | Scope; Stage 0 step 2 | Windows worktree, dirty-tree and no-commit statements were stale, and the Mac checkout cannot run the reference | correction |
| Measurement host by decision, and a full depth protocol with an exit | Stage 7 | "On Windows" had no basis in the plan; the protocol was not repeatable | correction |
| Gate 0 review started in Stage 0, briefed and merged by a non-implementer; remediation by decision | Stage 0 step 7; Stage 7 | Its object is already frozen; the implementer could merge its own verdicts | correction |
| `num-bigint` decided at adoption | Stage 0 step 3; D-1 | Plan section 4 requires approval of new dependencies | correction |
| Stage 3 slices proposed, slice 3 named a redesign, slice 2 tied to a named risk | Stage 1.3 | Stage 3 is a bounded refactor only for deduction | proposal |
| Binder-local index option dropped | Stage 4 | Lookups happen inside resolution memoized by environment | correction |
| Rule lists and code-to-evidence selectors inventoried by rule and owned by one definition | Stage 0 step 4; Stage 1.3; Stage 2 | The code repeats the rejection-code list and selects evidence inline in several places | correction |
| Owning phase and closing stage proposed per row; H6 split filed as D-6 | Stage 0 step 6 | The defaults decide Gate A scope and one departs from the plan | proposal |
| Row fields add source item and closing stage; tests may be cited by exact path and name | Stage 0 | Rows could not be audited or mapped to existing tests | correction |
| Facet removal by decision request, replacing the original's rule against removal | Stage 1.3 | The second review's hypothesis H-a stays testable without autonomous deletion | correction |
| Reproduction tests held behind `#[ignore]` until their stage closes them | Stage 1.1 | Failing-by-design tests would break the suite | correction |
| Named record files | Scope | Four record locations were undefined | correction |
| Stage 2 waits for the enumerated table and adds no decision representation | Work order; Stage 2 | Stage 2 could otherwise precede the table it relies on | correction |
| Stage 2 exit adds replay and seam-count checks; Stage 6 names five denominators including the core replay | Stages 2 and 6 | The original exits were ambiguous, and the core replay is the Phase 2 half of Gate A | correction |
| Test command names its package set | Stage 0 step 1 | The PyO3 crate is not part of the comparable count | correction |
| Authority order names the R3 baseline | Objective and authority | The original demoted all reference behavior to evidence | correction |
| Account of the two reviews corrected; G-1 may be decided at adoption | Objective and authority; Gate A decision | The original misdescribed the second review's recommendation and closed its open priority question | correction |
| Review cost stated | Effort control | The original did not state the cost to the operator | correction |
| Step size target under 500 changed lines | Scope and operating rules | The operator's standing planning rule | operator |

Kept in substance from the original: the foundations to preserve, the two-sided Gate A rule and the limit on historical contextual records, the anti-gaming rules, containment without completion, reproduction before repair, the caller and cache-key rule for recipes, the alternative-structure allowance, the Stage 4 thresholds and counting rules, instrument validation, the Stage 3 closure cases, the Phase 4 ledger contents, the `E_PACK_DEFAULT` filing and the code rules.
