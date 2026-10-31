# Rust resolver continuation log

One dated section per checkpoint, tagged with its stage, under [the continuation instructions, revision 2](RustResolver-ContinuationInstructions-PROPOSED-2026-11-01-R2.md). Every section answers the five checkpoint questions: ledger counts by state against the frozen or draft totals, with added rows separate; row state changes with date, evidence and authority; what remains; any change of scope, assumption, reference version or acceptance criterion and its authority; and effort used with the next deliverable. Append only.

## Checkpoint S0-1 — Stage 0, 1 November 2026, 03:25 AEDT

1. **Ledger counts.** The draft ledgers are being written; no frozen totals exist yet. Reserved rows: P3-001 (F1), P3-002 (F2) and P3-003 (F3), all **failing** as reproduced. No other rows yet.
2. **Row state changes.** 03:12 AEDT: P3-001, P3-002 and P3-003 created as failing. Evidence: `cargo test --locked -p garns_resolver --test reproductions -- --ignored` fails all three exactly as the targeted review reported: F1's two-candidate variant resolves while the single-candidate variant reports `E_MEMBER` "Selected has no member Key" at 6:43; F2's causal steps grow from 65,536 to 1,048,576, which is 16.0x for 4x the formals; F3 resolves instead of failing. Authority: R2 Stage 1.1. The tests are held behind `#[ignore]` tagged with their rows in `native/resolver/tests/reproductions.rs`.
3. **Remaining.** Stage 0 steps 5 and 6 (draft ledgers, owning phase and closing stage) are in progress through a read-only drafting fan-out. Step 7 (the Gate 0 review) is running. Stage 1.2 and 1.4 (the reference capture and record parts) and Stage 4 (the F2 repair, by a separate implementer) are running.
4. **Scope, assumptions and reference.** No change. Reference: the Python frontend at member `c46fa30`, unchanged since `239197f`. Adoption decisions are recorded in RustResolver-DecisionRequests.md.
5. **Effort.** Budget unrestricted until about 04:58 AEDT (A-1); about 0.45 active hours used since adoption at 02:58. Next deliverable: the draft ledgers with per-source mapping counts, which complete Stage 0.

### Step 1, inventory

- Member HEAD `521a8b0`, which adds only documents to `c46fa30`: `git diff --stat c46fa30 HEAD -- native tools` is empty. Root HEAD `3a93ac4`. Both pushed.
- Baseline at 02:59-03:00, before any Stage 1-4 edit: `cargo check --locked --workspace --all-targets` finished (12 dead-code warnings in `garns_values`); `cargo test --locked -p garns_resolver -p garns_values -p garns_syntax` gave **140 passed, 0 failed**.

### Step 2, evidence

- The Windows directory `garns\target\rust-takeover-01a19126` was copied to this checkout's ignored `target/rust-takeover-01a19126/`: 74 files, 188 MB. SHA-256 of every file is in `target/rust-takeover-01a19126/stage0-sha256.txt`. Key files: `template-records.jsonl` 70243ee70306126b..., `programs.json` ac1fe2092bed9e1d..., `plain-batch.json` 2ded5502b1b6de2f..., `plain-differences.jsonl` 330999092c24db82..., `rust-core-latest.jsonl` 9c92df841c0006ac....
- Source manifest: all 100 entries of `pause-source-manifest.sha256` match the blobs at `c46fa30`. The file hashes to `ace8725c...` as copied because it has CRLF line endings; with LF endings it hashes to `261e33da...`, the value the hold and `pause-state.json` record.
- `python3 tools/template_parity.py stats target/rust-takeover-01a19126/template-records.jsonl` on this Mac reprints the baseline exactly: 28,460 records; 7,472 with bindings; 26,582 with frames; 5,855 speculative; 1,745 context-free; `select` 890; `match_family` 17; 25,381 within the Phase 3 feature set. These printed counts are the baseline.

### Step 3, records and dependencies

The decision, log and findings records exist. D-1 (`num-bigint`) is decided: approved.

### Step 4, seams and rule lists

Search commands, run in `native/resolver/src/templates` at `c46fa30` content:

```
grep -n 'E_CONSTANT_UNSUPPORTED' *.rs
grep -n -E '\.code *(==|!=)|matches!\([^,]*\.code|match [a-z_.]*\.code|\bcode,$' *.rs
```

**Fail-closed seams: 20 constructions** (22 occurrences less the comparison at `reference_uses.rs:96` and the match arm at `reference_uses.rs:563`).

| Module | Lines | Missing service, from the message |
|---|---|---|
| `capture_uses.rs` | 36 | multiple selected candidates need selection-use recipes |
| `capture_uses.rs` | 87, 172, 316 | selected admission decisions need complete use recipes |
| `capture_uses.rs` | 211 | selected structural constraints need admission-use recipes |
| `capture_uses.rs` | 276 | selected successful support guards need exact interface proofs |
| `capture_uses.rs` | 302 | pending selected conditions need symbolic use selection |
| `capture_patterns.rs` | 136 | non-deduced selected checks need replay-use recipes |
| `argument_uses.rs` | 181, 241 | supported formed family; pending causal applications need captured uses |
| `expansion_uses.rs`, `family_uses.rs`, `pack_index_uses.rs`, `pack_builtin_uses.rs` | 97; 80; 69; 150 | pending or symbolic use packs |
| `reference_uses.rs` | 303, 341 | expression probes need causal operand uses; runtime calls |
| `admission.rs` | 141, 241, 256 | constraint and structural-member semantic admission; member requirement needs the condition evaluator (D8 fail-closed) |
| `binding.rs` | 215 | constraint requires semantic admission (D8 fail-closed) |

**Diagnostic-code decisions: 33 sites.**

| Kind | Sites |
|---|---|
| Rejection-permission code lists | `uses.rs:676-695` (17 codes, `Substitution::can_reject`); `guard_uses.rs:111-130` (the same 17, `is_primary_guard_failure`) and `guard_uses.rs:103` (call-site `E_TEMPLATE_REQUIREMENT`); `specializations.rs:791-800` (5 admission codes, captured formals only) |
| Soft non-matches decided by code | `matching.rs:203` and `capture_patterns.rs:93` (`E_FAMILY_SIGNATURE`, once per traversal); `admission.rs:181` (`E_MEMBER`); `admission.rs:192` (`E_CONSTRAINT`) |
| Hard-classification list | `reference_uses.rs:558-565` (`E_INTERNAL`, `E_ALIAS_LIMIT`, `E_CONCEPT_LIMIT`, `E_CONSTANT_UNSUPPORTED`, `E_SPECIALIZATION_AMBIGUOUS` take closed evidence) |
| Evidence selected by code | `source_binding.rs:251-257` and `532-541` (kind, type or value); `index_uses.rs:107-118` (index type, receiver type, shape); `pack_builtin_uses.rs:90-91` (`E_ARITY` takes shape); `source_binding.rs:418-423` (`E_ARITY` takes length evidence) |
| Decisions keyed on message text "empty list requires expected element type" | `source_binding.rs:278-279`; `failed_uses.rs:31-32`, `143-145`, `161-163`; `specializations.rs:313-314`; `resolve.rs:523-524` |
| Code rewriting | `specializations.rs:323` (`E_ARGUMENT_KIND` becomes `E_SPECIALIZATION_KIND`); `source_binding.rs:278` (becomes `E_PACK_ELEMENT_UNTYPED`) |
| Cached-failure consistency | `guard_proofs.rs:156` (cached guard failure must match code and source) |
| Evaluator dependence classification | `conditions.rs:128`; `constants.rs:102`; `guard_uses.rs:228`; `reference_uses.rs:96`, `883`, `891`; `value_uses.rs:357-358`, `371-372`, `378`, `408` |

Not decisions: `model.rs:209`, `resolve.rs:179`, `value_uses.rs:198` and `parity.rs:61` construct or emit diagnostics.

The six message-keyed decisions are new to this inventory: neither review listed them. Matching on message text makes behavior depend on wording; the causal contract records them as rows owned by the single rule definition, and the decision-record schema replaces them with structured reason codes.

### Step 7, Gate 0

Prompts filed as RustResolver-Gate0-PromptConsistency.md and RustResolver-Gate0-PromptSafety.md, generated from the review-loop template; both reviewers were launched at 03:02 AEDT on the object `ad0cc73..6f7fa8e` plus the gate document at `8042c21`. This session briefs and merges; it did not build the reviewed code.

## Checkpoint S0-2 — Stage 0 exit, 1 November 2026, 03:41 AEDT

1. **Ledger counts.** Draft totals, not yet frozen. Phase 3: 226 rows (23 passed, 21 failing, 36 unimplemented, 145 unverified, 1 blocked; closing stage 2: 4, stage 3: 28, stage 4: 2, stage 5: 1, stage 6: 191). Phase 4: 46 rows. Later phases: 69 rows. No rows added since the draft.
2. **Row state changes.** 03:40: all rows created by the Stage 0 draft (RustResolver-Phase3-Acceptance.md, RustResolver-Phase4-Acceptance.md). Reserved rows: P3-001 to P3-003 (F1-F3, failing), P3-004 to P3-010 (Stage 3 closure cases), P3-011 to P3-013 (Stage 2 deliverables) and P3-014 (Stage 5 replay), all unimplemented except F1-F3. Authority: R2 Stage 0 steps 5 and 6 and Stage 1.3.
3. **Remaining.** Seven source items are unmapped, each listed with its reason in the Phase 3 ledger's source table. The 23 passed rows cite tests that exist at `c46fa30`; 145 rows are unverified and need their tests read or written before Checkpoint 1 can freeze them.
4. **Scope, assumptions and reference.** No change. Correction to checkpoint S0-1: the 33 diagnostic-code decisions sit at 32 distinct places, because `source_binding.rs:278` both matches a message and rewrites a code.
5. **Effort.** Unrestricted until about 04:58 (A-1); about 0.9 active hours since adoption. Next deliverable: the Stage 1 exit (capture summary, record parts, contract cells) and the Checkpoint 1 package.

Stage 0 exit evidence, per R2: inventory and evidence hashes recorded (S0-1); the records exist; the draft ledgers exist with totals by phase and closing stage and with per-source item and row counts (Plan section 6 and R1-R8: 41 items, 50 rows; Variadic 5.1-5.2: 20, 31; 5.3-5.4: 21, 59; 5.5-5.6: 26, 37; 5.7-5.9 and sections 3, 7, 8: 41, 51; draft minimum examples: 11, 41; draft closure cases: 10, 10; hold and Phase 4: 24, 47); D-1 recorded; the Gate 0 review is running.

## Checkpoint S1-1 — Stage 1, 1 November 2026, 03:41 AEDT

1. **Ledger counts.** As S0-2.
2. **Row state changes.** None since S0-2.
3. **Remaining.** 1.1 is done (S0-1). 1.2: the extended capture has run twice on the full Python suite in the Windows reference clone with byte-identical output (events SHA-256 `e9e22dbc...`, records `b6efa8aa...`): 28,460 resolutions from 788 tests with 0 failures, 2,516 permission events of which 1,144 fall outside any outermost record, 0 instrumentation faults. Its validation report, decision summary and the 1.4 part counts are pending from the capture agent. 1.3: the contract's fixed parts are drafted and the table is enumerated at 185 rows (132 ledger rows, 20 seams, 33 code decisions); cells are open. Decision requests D-2 to D-6 are filed with recommendations.
4. **Scope, assumptions and reference.** No change. The reference clone is `D:\projects\limbo\garns-ref-capture` at `521a8b0` (A-3).
5. **Effort.** As S0-2. Stage 2 waits only for the Stage 4 implementer to release `uses.rs`; its other prerequisites (F1 and F3 reproduced, table rows and rule-list owner enumerated) are met.

## Checkpoint S0-3 — Gate 0 round 1 verdict, 1 November 2026, 03:46 AEDT

1. **Ledger counts.** Unchanged since S0-2.
2. **Row state changes.** None.
3. **Remaining.** Gate 0 round 1 is NO-GO on both axes: Consistency (1 P2, 7 P3) and Safety (7 P2, 6 P3), filed verbatim as RustResolver-Gate0-ReviewConsistency.md and RustResolver-Gate0-ReviewSafety.md and merged in RustResolver-Gate0-Verdict.md into seven blocking roots, G0-1 to G0-7. Three roots and two non-blocking topics were reached independently from both axes. No P0 or P1. Remediation waits for decision requests D-7 (authorization and scope) and D-8 (rulings).
4. **Scope, assumptions and reference.** No change. D-7 asks for scope changes to reference-only components (the Python reference, the report harness, the prototype's PyO3 binding); nothing outside the authorized boundary has been changed.
5. **Effort.** Unrestricted until about 04:58 (A-1); about 0.85 active hours since adoption. Next deliverable: the operator's D-7 and D-8 decisions; the Stage 1.2 and 1.4 report; the Stage 4 implementer's report.

## Checkpoint S1-2 — Stage 1 exit, 1 November 2026, 03:50 AEDT

1. **Ledger counts.** Unchanged since S0-2.
2. **Row state changes.** None. Stage 1 creates evidence and the contract; it closes no row.
3. **Remaining.** Stage 1 exit evidence, per revision 2:
   - The reproduction tests reproduce F1, F2 and F3 and are held behind `#[ignore]` (S0-1).
   - The capture extension (`tools/template_parity.py`, 519 lines added and 27 removed, over the 500-line target because one file carries the extension and five subcommands) passed its pilot, including the four required programs, and its validation. Instrumentation changed 0 of 28,460 records; plain mode is byte-identical to the unmodified tool; two full extended runs are byte-identical (records `b6efa8aa...`, events `e9b9ba22...`); changed or dropped rows fail the comparison. The full run recorded 2,516 permission decisions (1,690 in the promoted resolver: 524 permitted, 1,166 not), 338 rejection entries and 339 selection entries. Evidence and the 39-file manifest are in `target/rust-takeover-01a19126/stage1-capture/`.
   - The causal contract exists with its row count (185), closure-case rows assigned to slices (section 7), the decision-record schema, the slice list and generators; requests D-2 to D-6 are filed.
   - The four parts are printed with denominators: 260, 5,132, 5,637 and 12,651, summing to the 23,680 contextual Phase 3 records; all three sources reconcile exactly.
   - Open: the contract's cells; D-4 is corrected to 458 records; D-9 is filed for a conflict between the reference and P0-1 rule 1.
4. **Scope, assumptions and reference.** No scope change. The reference clone was made over SSH because anonymous HTTPS was refused; its frontend is unchanged since `239197f`. Capture limitation recorded for the contract: it sees only decisions that pass through `can_reject`; the 185 pattern rejections have no permission event, and successful validity under negation is not visible.
5. **Effort.** Unrestricted until about 04:58 (A-1); about 0.9 active hours since adoption. Next deliverable: the Checkpoint 1 package; Stage 2 after the Stage 4 implementer reports.

## Checkpoint S1-3 — Checkpoint 1 package, 1 November 2026, 03:51 AEDT

1. **Ledger counts.** Corrected draft totals: the Gate A ledger holds 242 rows (28 passed, 23 failing, 37 unimplemented, 152 unverified, 2 blocked), the Phase 4 ledger 46, and its Later phases section 53. This corrects S0-2, which reported 226 and 69: the assembler had placed the 16 owning-phase-2 declaration rows under later phases although Gate A covers Phase 2. Row IDs from P3-015 onward were renumbered; the causal table was regenerated from the corrected ledger (186 rows, 133 of them ledger rows).
2. **Row state changes.** None beyond the reassignment above, which is a drafting correction before the freeze, not a state change.
3. **Remaining.** RustResolver-Checkpoint1.md is ready for the operator: ledgers, causal contract, record parts, decisions D-2 to D-9, the Gate 0 verdict and proposed budgets. Stage 4 is in progress; Stage 2 waits for it.
4. **Scope, assumptions and reference.** No change.
5. **Effort.** About one hour since adoption; unrestricted until about 04:58.

## Checkpoint S2-1 — Stage 2 start, 1 November 2026, 03:55 AEDT

1. **Ledger counts.** Unchanged since S1-3.
2. **Row state changes.** None.
3. **Remaining.** Stage 2 was launched at 03:54 with a separate implementer (A-2) while the Stage 4 implementer is still working. Its rows: P3-011 (F1 contained, not closed: P3-001 stays open for Stage 3), P3-012 and P3-003 (one exhaustive facet projection), and P3-013 (one owner for the rule lists, contents unchanged until Checkpoint 1). The brief fences off the Stage 4 work: environment lookup in `model.rs` and `uses.rs`, and `tests/environments.rs`. In `uses.rs`, Stage 2 edits only the code list in `Substitution::can_reject`.
4. **Scope, assumptions and reference.** No change. The two implementers share one working tree. If a build fails in the other stage's region, each waits and retries rather than editing it. Each stage is reviewed separately before any of its rows is marked passed.
5. **Effort.** About one hour since adoption; unrestricted until about 04:58 (A-1). Next deliverables: the Stage 4 and Stage 2 reports, and the operator's answers on D-7 and D-8.

## Checkpoint S0-4 — Gate 0 remediation authorized, 1 November 2026, 04:08 AEDT

1. **Ledger counts.** Unchanged since S1-3.
2. **Row state changes.** None.
3. **Remaining.** At 04:03 the operator approved D-7 option (a) and the D-8 rulings as recommended (record in RustResolver-DecisionRequests.md). The remediation plan, RustResolver-Gate0-RemPlan.md, is being drafted from the two verbatim reviews; one merged revision follows it, and the same two reviewers re-verdict it. At 04:01 the causal-contract cell workflow started: 186 rows in 12 batches, each drafted and then verified against the sources at `c46fa30`.
4. **Scope, assumptions and reference.** This Mac has no Python environment for the reference, and revision 2 forbids installing one. Python checks for the remediation therefore run on the Windows host, in a scratch clone `D:\projects\limbo\garns-g0rem` at `521a8b0` with the lane's `.venv` interpreter. The lane and the reference clone `garns-ref-capture` are not modified. The rebuilt prototype extension is built with cargo and loaded from a scratch path; nothing is installed. Rust checks run in scratch exports on this Mac with their own target directories, because two implementers share the working tree.
5. **Effort.** About 1.2 hours since adoption; unrestricted until about 04:58 (A-1). Gate 0 remediation and its re-verdict are likely to run past that time; its budget after 04:58 is the operator's to set (D-7).

## Checkpoint S2-2 and S4-1 — Stage 2 and Stage 4 implementer reports, 1 November 2026, 04:27 AEDT

1. **Ledger counts.** Unchanged; no row state is recorded until the review below reports.
2. **Row state changes.** None yet. Proposed by the implementers: P3-003 passed (Stage 2); P3-011, P3-012 and P3-013 implemented with passing tests (Stage 2); P3-002 passed and P3-030's counter implemented (Stage 4).
3. **Remaining.**
   - **Stage 2** reported at 04:21. This session's own check, on a snapshot holding only Stage 2's changes on the baseline, gave 146 passed, 0 failed and 2 ignored with `--no-fail-fast`. F3 passes in the normal suite. F1's two-candidate variant now fails closed with `E_CONSTANT_UNSUPPORTED` ("multiple selected candidates need selection-use recipes") instead of resolving, and stays held for Stage 3. The context-free replay is byte-identical to the baseline: 1,662 of 1,701, the same 39 indices. The containment widens the reach of seam T-S01 (`capture_uses.rs:36`) to primary fallback with several candidates, which also fails some valid probes closed; the effect on contextual records is unmeasured until Stage 5.
   - **Stage 4** reported at 04:21. Store and Uses lookups are indexed; P3-002 passes in the normal suite; semantic, causal and retained work grow 3.97 to 4.00 times per fourfold increase, where they grew about 16 times before. The exit time criterion is not yet met at 512 to 2,048 total formals, because declaration-scope name lookup (`Core::lookup`, `declarations/mod.rs:112-135`) is quadratic for distinct earlier formals (15.9 times per fourfold increase).
   - At 04:25 this session authorized a Stage 4 continuation to fix `Core::lookup`. Authority: revision 2's editable components include `native/resolver` "including its declarations", and Stage 4's exit evidence requires the time bound; the implementer's counters demonstrate the need. The fix is local to declaration-scope lookup and must be proven against the original walk.
   - At 04:26 the combined Stage 2 and Stage 4 change, frozen at 04:26 as 19 files with recorded SHA-256 values, went to two peer-blind reviewers (Code and State axes) for this checkpoint's acceptance. A first combined check run tested the unmodified baseline because of a shell quoting error in this session's check script and is void; the script now aborts on a missing overlay, and the corrected run is in progress.
4. **Scope, assumptions and reference.** No change in scope. Timing evidence is weak at present: other sessions' builds run on this Mac at load averages of 25 to 110, and the existing wall-clock test `files_in_an_import_chain_cost_linear_work` fails under that load and passes when rerun alone.
5. **Effort.** About 1.5 hours since adoption; the operator lifted the 04:58 limit at 04:09.

## Checkpoint S0-5 — Gate 0 remediation started, 1 November 2026, 04:35 AEDT

1. **Ledger counts.** Gate A ledger: 242 rows, 29 passed, 23 failing, 37 unimplemented, 152 unverified, 1 blocked (P3-241 moved from blocked to passed at 04:27 under D-10).
2. **Row state changes.** P3-241, as above.
3. **Remaining.** The remediation plan RustResolver-Gate0-RemPlan.md arrived at 04:29: 21 rows covering every P2 and P3 of both reviews; 18 fixes and 3 operator rulings already given; no disputes or deferrals. Section 6 records this session's amendments: independent corrections start in parallel with the handoff measurement; code reaches zt-magenta by copying files into scratch clones of `521a8b0`, verified by equal git tree hashes, never by a commit or push; the commit stays the operator's instruction. At 04:34 the remediation workflow started: five implementers in parallel (binding, stack, probe and measurement; packs and syntax; Python reference; harness and baseline re-record; plan and Phase 0 log), then one integrator that builds the single patch, proves the tree hash on both hosts, runs every gate of RemPlan section 4 and writes the gate document. D-11 (the `garns_values` crate amendment) was filed at 04:31.
4. **Scope, assumptions and reference.** No change beyond D-7 (a). The workflow edits only scratch trees on this Mac and scratch clones on zt-magenta.
5. **Effort.** About 1.6 hours since adoption; budget unrestricted (operator, 04:09).

## Checkpoint S4-2 — Stage 4 continuation, 1 November 2026, 04:42 AEDT

1. **Ledger counts.** Unchanged since S0-5; rows are recorded after the Stages 2 and 4 review.
2. **Row state changes.** None yet. Proposed by the implementer: P3-002 passed with whole-program time now within bounds; progress on P3-016 (the `Core::lookup` rescan removed), P3-022 (F2-shaped templates within the work and time bounds) and P3-030.
3. **Remaining.** The continuation reported at 04:40: `Core::lookup` reads a header's formal prefix scopes from one indexed chain (`declarations/mod.rs`, with call sites in `collect.rs` and `specializations.rs`), and the held-back test `environments.rs::f2_programs_keep_name_lookup_and_time_linear` now runs un-ignored. Name lookups grow 3.80 to 3.97 times per fourfold increase, where they grew 15.9 times; whole-program time grows 1.19 to 1.64 times at 256 to 1,024 and 512 to 2,048 total formals (debug build, best of five, load 14.5 to 18.8). A differential test compares 1,744,986 lookups with the parent walk, all equal. This session's check on a clean snapshot of the full change set (23 files) gave 159 passed, 0 failed and 1 ignored (P3-001); F2 and F3 pass; the context-free replay is byte-identical to the baseline. This session read the production diff: the chain stays in step with every binding through `bind`, nested family signatures continue into their enclosing chain, and every body is braced. The continuation goes to the Stages 2 and 4 reviewers as an addendum when their reports arrive.
4. **Scope, assumptions and reference.** Within revision 2's editable components (declarations), as authorized at 04:25.
5. **Effort.** About 1.75 hours since adoption; budget unrestricted.

## Process note, 1 November 2026, 04:58 AEDT — Gate 0 remediation docs implementer restarted

At 04:37 this session sent the D-11 decision to the remediation workflow's documents implementer. The message did not reach the running agent; it started a second copy of it from its transcript, and both worked in the same scratch folder (the agent reported the clash at about 04:54). Stopping the copy at 04:55 also stopped the workflow's own documents agent; neither had yet written to its tree, which was still identical to the base. Recovery: a fresh documents implementer started at 04:58 in a new scratch tree (`g0rem/docs2`) with the same brief and D-11 recorded as ratified. The workflow script was edited so that, when the four code implementers have finished, the workflow is stopped and resumed: their results come from the run's cache, the replacement's report is passed in as an argument, and the integrator reads `docs2`. Lesson: never message an agent that a workflow is running; wait for it or restart it.

## Checkpoint S2-3 and S4-3 — Stages 2 and 4 review verdict and remediation start, 1 November 2026, 05:11 AEDT

1. **Ledger counts.** Unchanged since S0-5. No Stage 2 or Stage 4 row is recorded as passed: both reviews are NO-GO.
2. **Row state changes.** None.
3. **Remaining.**
   - The two reviews were filed verbatim at 05:02: RustResolver-Stages2-4-ReviewCode.md (NO-GO: 1 P2, 4 P3) and RustResolver-Stages2-4-ReviewState.md (NO-GO: 1 P2, 2 P3). Both reviewers pre-committed to GO on a revision that resolves their P2. No P0 or P1.
   - Code P2-1: the F1 containment also turned correct hard errors on fallbacks with closed inputs into `E_CONSTANT_UNSUPPORTED`; the reviewer validated a narrowing patch. State P2-1: side branches longer than the eviction limit make Stage 4's index quadratic on valid programs where `c46fa30` was linear (answers stay correct). Both axes independently found the containment's reach into valid programs unrecorded (Code P3-1, State P3-1).
   - Remediation plan RustResolver-Stages2-4-RemPlan.md maps all seven findings. At 05:10 the Stage 2 implementer (containment narrowing, held-back and pinning tests, the four remaining inline code tests into `rules.rs`) and the Stage 4 implementer (bounded index chains, repeated-lookup caching, clock bounds) were resumed with their context; they work in disjoint files. The re-verdict object adds the `Core::lookup` continuation.
   - D-12 filed at 05:09: accept the containment's temporary footprint until Stage 3 slice 1. Count from the Stage 1.2 capture: of the 458 Gate A records, 11 fall back to a primary after two or more rejections, all non-speculative with frames only; an upper bound until Stage 5.
   - At 05:11 a planning workflow started (no stage work): the Stage 3 slice 1 design, the Stage 5 contextual replay design and the Stage 6 closure plan, each drafted, critiqued and revised, as DRAFT documents in dev-docs for Checkpoint 1.
4. **Scope, assumptions and reference.** No change. Checkpoint 1 is awaiting the operator.
5. **Effort.** About 2.2 hours since adoption; the operator asked at about 04:45 for heavy use of the budget on useful work for the next three hours.

## Checkpoint C1 — Checkpoint 1 closed; Stage 6 wave 1 started, 1 November 2026, 05:25 AEDT

1. **Ledger counts.** Frozen at Checkpoint 1 (05:21): Gate A 242 rows (29 passed, 23 failing, 37 unimplemented, 152 unverified, 1 blocked); Phase 4 46; Later phases 53.
2. **Row state changes.** None in this checkpoint.
3. **Remaining.**
   - Checkpoint 1 closed at 05:21 by the operator ("Close Checkpoint 1"). Ledgers frozen; the contract accepted (186 rows frozen, schema, slices; cells to land as a dated amendment; T-S21 added pending D-12); the Gate A population pinned at 458 records (manifest SHA-256 `47a40333...`); predicates hashed (`0e302675...`); budgets unrestricted; Stages 3, 5, 6 and 7 authorized. Record: RustResolver-DecisionRequests.md.
   - The Stage 2 remediation reported at 05:22 (165 passed in its live tree). This session's base snapshot for Stage 6 (Stage 2 with its remediation, Stage 4 as frozen at 04:40) gave 163 passed, 0 failed, 6 held (P3-001: F1 and five correct-outcome tests); replay byte-identical.
   - Stage 6 wave 1 started: twelve agents, about 15 open Stage 6 rows each (178 rows), write tests only, each in a private copy of the base snapshot and one new test file `tests/s6_bNN.rs`; a thirteenth classifies the 39 context-free replay differences and repairs adapter gaps only. Defects found are held back and reported with reproductions, never loosened.
   - Stage 3 slice 1 and Stage 5 start from their designs, now in critique. The Stage 4 remediation and Gate 0 remediation are running.
4. **Scope, assumptions and reference.** Stage 6 agents change no resolver source; the projection agent changes only the replay adapter and its example and tests.
5. **Effort.** About 2.4 hours since adoption; budget unrestricted.

## Checkpoint W1 — wrap-up for a quota pause, 1 November 2026, 05:30 AEDT

The operator wrote at about 05:28: "There's only 3% of quota left, weekly quota. I think it's time to let the current work wrap up and commit what's currently done", resuming in about 2.5 hours.

1. **Ledger counts.** Frozen at Checkpoint 1: Gate A 242 rows (29 passed, 23 failing, 37 unimplemented, 152 unverified, 1 blocked); Phase 4 46; Later phases 53. No state was recorded for Stage 2 or Stage 4 rows: their review is not yet GO.
2. **Row state changes.** None since C1.
3. **State at the pause.**
   - **Committed in this checkpoint's commit:** every record of this work order (decisions D-2 to D-11 decided, D-12 and D-13 open; ledgers frozen; contract accepted, cells pending; Gate 0 round 1 review files and its remediation plan; the Stages 2 and 4 reviews and remediation plan); the Stage 1.2 capture extension in `tools/template_parity.py`; the D-10 plan amendment; and the Stage 2 and Stage 4 code with the `Core::lookup` continuation and remediation round 1. This session's clean-snapshot check of that code: 165 passed, 0 failed, 7 ignored (six P3-001 tests and one held clock test); replay byte-identical to the baseline. That code is committed as work in progress: the round-1 reviews are NO-GO and the re-verdict has not run.
   - **Stages 2 and 4 re-verdict.** The object is frozen at `scratchpad/frozen/s24-rem1` (`object-sha256.txt` SHA-256 `6a404644...`). The round-1 reviewers ran inside a finished workflow and cannot be continued, so two fresh reviewers replace them (review-loop Step 5.5), each inheriting its axis's open findings with the closure table and the `Core::lookup` continuation as new scope.
   - **Contract cells.** Workflow `wf_8d896352-296`: 23 of 24 agents finished; their drafted and verified cells are in its journal, to be assembled into the contract as section 3.4 with T-S21's cells added by hand.
   - **Gate 0 remediation.** Workflow `wf_7c5367a0-5b1`: four implementers finished (binding and measurement, packs and syntax, Python reference with 794 tests passing, documents); the harness implementer is finishing; the workflow is stopped before its integrator and resumes from the run's cache. Work is in `scratchpad/g0rem/*` and on zt-magenta in `D:\projects\limbo\garns-g0rem-*`; nothing of it is in the working tree. D-13 (whether the syntax-tree release counts as handoff cost) decides whether G0-1 meets.
   - **Stopped at 05:29, to resume:** Stage 6 wave 1 (`wf_67ca25d5-b59`, twelve row batches and the projection repair; clear `scratchpad/s6/*` before resuming, because the brief copies the base tree into it) and the Stage 3 slice 1, Stage 5 and Stage 6 design workflow (`wf_b4bdc9bd-3cc`, stopped during drafting; no document was written).
4. **Next, in order.** Decide D-12 and D-13. Assemble the contract cells. Run the Stages 2 and 4 re-verdict with two fresh reviewers. Resume the Gate 0 workflow for its integrator, then re-verdict Gate 0. Resume the design workflow, then Stage 3 slice 1 with the Stage 5 tooling alongside, and Stage 6.
5. **Effort.** About 2.5 hours since adoption; paused for the operator's weekly quota.

Addendum to W1, 05:31 AEDT: the contract-cell workflow finished (24 of 24 agents). Its cells for all 186 rows are assembled in RustResolver-CausalContract-Cells.md as a dated amendment to the accepted contract: 180 rows corrected by their verifier, 6 confirmed. The agents raised 90 conflicts, listed at the end of that file; they are to be grouped by construct and rule and filed as decision requests next session. The "Next" list of W1 therefore starts with D-12, D-13 and filing those grouped requests.

## Checkpoint S24-A — Stages 2 and 4 accepted, 1 November 2026, 06:17 AEDT

Status: **accepted at garns `0676d3c` after RustResolver-Stages2-4-ReviewCode-1.md and RustResolver-Stages2-4-ReviewState-1.md reported GO; this accepts the Stage 2 and Stage 4 changes, with remediation round 1 and the `Core::lookup` continuation, only.**

1. **Ledger counts.** Gate A: 242 rows, 33 passed, 21 failing, 35 unimplemented, 152 unverified, 1 blocked.
2. **Row state changes, 06:17.** P3-002 and P3-003 failing to passed; P3-011 and P3-012 unimplemented to passed; each with a dated history line naming the tests and both reviews. Notes without a state change on P3-001 (its closure must un-ignore the five held-back tests and add P17), P3-013 (stays open: contract rows T-C03, T-C21 and T-C22 still decide inline) and P3-030 (Stage 4 counters accepted; others remain).
3. **Remaining.** The round-1 reviewers ran inside a finished workflow and could not be continued; two fresh reviewers replaced them (review-loop Step 5.5), each inheriting its axis's findings, on Sonnet within the operator's last quota. Code: GO, 0 findings, all five inherited findings closed by re-running the original programs on a clean build. State: GO, one P3 (R-1: two pre-existing clock assertions in `declarations.rs` with small cases of 3 to 5 ms, outside the changed range); its three inherited findings closed. Lane-owner follow-ups: decide R-1 (extend the rule to those two tests or narrow the closure wording); route or narrow T-C03, T-C21 and T-C22 for P3-013; add the Stage 6 R2 audit shapes the reviewers named (decoration chains inside a growing prefix, wide leaf layers, time drift and per-binding memory beyond the plan's sizes); add a P17 held-back test; note the process hazard of sharing a cargo target directory between two trees of the same layout.
4. **Scope, assumptions and reference.** No change. Remediation round 1 of at most two was used.
5. **Effort.** The re-review ran 05:34 to about 06:16 on the operator's remaining quota.
