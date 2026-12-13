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


## Checkpoint G6AU-0 — approved decisions and continuation boundary, 1 November 2026

1. **Ledger counts.** Gate A remains 242 frozen rows: 33 passed, 21 failing, 35 unimplemented, 152 unverified, 1 blocked. Phase 4 has 46 frozen plus 1 added unimplemented row (P4-047); Later phases have 53 frozen plus 1 added unimplemented row (L-054). The causal contract has 186 frozen plus 1 added row (T-S21). Added rows are not progress. The 458-record contextual inventory and hashed predicates are unchanged.
2. **Row changes.** No implementation state changed in this checkpoint. D-12 through D-27 are decided by the operator's approval of the decision review and instruction to continue in G6AU. D-26 assigns only named subcases to later owners; the rest of each composite Phase 3 row remains Gate A. D-23's complete diagnostic presentation remains L-022 in Phase 6; origins must be retained now.
3. **Starting evidence and remaining work.** G6AU starts from workspace `c58e495b009d7749ad9af78c283790917bba161f`, member `8c7585f36ea4dded412a16325a3f238f43dcb2cb`. Native/tools match the reviewed `0676d3c` object. The preceding review's fresh Rust run gave 165 passed, 0 failed, 7 ignored; all six held correctness reproductions still gave the known unsupported selection result. No full contextual or context-free replay was rerun by that review. The G6AU decision-document step touches fewer than 500 added/removed documentation lines; the separate recovered Gate 0 patch is reported by its integrator. Stage 2/4 acceptance remains narrow; P3-001 and P3-013 are open. Gate 0 remediation remains unintegrated scratch work until its separate integrator verifies it.
4. **Scope and authority.** The active workspace is `/Volumes/projects/limbo/garns-wz-G6AU`, member `garns`; the original workspace is preserved. The operator authorized the local clone with the ignored public-application collection temporarily excluded and restored in the original. External Gate 0 scratch work was not copied into the clone. Deliverables now: record approved decisions, complete remaining rule-owner routing, implement Stage 3 slice 1 with Stage 5 comparison alongside, then the later slices and decided Stage 6 rows under revision 2. Editable components are the resolver, focused tests, parity tooling and these records; narrowly necessary values/syntax adapters follow the existing evidence rule. Gate 0 edits are restricted to D-7's named Python, harness, prototype/binding and documentation fixes. Grammar, public graph contracts, backends and external dependencies otherwise remain reference-only. Full Phases 4-7 still wait for the Gate A decision. This continuation approval is not a commit/push/merge instruction.
5. **Effort and next exit.** The operator said to proceed with the reviewed recommendations and continue development; no new numeric budget was specified. This is the start checkpoint of the G6AU implementation run, with no implementation effort credited as closed rows. Report actual effort at subsequent checkpoints under the adopted budget/stall rules. Next bounded exit: slice 1 restores the six held outcomes plus P17, validates candidate/order/caller invariants, measures record/matching growth, and reports comparison over its covered share of the frozen contextual population. P3-013's three remaining inline routing sites stay explicit. Slice 3 remains the approved D-3(b) seeded re-run with differential checks, not an unreviewed replacement mechanism.


## Checkpoint G6AU-S3-1 — slice 1 implementation candidate, 1 November 2026

**Status: implementation evidence awaiting parent review and contextual comparison. This is not Stage 3 completion, Stage 5 completion or Gate A acceptance.** The manifest is `target/rust-takeover-01a19126/g6au-slice1-evidence/evidence.json`, SHA-256 `f4069beb49bd916d5191fec873dba1711fa98481116c556fe652f16c600ce3c2`; all nine evidence-file digests were checked against it when writing this checkpoint.

1. **Ledger counts.** No acceptance states change. Gate A remains 242 frozen rows, 33 passed / 21 failing / 35 unimplemented / 152 unverified / 1 blocked. Its closing-stage counts are below. Phase 4 remains 46 frozen plus P4-047 (added, unimplemented); Later phases remain 53 frozen plus L-054 (added, unimplemented). The contract remains 186 frozen plus T-S21, and all 458 contextual records remain in the inventory.

| Closing stage | Rows | Passed | Failing | Unimplemented | Unverified | Blocked |
|---|---:|---:|---:|---:|---:|---:|
| 2 | 4 | 3 | 0 | 1 | 0 | 0 |
| 3 | 28 | 1 | 4 | 13 | 10 | 0 |
| 4 | 2 | 1 | 0 | 1 | 0 | 0 |
| 5 | 1 | 0 | 0 | 1 | 0 | 0 |
| 6 | 206 | 28 | 17 | 19 | 141 | 1 |
| later | 1 | 0 | 0 | 0 | 1 | 0 |

2. **Implementation evidence without state changes.** Matching records decisive input paths/properties in its authoritative traversal. Selection retains shared decision records and audit entries; per-caller projection consumes those witnesses instead of re-matching actual arguments. The old `capture_patterns.rs` walk was removed. Projection excludes strictly dominated candidates' irrelevant causes while retaining their audit entries. The six held correctness reproductions (F1, D3, P13A, P17b, R1 and program 451) now run normally, and the missing P17 independent-kind-error case was added. Five source tests in `tests/selection_records.rs` cover outcomes/order, callers, irrelevant inputs, dominated candidates and growth; five matching unit tests cover decisive properties, repeated captures, shared tails, avoiding repeated semantic work and hard failure retention. Exact test citations were added to P3-001, P3-004, P3-005, P3-006, P3-009, P3-013 and P3-030 without accepting those rows.

3. **Validation and remaining work.** The final affected-suite command ran the resolver library plus `templates`, `template_sources`, `probe_sources`, `containment`, `reproductions` and `selection_records`: **130 passed, 0 failed, 0 ignored across seven targets**. The earlier full resolver run was 183 passed, 0 failed, 9 ignored across 17 targets **before** the final dominated-candidate and hard-failure recording repairs; it is not a final full-suite result. At 64/256 inapplicable candidates, matching work is 130/514, candidate entries 65/257, cause records 65/257, paths 2/2 and projections 64/256, all within 4.5x; warm queries reuse records. The Windows reference confirms program 451's Text outcomes and independent E_MEMBER control. The dominated-candidate case deliberately differs under D-9's precise-cause rule; its affected-record count remains open. Parent review, full contextual Rust observations, D-9 sizing, slice 2 and slice 3 (including D-19/D-20/default/admission/replay/guard details) remain. The Stage 5 instrument can prepare the frozen population, but no population comparison is claimed here.

4. **Scope and authority.** This is the approved Stage 3 slice 1 in G6AU, with its tests and counter evidence. It does not replace D-3(b)'s slice 3 mechanism, authorize full Phase 4, or change the frozen record filters. The concurrent admission/rule-owner patch and Gate 0 remediation have separate evidence and review obligations. No commit or push was made by the slice implementer.

5. **Effort and next exit.** The implementer did not include measured active-hour/token totals in the evidence manifest; no numeric effort is inferred from test counts. The reported bounded steps were the initial matching recorder (483 changed lines), selection/consumer integration (about 200 inserted / 300 deleted, separately from deleting the 272-line `capture_patterns.rs`), regression/invariant tests, the dominance repair and test (about 70 lines), then hard-failure recording and its test (about 45 lines). The final matching-file total of 516 changed lines is cumulative across the initial 483 and subsequent changes, not a single step above 500 lines. The accepted Stage 3 passed-row measure remains 1 until review closes a row. Next: review the slice against its invariants, produce Rust observations for its covered share of the frozen population, retain every mismatch and approved-difference count, then record actual acceptance changes. Neither a passing focused suite nor restoring F1 alone closes the full stage.

## Checkpoint G6AU-D28 — retained slice 3 execution authorized, 1 November 2026

1. **Ledger counts.** No state or denominator changes. The frozen Gate A ledger remains 242 rows: 33 passed, 21 failing, 35 unimplemented, 152 unverified, 1 blocked, with the closing-stage breakdown at G6AU-S3-1 unchanged. Phase 4 remains 46 frozen plus P4-047; Later phases 53 frozen plus L-054; the contract 186 frozen plus T-S21; the contextual population remains 458. The two added acceptance rows remain unimplemented.
2. **Decision and row changes.** The operator explicitly affirmed replacing slice 3's planned production seeded re-run with retained async/contextual-frame execution and keeping differential checks during migration. D-28 records the decision and supersedes the D-3(b) mechanism statements at G6AU-0 and G6AU-S3-1. Their historical scope statements are retained. No row is accepted by the decision or by the scheduler experiment; slice 1's implementation checkpoint remains separate and awaits its review/comparison.
3. **Evidence and limits.** The isolated probe passed 18 tests in each of independently run debug and release configurations, including 65,536-node chains and reverse fan-in. `/tmp/garns-g6au-async-probe/evidence-manifest.json` has SHA-256 `dc3f99aecfe32a0252b0b48ab4faace59a40976d208ebb85bcb022ec097d5208`; all 13 file hashes were rechecked for this record. Fixture bookkeeping grew linearly and final live future/waiter/ready/join counts were zero. These are feasibility results, not existing-resolver complexity or production semantic acceptance. The analytic restart-prefix figures are a model, not a measured production baseline. Production integration, closure cases 4/5/7, contextual observations and the named 256/1,024 generators remain open.

   The lead also independently tested a frozen **pre-async production baseline**, captured after the D-22 tests were activated and before the production async edits: `cargo test --offline --locked -p garns_resolver -p garns_values -p garns_syntax` gave **200 passed, 0 failed, 7 ignored across 24 targets including doctests**. Snapshot: `/var/folders/02/bn9c9g2x5qj8bb42zb857p7c0000gn/T/g6au-before-async-te4qi1zm`; `manifest.json` SHA-256 `70006bf2c66b6a2d7388f0ebe943e5f6e675e2696bb61a02b3c49a2449933921`, `native/baseline-results.json` SHA-256 `9e5487705f8fed3d77ca6f84a77e3d0463ba0f160808afc769e40ac87d48bc62`, and `native/baseline-tests.log` SHA-256 `b47464392a88d05f522462503989e809b8b63d391151c2a20d2962c913657d88`. These files were read and hashed for this record. This establishes the comparison baseline; it does not validate the subsequent production async integration or close a ledger row.

4. **Scope and authority.** D-28 authorizes template execution changes in `native/resolver`, associated tests/parity tools and records in G6AU. Grammar, parser and dependencies are reference-only for this increment; existing D-7 Gate 0 work is independent. Preserve matching/admission/ranking, ordered defaults, mandatory known siblings, canonical outcomes with their authoritative causes, caller projection, semantic pending versus scheduler waiting, D-20, LIFO execution, reliable retirement and contextual cycle diagnostics. The prior run may remain for differential comparison during migration; it cannot decide the migrated production outcome. Full Phases 4-7 and commit/push remain outside this instruction.
5. **Effort and next exit.** No new numeric budget was set, and measured active-hour/token totals are unavailable for this amendment; existing reporting and stall rules remain. The first bounded production vertical slice is led by `g6au_slice1`, with runtime ownership by `async_scheduler_probe`. Name the selected production path, retain comparisons for that path, then report semantic controls, pending/rebinding behavior, retirement/cycle evidence, counted scheduler/cause/projection/storage work and unmigrated paths. Keep each slice's Stage 5 comparison and all frozen records; do not equate an isolated scheduler success with slice 3 completion.

## Checkpoint G6AU-D28-I1 — first retained scalar integration and handoff, 1 November 2026

**Status: independent review GO for the bounded atomic scalar integration and the next reviewed primary-requirement increment.** Static review found no remaining blocker in this route, and final independent native and instrument tests passed. This is an internal increment review, not full slice 3 or formal Gate A acceptance; no ledger state changes. The earlier 240-passed / 0-failed / 5-held snapshot preceded the final eligibility, failure-projection, cost-metric and observer edits and is not the final integration result.

The review record is `target/rust-takeover-01a19126/g6au-retained-root-review/review.json`, SHA-256 `93ffd0eba5bf84b1eb7f620eccbaa5e75f623dfe75feb0a60c0d03683b13b138`. Its final build-input manifest is `frozen-build-inputs.json`, SHA-256 `cc3359621978b043f275403595870671840dd0879ffe03f6aa163bbc3e2b59fa`: **127 files, comprising 126 native files and the shared fixture**. The earlier native-only manifest `681d2fd3383cd54fc7eff1df55dd120daf0c213a99a2ac9b0f5f020ee135f330` omitted the fixture and is not the final build identity. The root reviewer verified working-tree inputs against the final manifest before GO; the original workspace was clean and no commit was made. All four review evidence-file hashes were checked when finalizing this record.

1. **Ledger counts and covered subcases.** Gate A remains 242 frozen rows: 33 passed, 21 failing, 35 unimplemented, 152 unverified, 1 blocked; the closing-stage counts at G6AU-S3-1 are unchanged. Phase 4 remains 46 frozen plus P4-047, Later phases 53 frozen plus L-054, and the contract 186 frozen plus T-S21. Both added acceptance rows remain unimplemented. The 458 historical contextual records remain in the denominator. The first route supplies evidence for the scalar default/admission/replay portions of P3-007/P3-008, caller/cache boundaries in P3-009, failure cleanup in P3-010, unknown-guard controls in P3-191, and independent-default portions of P3-193/P3-218. Other cells of these rows remain open; no full-row closure follows from those subcases.

2. **Production boundary and repaired review defects.** The route starts at scalar specialization selection for a module primary with registered candidates and no primary `requires`/`requires all`. Inputs are atomic scalar constants or builtin types; tagged formals admit bare builtin-type constraints, and defaults are value defaults. Eligible expressions use supported scalar operations and bare formal/builtin references. Captures, ordered defaults, admission, non-deduced scalar replay and evaluated candidate guards execute through retained tasks with authoritative outcomes and causes. Preflight checks referenced outer bindings through indexed lookup before creating any tasks. General member/bracket calls, aliases, supports, concepts, packs, structural/family admission, type defaults, metadata-bearing forwarding and general recursive reference dependencies stay on the legacy route. An eligible operation never falls back after partial retained execution.

| Review defect repaired in the candidate | Required behavior retained |
|---|---|
| Pending guard stopped validation too early | Validate mandatory known siblings, including independent defaults in the same candidate and other candidates, before allowing pending to hide an established failure. |
| Failed admission or default formation left an invalid binding available | Keep its causal rejection, skip work that depends on the invalid binding, and still diagnose a later independent default failure. |
| Cached failures mixed declaration and caller origins | Preserve definition anchors in canonical failure data and position caller-owned diagnostics per use; cold/warm query order must not change the origin. This is local cache correctness, not Phase 6 Python positioning parity. |
| A dominated pending candidate delayed an unconditional more-specific winner | Only an unresolved guard that can change the selection keeps it pending, as D-20 requires; retain the dominated audit entry without lending its irrelevant cause. |
| Eligibility admitted unsupported metadata/forwarding paths | Reject those shapes during preflight and retain the legacy route before task creation. |
| Randomized maps and scans of retained hash-table capacity weakened determinism and growth guarantees | Use fixed hashers and dense lists of active dependency edges; count requests, joins, notifications, stalled-graph scans and cause work in the relevant fixtures. Runtime fixture results do not prove all resolver growth bounds. |
| LIFO scheduling changed diagnostic sibling order | Preserve source-order observations of required siblings while retaining LIFO task execution. |

3. **Final evidence and limits.** The root reviewer's independent full native debug command (`cargo test --offline --locked -p garns_resolver -p garns_values -p garns_syntax`) passed **246 tests, 0 failed, 5 held across 26 targets**. The independent affected release run passed **102 tests, 0 failed, 4 held across seven targets**: resolver library, `g6au_decisions`, `g6au_retained_selection`, `g6au_retained_boundaries`, `selection_records`, `probe_sources` and `template_parity`. All **38 Python instrument tests** passed on the root reviewer's independent rerun. Exact commands, logs and result hashes are in the review record above. The four held Stage 6 cases remain zip-length, negative-index, non-list-receiver and typed-value-candidate cases; the fifth debug hold is the pre-existing environment clock test. They are not newly accepted behavior.

   The implementer's separate resolver-only run was 233 passed / 0 failed / 5 held across 19 targets, recorded in `target/rust-takeover-01a19126/g6au-retained-integration-evidence/evidence.json`, SHA-256 `0470dc1a970bbc8896576523ff8aaa302d8e926c357bd9eb0f90f75ed05b6868`; its three log hashes were checked. The earlier focused four-target run was 30 passed / 0 failed / 4 held. The 256/1,024-default production fixture checks open/true/false contexts: each default and admission is performed once per context, replay and guard once, warm queries add no work, all 16 recorded measures stay within 4.5x, and acyclic runs perform no stalled-graph scan. This covers that scalar generator only. The runtime's isolated 21-test debug/release results remain separate feasibility evidence. Work per stalled-graph pass is bounded; arbitrary repeated stall waves do not yet have a global linearity proof.

   Final Stage 5 evidence is `target/rust-takeover-01a19126/stage5-contextual/retained-evidence.json`, SHA-256 `58b1d80e92e20a320af7cde2362693f34747f17eff5c135eee031729151d8973`, tied to the final 127-file native build manifest. All seven referenced evidence-file hashes were checked. Its 38 Python tests comprise 24 historical instrument, seven source-control and seven retained-comparison tests; seven Rust adapter tests pass. The 27 existing source controls were rerun and match 27/27. The 32 new source observations comprise 24 Python root matches and eight approved D-20 differences; direct causal invariants match 24, with eight supports controls unsupported for retained guard-cause comparison. Fifteen mutations were rejected, repeats are byte-identical, and observation adds no semantic rerun or work-counter change. The observer retains shared final-cause/default-facet recipes and pending obligations with source/scope lineage and owner-tagged environment layers; intermediate per-check traces and complete term projection remain unavailable. These are direct causal invariants, not Python cause-DAG equality or reconstructed historical per-use contexts. The frozen population remains **458 missing, zero newly contextual-matched**; no supplementary count substitutes for that denominator. Later native changes require rerunning this evidence.

4. **Authority, review and independent work.** Following D-28, the operator explicitly authorized continuing development in G6AU after this narrow review clears; the root reviewer's GO now satisfies that condition and authorizes the next increment within this direction. Editable components remain resolver template execution, associated tests/parity tools and documentation. Grammar, parser and dependencies remain reference-only here. Gate 0 remains **NO-GO**, separately tracking exception-string repeat instability and baseline analysis differences; this integration neither fixes nor waives those findings, and it does not widen D-7. Full Phases 4-7 still await their Gate A decision. No commit or push is part of this checkpoint.

5. **Effort and next bounded exit.** Measured active-hour/token totals have not been supplied; no amount is inferred from test counts and no new numeric budget was assigned. The implementer reports an initial orchestration draft of 549 formatted lines, 49 above the per-step target, retained together for coherent factory/result wiring and then split to extract eligibility before later steps. The candidate helper grew through separate 451/130/110-line steps and small fixes/tests; no later individual step was reported above 500 lines. This records the overrun rather than claiming every step met the target.

   The next increment now proceeds under the root reviewer's GO: **atomic scalar module primary evaluated requirements: `requires all` entry guard, then primary-fallback requirement**, with authoritative outcome/cause/pending descriptors. A false entry guard reports E_TEMPLATE_REQUIREMENT without candidate work. An unknown entry guard still runs mandatory candidate/default independent validation and cannot hide a hard independent failure, while leaving winner/body/ambiguity unresolved. The fallback local requirement runs only after all registered candidates reject and the primary body is eligible; only that false case changes to E_NO_SPECIALIZATION under D-19. Primary-only or zero-candidate false requirements remain E_TEMPLATE_REQUIREMENT; declaration-only exhaustion does not enter an unreachable local requirement. Retain D-20 rebinding controls. The lead identified no narrower prerequisite for this expression domain. Keep supports/concepts, structural/family/pack/type-default/metadata-bearing forwarding and general recursive-reference paths legacy, retain differential controls, and report covered subcases plus remaining paths. Full slice 3 closure still requires all named production generators, closure cases 4/5/7 and the appropriate contextual evidence.

## Checkpoint G6AU-D28-I2 — atomic primary requirements, 1 November 2026

**Status: root independent review GO for bounded I2 atomic primary entry and fallback requirements.** The review is `target/rust-takeover-01a19126/g6au-primary-root-review/review.json`, SHA-256 `15114917758ea07160a1ea3bc07d27d90f0aa63b86ab3cddb3844aa864e6af73`; its 19 referenced evidence hashes were checked when finalizing this checkpoint. This accepts the declared increment only. Full slice 3, formal Gate A and the historical contextual comparison remain open; no acceptance ledger state changes.

The **accepted build object** is `/var/folders/02/bn9c9g2x5qj8bb42zb857p7c0000gn/T/g6au-primary-accepted-c9jbrvci`, `manifest.json` SHA-256 `dfefeed39582e023fe1a8458ad4133a618c1f86f3e6775363ac5920d612d0b32`, with **131 inputs including both shared fixtures**. The broad-run object was `/var/folders/02/bn9c9g2x5qj8bb42zb857p7c0000gn/T/g6au-primary-final-z56ruzw5`, manifest SHA-256 `56fc62b47f58afcb3e9c9f5d22e0ca99940164eb0100714508e890f5f40c69d4`. The post-repair adapter-tested object was `/var/folders/02/bn9c9g2x5qj8bb42zb857p7c0000gn/T/g6au-primary-reviewed-xc8u2vvp`, manifest SHA-256 `da31cbb63b5525883e11e3efe18ebf27fef58940338e8c161356518bdcf03c32`. All three contain 131 inputs. Comparing every entry confirms exactly two observer/test changes from the broad-run object: `native/resolver/src/templates/parity/retained.rs` and `native/resolver/tests/template_parity.rs`. The final accepted object differs from the adapter-tested object only by one verified rustfmt expression line wrap in `retained.rs`. The broad runs below are not a fresh full run of the final object, and no I1 result is reused as I2 evidence.

1. **Ledger counts and covered subcases.** No acceptance state changes. Gate A remains 242 frozen rows: 33 passed, 21 failing, 35 unimplemented, 152 unverified, 1 blocked, with the G6AU-S3-1 closing-stage counts unchanged. Phase 4 remains 46 frozen plus P4-047; Later phases 53 frozen plus L-054; the contract 186 frozen plus T-S21. The two added acceptance rows remain unimplemented. I2 adds evidence for atomic primary entry/fallback requirements, the D-19 exhaustion distinction, D-20 pending/rebinding, caller projection and their growth subcases. These do not cover all cells of the selection, causal-boundary or complexity rows. The historical contextual denominator remains 458, all still open.

2. **Implemented boundary and semantic order.** After registration completes, eligible module applications now retain both `requires all` entry and primary-fallback evaluated requirements. Each record distinguishes absent, present-but-unreached, true, false, pending and failure, with its source, scope, environment, canonical cause and unresolved obligations. Arithmetic, matching and scalar admission remain synchronous leaves. Inputs and referenced outer bindings must remain atomic under the existing preflight; supports, concepts, packs, structural/family checks, type defaults, metadata-bearing forwarding and general recursive/member references remain on existing routes. No partially executed retained operation restarts the legacy selection.

| Implemented case | Recorded behavior and source check |
|---|---|
| False or failed entry requirement | `task` returns before requesting candidate producers; the retained entry cause owns the diagnostic. False reports E_TEMPLATE_REQUIREMENT. |
| Unknown entry requirement | Candidate producers and mandatory independent checks still execute. Hard candidate failures and reached fallback failures retain their own decisive causes; otherwise an unresolved entry prevents definitive winner/body/ambiguity publication. |
| Local fallback requirement | Requested only when ranking has no candidate and the primary is not declaration-only. Viable or pending candidates and declaration-only exhaustion leave the local requirement unreached. |
| False local requirement | With registered candidates exhausted, `ExhaustionPlusPrimary` records the rejection and primary causes and reports E_NO_SPECIALIZATION under D-19. With zero registered candidates, it remains E_TEMPLATE_REQUIREMENT. An actual local evaluation failure keeps its own failure cause rather than borrowing earlier successful entry evidence. |
| Projection and repeats | Failure projection consumes retained requirement causes without re-evaluation; pending outcomes retain explicit recheck descriptors, exported by the observer. Tests cover closed failures, captured causes, warm/reversed caller order, and true/false rebinding. |

These statements were checked against `retained_requirements.rs`, `task`/`finish_retained_selection` in `retained_selection.rs`, `retained_eligibility.rs`, and the eleven source tests in `g6au_retained_requirements.rs`. I1's fixed-hasher and dense-active-edge corrections remain unchanged.

3. **Final evidence and limits.** On the `56fc62b...` I2 freeze, the root reviewer's independent full native debug run passed **264 tests, 0 failed, 5 held across 28 targets**; the affected release run passed **120 tests, 0 failed, 4 held across nine targets**. Commands and totals are in that snapshot's `native/root-results.json`, SHA-256 `bb64e87ee8c666aba19a251b2d2fdd7db7867b425a49b0989d339893ebe224de`. The earlier observer's unchanged-work check covered Store counters only; its `scope_file` query also incremented Core provenance while serializing source context. This made the accounting claim incomplete without changing semantic outcomes. The repaired `da31cbb...` object reads the existing `file_scopes` mapping, monitors all seven Core counters alongside Store counters, and adds a regression. The root reviewer independently ran its adapter tests: **12 passed in debug and 12 passed in release**, with no failures. The accepted object adds only the verified formatting change described above. These targeted checks and earlier broad runs are not summed or described as one final full-suite run. I1's narrower counter evidence remains historical; this correction does not retroactively extend what I1 measured.

   The implementer's separate manifest is `target/rust-takeover-01a19126/g6au-primary-integration-evidence/evidence.json`, SHA-256 `6d82a10ed110f43d9e410f6510acd188295a2dd997a56ec8c3ee65a081035436`. Its nine source hashes and three log hashes were checked. The implementer's full resolver run recorded **246 passed, 0 failed, 5 held across 21 targets**. A separate rerun of `g6au_retained_requirement_growth` passed its one test; the eleven requirement source tests and two direct leaf/registration unit cases are active. The root's independent tests and GO are separate from this implementer evidence. The four held semantic cases remain P3-046 zip length, two P3-089 indexing cases and P3-175 typed-candidate registration; the fifth debug hold is the existing environment clock test.

   The growth test uses 256 and 1,024 distinct primary instances, each with an evaluated entry and fallback requirement. It asserts exactly N entry evaluations, N fallback evaluations and N retained selection records, with all 31 measured work/storage counters within 4.5x. Distinct warm aliases in reverse order add zero semantic producer work; ordinary lookup/storage work is still included in the full growth measurements. Acyclic fixtures perform no stalled-graph scan. This demonstrates that generator's behavior, not every slice 3 growth case or a global bound for repeated stall waves.

   Final Stage 5 evidence is `target/rust-takeover-01a19126/stage5-contextual/primary-requirements/evidence.json`, SHA-256 `f1dc958442ce8f15bb90b0031dd66515c2da0c0daba24c8de5a57d4edc54bd4e`, with code manifest SHA-256 `808d45e75d5175d77fd2a1b52dfee3ec1a95a27affebe3e6bb2e7d267d512727`. All 17 evidence pins and 17 code/tool/binary pins were checked. The root reviewer independently reran **61 Python tests**, the comparison and all **25 mutation controls**; all passed. Fifteen fixed atomic-primary sources across 30 fresh registration sessions produce **164 source outcomes: 140 Python matches, 20 approved D-20 differences and four approved D-9 differences**, with **164/164 direct requirement-cause invariant matches**. D-9's four differences are the `Hard` query in the closed-local-after-true-entry case; D-19's exhaustion-code controls match Python and introduce no new baseline-difference category.

   The refreshed prior 32 retained controls give 24 Python matches and eight approved D-20 differences, with 24 direct causal matches and eight supports controls still unsupported for retained guard-cause comparison. The prior 27 source controls match 27/27. All three complete output pairs are byte-identical across fresh-process repeats. Direct causes are reviewed invariants, not Python proof-DAG parity; cross-language positioned diagnostics/messages and intermediate operation traces remain unestablished. None of these source observations reconstructs a historical per-use context: the frozen **458 remain missing, with zero newly contextual-matched**. The final evidence records unavailable term shapes and service coverage. Refresh affected evidence after later semantic source changes.

4. **Scope and outside-scope discovery.** I2 is the atomic primary-requirement increment authorized after I1 review. Its resolver, tests, observer and documentation changes stay within D-28; grammar, parser and dependencies remain reference-only. The root reviewer filed confirmed pre-existing registration-order/cache defect [X-5](RustResolver-Continuation-Findings.md#x-5-evidence-and-scope-1-november-2026), with evidence in `target/rust-takeover-01a19126/g6au-registration-review/`. I2's `!registered` precondition keeps retained execution ineligible until registration completes. It does not repair legacy selected/member/query caches or already-reduced specialization patterns, and no broader repair is authorized or claimed. Gate 0's separate NO-GO findings remain open under their existing scope. No commit or push was made.

5. **Effort and next proposed work.** Active hours and tokens remain unmeasured; no new numeric budget was assigned. The implementer reports production steps of **277, 375 and 39 changed lines**, all within the per-step target. The 502-line requirement test file was built in an initial approximately 300-line step and approximately 202 lines of follow-up cases; the growth test is a separate 120 lines.

   **Next proposed increment, not implemented or dispatched by this checkpoint:** one positive `supports(F[atomic arguments])` guard where `F` meets I2 eligibility. Share the retained child selection and project its causes at the current caller boundary; do not run a recursively nested driver. Require pending, hard-failure, warm/reversed-order and growth controls. Nested supports, member traversal, concepts and structural forwarding are outside that proposed increment. The broader general-reference/pack/type-default migration, X-5 repair, Gate 0 findings, full slice 3 closure cases/generators and the historical contextual comparison remain separate open work. No further implementation was dispatched in this review turn, and no acceptance ledger state or commit changed.

## Checkpoint G6AU-D28-I3 — single positive supports guard authorized, 1 November 2026

**Status: authorized and in progress; I3 source, test, differential and growth evidence pending.** After discussion, the operator explicitly said “we can proceed with next slice.” This starts the bounded proposal recorded at I2. It does not change I2's GO or claim that I3 has passed review. Work proceeds autonomously within this task brief; no further approval hold is introduced.

1. **Ledger counts.** No state or denominator changes. Gate A remains 242 frozen rows: 33 passed, 21 failing, 35 unimplemented, 152 unverified, 1 blocked, with the G6AU-S3-1 closing-stage counts unchanged. Phase 4 remains 46 frozen plus P4-047; Later phases 53 frozen plus L-054; the contract 186 frozen plus T-S21. Both added acceptance rows remain unimplemented. All 458 historical contextual records remain open. Authorization is not acceptance evidence.

2. **Deliverables and implementation boundary.** Migrate one positive `supports(F[atomic arguments])` **candidate guard**, where the child family `F` satisfies I2's eligibility, onto a scheduler shared by parent and child selections. The actual child execution must retain the authoritative success/failure result and causes; the parent consumes them through its current caller context without rerunning selection to infer causes. Preserve existing matching, admission, ranking, primary requirements, body barriers and diagnostic rules. Do not create a recursively nested driver. State the actual admitted source forms before claiming coverage: nested contextual framing is an execution mechanism, while implemented nested supports chains are a separate scope claim that is not made here.

3. **Required evidence, not yet available.** Tests must cover ordinary success, genuinely dependent rejection versus closed/hard failure, pending-to-concrete rebinding, shared child reuse across callers, warm and reversed caller order, and mandatory independent siblings. Verify LIFO scheduling and batched dependency requests, contextual cycle diagnostics, reliable failure/cancellation retirement, and subsequent clean queries. Keep scheduler `Poll::Pending` separate from completed semantic pending and preserve D-20's outcome-dependent pending rule. Declare the production growth generator and count scheduler, dependency/join, cause/projection and retained-storage work under the existing bounds. Retain differential checks and explicitly distinguish supplementary source observations from the frozen historical population. No source test or growth result is credited at this start checkpoint.

4. **Components, owners and exclusions.** Editable components are `native/resolver` execution/projection, associated focused tests/parity tools and continuation records in G6AU. Grammar, parser and dependencies remain reference-only. The implementation lead is `g6au_slice1`; focused tests are owned by `g6au_stage6_cases`; `review_context` provides read-only source review; the root reviewer independently checks the frozen object. General member traversal, concepts, structural forwarding and broader nested-support source forms are outside this bounded guard migration. I2's registration eligibility boundary remains; X-5's legacy registration/cache defect is separate and is not repaired by this authorization. Gate 0's separate findings and full Phases 4-7 retain their existing boundaries.

5. **Effort and next exit.** This is an authorization/start checkpoint; I3 effort and test evidence have not yet been measured, and no new numeric budget was specified. The next bounded exit is a frozen I3 candidate with an exact eligibility statement, source tests, differential observations, cleanup/cycle evidence, counted growth and independent root review. Full slice 3, formal Gate A, historical contextual reconstruction and broader migration remain open. No acceptance ledger change, commit or push is part of this checkpoint.

## Checkpoint G6AU-D28-I3-C1 — shared positive-support integration accepted, 1 November 2026

**Status: root independent review GO for bounded I3, one positive scalar support guard with shared parent/child scheduling.** The review record is `target/rust-takeover-01a19126/g6au-support-root-review/review.json`, SHA-256 `b18e5514f4782793908eaee3c108df5c28c7dcc33bb61423c9f352417777ff53`; all 44 pinned evidence files were checked when finalizing this checkpoint. I2 GO remains unchanged. This accepts the declared I3 form only, not full slice 3 or formal Gate A; no acceptance ledger state changes.

The broad-run snapshot is `/var/folders/02/bn9c9g2x5qj8bb42zb857p7c0000gn/T/g6au-support-final-jc0o4kn6`, `manifest.json` SHA-256 `a3ec36734fda44c62a5c948d6ce0e7c5d74b2819584382d1a1ecc6369ff1232e`. The **accepted final object** is `/var/folders/02/bn9c9g2x5qj8bb42zb857p7c0000gn/T/g6au-support-reviewed-hctgimnj`, manifest SHA-256 `076118926601787daf8221a2047ffffb439ca9499f39d73944b37421f6bc850f`. Both contain **144 inputs, including all three shared fixtures**. Comparing all entries confirms a single changed file, `native/resolver/src/templates/parity/retained/metrics.rs`: one line exposes the existing recipe-abstraction and recipe-instantiation counters without changing them. No semantic code, test or fixture changed in that delta. The root reviewer verified all final inputs and independently reran the affected adapters in debug and release. Those checks remain distinct from the broad runs; no fresh full-suite run of the final observer object is claimed.

1. **Ledger counts and narrow contribution.** No acceptance states change. Gate A remains 242 frozen rows: 33 passed, 21 failing, 35 unimplemented, 152 unverified, 1 blocked; its closing-stage counts are unchanged. Phase 4 remains 46 frozen plus P4-047; Later phases 53 frozen plus L-054; the contract 186 frozen plus T-S21. Both added acceptance rows remain unimplemented. I3 contributes one positive-support source form and its causal, shared-child and growth controls; it does not cover every support, recursion or contextual cell. All 458 historical contextual observations remain missing, with zero new historical matches.

2. **Exact production boundary.** The admitted candidate guard is one positive whole `supports(bareLexicalModule[atomic arguments])`, permitting only transparent parentheses around that form. The child satisfies I2 eligibility and has evaluated-only guards; candidate-local child declarations are excluded because their default-prefix lexical ownership has not migrated. Qualified/member operands, compound or negative supports, nested supports chains, concepts, structural forwarding, packs, type defaults and general recursive references stay on the existing route before retained work begins. An ineligible outer legacy operation may still consume an eligible inner component; that does not migrate the outer operation. Atomic formation, arithmetic, matching, scalar admission and primary source binding remain synchronous leaves. Existing source binding may revisit independent supplied expressions after a soft error; this increment makes no new once-only claim for that inherited path.

| Candidate behavior or repair | Implemented mechanism and limit |
|---|---|
| Parent and child execution | The parent requests child selection from the same retained runtime, sharing child jobs/results; no recursively nested driver is introduced. Source tests cover distinct parents and dependent-versus-written callers sharing an identical child. |
| Positive support causes | Cache the child's canonical interface recipe once from its actual requirement and relevant selection witnesses, then project it through each caller. Neither selected-member provenance nor a union of all supplied values substitutes for decisive evidence. Per-caller projection still visits the distinct recipe DAG it needs. |
| Child publication | Borrow the shared result and check cached failure/selection before cloning its candidate payload. Only first publication copies that payload; later waiters consume the retained record. `retained_publication_rows` counts child publication copies, not the separate once-per-root result copy. |
| Pending and hard outcomes | Preserve child pending obligations and rebinding without entering a possible parent body; mandatory independent siblings still run. Ambiguity and intrinsically hard failures remain hard. Hard probe failures carry closed evidence. |
| Early producer failure | Preserve the original E_ALIAS_LIMIT resource diagnostic rather than masking it as a missing-record E_INTERNAL. Publish `execution_complete=false` when execution aborted before a complete record; the observer marks candidate/requirement details unavailable instead of turning placeholder metadata into fabricated unreached results. Warm queries reuse the failure record, and later healthy queries remain usable. |
| Recursion evidence | Generic runtime deep-chain, cycle, LIFO and retirement tests establish the shared mechanism. The production nested/self-support tests demonstrate that those source paths are excluded; they are not migrated nested-support-chain or contextual-cycle coverage. |

These claims were checked against `retained_eligibility.rs`, `retained_support.rs`, `retained_selection/support_task.rs`, child publication in `retained_selection.rs`, and the observer's incomplete-execution branch. I1's fixed-hasher/dense-active-edge policy and I2's registration-completion precondition remain in force.

3. **Final evidence and limits.** The implementer's manifest is `target/rust-takeover-01a19126/g6au-support-integration-evidence/evidence.json`, SHA-256 `c8b03f844bc13800095a0c6153aacc3f1089534b7c74f1a85877940335417f55`; all **18 source hashes and four log hashes** were verified. Seventeen new active tests comprise ten support cases, five edge cases and two growth tests. The final focused run reports **33 passed, 0 failed, 0 ignored across five targets**, covering these seventeen and sixteen prior migration controls. The runtime regression suite reports **21 passed**, and a direct helper boundary/original-error unit passed separately. The initial broad implementer run had one old counter-expectation failure and nineteen holds at compilation time; it is historical diagnostic evidence, not a final result. Two existing tests now assert the exact extra retained parent admissions/guards caused by migration rather than incorrectly requiring those counters to remain zero; the changed assertions passed in the final focused run.

   The root reviewer's broad debug result is **286 passed, 0 failed, 5 held across 32 targets**, and its affected release result is **142 passed, 0 failed, 4 held across 13 targets**, on the `a3ec367...` snapshot. Exact commands and totals are in that snapshot's `root-results.json`, SHA-256 `f9751a2a6e21a82f55b9648d0eaac82d13f0001c187f5a7338358e53849ef490`. On the final `0761189...` object, both affected adapter targets independently pass **15 tests in debug and 15 in release**, with zero failures. The root reviewer also reran the two identical baseline source controls: the simple support control passes on both I2 and I3, while the causal consumer that failed on I2 now passes on I3. The four held semantic cases remain P3-046 zip length, two P3-089 indexing cases and P3-175 typed-candidate registration; the fifth hold is the existing environment clock test. No hold was silently treated as accepted behavior.

   Three production workloads at 256/1,024 cover: one root with many support guards sharing a child with many defaults; sequential roots consuming a precompleted negative child; and many parent instances consuming a positive child with many rejection records. All **43 measured counters** stay within 4.5x, and warm semantic work is zero. The positive case specifically checks that interface aggregation is cached and publication avoids repeating the child's metadata scan. These fixtures do not prove arbitrary nested support chains, simultaneous cold-waiter fanout or a global bound for every resolver path, per-caller DAG shape or repeated stall wave.

   Independent root evidence is retained under `target/rust-takeover-01a19126/g6au-support-root-review/`. Its `baseline/baseline.json` (SHA-256 `ec96f79fb5fe81926522f3bbbc4c8234e4872119f35f54643e0e336657681f60`) records a passing simple support control and a failing positive-interface-proof consumer on the accepted I2 base: E_CONSTANT_UNSUPPORTED, “selected successful support guards need exact interface proofs.” I3's normal `successful_application_support_has_a_proof_for_a_legacy_causal_consumer` test repairs that concrete T-S05 boundary; it does not close every T-S05 context. Separate `resource-review/resource-evidence.json` (SHA-256 `e28811e6b1a28f9c51627e3f25c742e603e037a3382e8c1f0ca2a2941c23fe76`) and `complexity-review/positive-interface-growth.json` (SHA-256 `6c8e8ae63f9cab69819e0a21b4d766554cc773d6d6ca839e83f7bade9b2f63c7`) preserve the resource mutation control and independent positive-child scaling probe with their stated limitations. These are supporting evidence, not a gate verdict.

   Final Stage 5 evidence is `target/rust-takeover-01a19126/stage5-contextual/supports-child/evidence.json`, SHA-256 `869cf76ae49a7130d567cbd768a5f173d7d431a34b81a728d35e38fb411e0de9`; its code manifest is SHA-256 `188622c30d2329219d2a7a307ea6aaeccb95774ba7c7ec857be9e2c102217285`. All **28 evidence pins and 25 code/tool/binary pins** were verified. The root reviewer independently ran **93 Python tests**, the actual comparison and **30 mutation controls**; all passed. Four fixed sources across eight fresh sessions produce **64 observations: 56 Python matches, four D-20 pending-child-entry differences and four existing D-9 closed-local-after-true-entry differences**, with **64/64 direct causal invariant matches**. The ambient `Flag=false` soft rejection matches Python; it is not another D-9 difference. An independent `MissingDefault` remains hard E_NAME even when the child's entry is unknown.

   The root reviewer independently checked 32 repeated queries with no added retained, scheduler or recipe work, and both source orders share two canonical children across five support edges. These sequential checks prove memo reuse, not simultaneous in-flight fanout or retirement. The refreshed 164 primary controls retain 140 Python matches, 20 D-20 differences, four D-9 differences and 164 direct causal matches. The 32 retained controls retain 24 Python matches, eight D-20 differences, 24 causal matches and **eight explicitly unsupported causal observations**. The 27 source controls match 27/27. All four complete output batch pairs are byte-identical across fresh-process repeats; the I2 artifacts remain preserved.

   Direct causal invariants are not Python recipe-DAG equality or exact cross-language diagnostic position/message parity. Incomplete executions retain their known failure and explicit unavailable trace fields; no fabricated unreached facts satisfy the comparison. No supplementary source observation reconstructs a historical context: **all 458 remain missing, with zero newly contextual-matched**. Later semantic changes require refreshed evidence.

4. **Scope and remaining work.** This remains the user-authorized I3 guard migration in `native/resolver`, associated tests/parity tooling and documentation. Grammar, parser and dependencies remain reference-only. X-5's pre-existing registration-order/cache defect is neither repaired nor newly authorized; the registration guard is containment only. Gate 0's separate NO-GO findings remain open. Full slice 3's other source forms, closure cases and generators, historical contextual replay, and cross-language positioned diagnostic/message parity remain unfinished. No commit, push or acceptance ledger change is recorded.

5. **Effort and next proposed work.** Active hours/tokens remain unmeasured and no new numeric budget was specified. The implementer reports separate cohesive moves of the 241-line task function and 205-line completion methods after a byte-preserving split feasibility check; the automatic grouping was reviewed and not applied. Shared-job orchestration/publication, preflight/cache, support tasks and observations were separate edits. The support helper began at 416 lines and reached 475 through later bounded fixes, with direct tests moved separately into an enclosing test module; cumulative file size is not presented as one edit.

   **Next proposal only:** define a bounded migration of nested positive supports through the shared runtime, with eligibility that terminates safely in the presence of cycles, explicit symbolic termination, context sharing and growth checks. Specify admitted source forms and concrete cycle/pending/retirement controls before implementing it; I3's generic scheduler evidence does not supply that production coverage. No further implementation was dispatched in this review turn. The existing holds, historical 458 contexts, X-5, Gate 0 and the rest of slice 3/Gate A remain open. No ledger state, commit or push changed.

## Checkpoint G6AU-D28-I4 — nested positive supports authorized, 1 November 2026, 10:04 AEDT

**Status: authorized and in progress; I4 implementation, test, growth and historical-replay evidence pending.** The operator said “Okay. Proceed” to nested positive-support migration, with historical contextual replay in parallel and concepts following after review. This is the start brief, not I4 acceptance. Work proceeds autonomously within the boundary below; no new approval hold is introduced.

The starting commits were verified as member `3649a2d4982800d8d30ce8ed91dcde04dc9c6d7a` and workspace `afc0547238ffa080bd3810fe90da456316f8201c`; `gwz status` was clean before this documentation update. Earlier no-commit statements describe their dated checkpoints. They do not contradict this subsequently committed base and do not authorize another commit in I4.

1. **Ledger counts.** No row or denominator changes. Gate A remains 242 frozen rows: 33 passed, 21 failing, 35 unimplemented, 152 unverified, 1 blocked, with the G6AU-S3-1 closing-stage counts unchanged. Phase 4 remains 46 frozen plus P4-047; Later phases 53 frozen plus L-054; the contract 186 frozen plus T-S21. The two added acceptance rows remain unimplemented. At this start, all 458 historical contextual records remain missing, with zero newly contextual-matched. I2/I3 bounded GO decisions remain valid for their accepted objects; they do not prove I4 behavior.

2. **Deliverables and semantic boundary.** Migrate nested execution of the existing positive atomic support form onto the shared parent/child runtime. Cover deep chains and shared graphs, eligibility that terminates in the presence of cycles, explicit symbolic termination, contextual cycle diagnostics, pending-to-concrete rechecking, independent hard failures and genuinely dependent rejection, reliable failure/cancellation retirement and subsequent usable queries. Preserve the authoritative result with its causes, caller-specific projection and provenance, LIFO scheduling, batched dependency requests, mandatory known siblings, and the separation of scheduler `Poll::Pending` from completed semantic pending. No language-semantic change is authorized by choosing this execution mechanism. The implementation lead and test owner are coordinating the exact admitted source forms and exclusions; this start checkpoint does not claim that any nested form has already migrated.

3. **Parallel historical replay and required evidence.** Stage 5 proceeds on the frozen 458 per-use contexts in parallel with production work. Preserve every record identity, predicate, category and denominator; retain unavailable contexts explicitly. Reconstruct actual bindings, use provenance and failure boundaries rather than replacing the population with authored source fixtures. Existing supplementary controls remain controls. I4 must supply source-level deep/shared graph cases, concrete cycle/pending/failure/retirement controls, cold/warm and caller-order checks, and growth accounting for scheduler/dependency, eligibility, cause/projection and retained-storage work. State generators and bounds before reporting results. Generic runtime tests or I3 sequential memo reuse alone do not establish those production properties. No test, growth ratio or historical comparison is passed at this start checkpoint.

4. **Editable components, ownership and exclusions.** Only `native/resolver`, associated tests/parity tools and documentation in G6AU may change for this increment. Grammar, parser and dependencies remain reference-only. `g6au_slice1` leads implementation; `g6au_stage6_cases` coordinates focused source and growth tests; the root reviewer independently validates the final frozen object and reconciles observed limitations. Exact admitted syntax and contextual keys must be made explicit as the bounded implementation is defined. X-5's pre-existing registration-order/cache defect and Gate 0's separate NO-GO findings remain independent; I4 does not authorize their broader repair. Concepts follow after review and are not migrated in I4. Broader unlisted services and full Phases 4-7 retain their existing boundaries.

5. **Effort and next exit.** No new numeric budget was specified; I4 active effort and outcome evidence are not yet available. Next exit is a frozen nested-support candidate with an exact eligibility statement, source and growth results, contextual replay progress with unchanged population accounting, and root independent review. At completion, reconcile the precise tested object and limitations supplied by the root reviewer. Full slice 3 and Gate A remain open. This documentation step changes no acceptance state and performs no commit or push.

## Checkpoint G6AU-D28-I4-D1 — source boundary and confirmed baseline defects, 1 November 2026

**Status: baseline evidence confirmed; repairs and I4 acceptance pending.** The implementation lead and test owner confirmed the intended source contract below. The root reviewer independently preserved a missing nested-success proof and a separate quadratic shared-failure projection shape on the committed I3 base. No I4 result is claimed.

1. **Ledger counts and authority.** No row or denominator changes. Gate A remains 242 frozen rows: 33 passed, 21 failing, 35 unimplemented, 152 unverified, 1 blocked; the G6AU-S3-1 closing-stage counts remain unchanged. Phase 4 remains 46 frozen plus P4-047; Later phases 53 frozen plus L-054; the contract 186 frozen plus T-S21. Both added acceptance rows remain unimplemented. All 458 historical contexts remain open. The operator's I4 authorization covers the bounded shared-support growth repair; no rule change or additional approval hold is introduced.

2. **Confirmed I4 contract and planned tests.** The intended admitted form recursively repeats I3's whole positive `supports(bareLexicalModule[atomic scalar arguments])` candidate guard. Primary requirements stay evaluate-only; atomic formation, defaults and constraints retain their existing rules. Compound, member/qualified and concept forms and candidate-local child declarations remain excluded. Iterative cycle-safe preflight must certify the complete reachable source closure before tasks, including unsupported outgoing edges from cycles. Same-instance cycles stay hard; distinct-instance recursion uses the existing configured `max_depth`; symbolic results terminate as completed semantic pending, without partial legacy restart. Validate required independent slots/replays, then demand the guard only if no definite rejection or hard result remains. Budget-sensitive cache treatment is still under review.

   The test owner's plan covers successful/soft/closed-hard chains, ambient pending and body exclusion, diamonds and context sharing, self/mutual cycles with viable-sibling and source-order error controls, bounded distinct-instance recursion, finite two-formal true/false termination, rejection before guard demand, and unsupported edges from a cycle. Growth cases include the shared negative wide child below, deep chains with distinct ambient witnesses, and closed/carried proof chains. Repeated cycles in fresh contexts will be distinguished from repeated stalled-graph passes within one driver. These are planned obligations, not passing tests.

3. **Independent frozen baseline.** The source is committed member `3649a2d4982800d8d30ce8ed91dcde04dc9c6d7a`, frozen at `/var/folders/02/bn9c9g2x5qj8bb42zb857p7c0000gn/T/g6au-i4-baseline-ol5h8nrq`. Its manifest SHA-256 is `c565e1a32b52047c51127789463c27bb8dff23432ba61ff9f4b25ea21c98d61d`, with 144 pinned source inputs. The external probe is `/var/folders/02/bn9c9g2x5qj8bb42zb857p7c0000gn/T/g6au-i4-root-probe-m_33jhec/tests/nested.rs`, SHA-256 `d57a9a077183cd19b763cf7607a269267bc84d61f9eeecaef79d2994e7c03752`. Its sibling `baseline.log`, SHA-256 `62f37e31d801157d0e24dd6f9455176cb02824cc74cde7f62bc11c522880481c`, records the eight-level positive chain failing with E_CONSTANT_UNSUPPORTED for missing successful-support interface proof, while the negative chain returns the expected E_NO_SPECIALIZATION. The test stops at the first positive assertion, so its later 32/128 settings are not claimed as executed baseline results. Repaired execution remains pending.

4. **Confirmed shared negative-child growth defect.** The separate synthetic generator gives one parent N distinct support guards that resolve to the same child application; that child has N rejecting candidates. The authored expected result is Integer, and the recorded probe establishes a concrete successful result plus warm success. Its optional Integer-equality check can be skipped because it looks up the sibling `Expected` alias in `Result`'s own scope; it is not credited as an exercised expected-type assertion. Source size grows about fourfold, while both `selection_projections` and `recipe_instantiations` grow sixteenfold; scheduler work and child publication remain about fourfold. The confirmed growth finding rests on those counted operations, not timing extrapolation or the optional type check.

| Measure | N = 256 | N = 1,024 | Growth |
|---|---:|---:|---:|
| Source bytes | 41,322 | 165,810 | about 4.01x |
| Selection projections | 65,536 | 1,048,576 | 16x |
| Recipe instantiations | 65,536 | 1,048,576 | 16x |
| Retained tasks | 1,538 | 6,146 | about 4x |
| Retained polls | 2,565 | 10,245 | about 4x |
| Child publication rows | 256 | 1,024 | 4x |

   Evidence: `/var/folders/02/bn9c9g2x5qj8bb42zb857p7c0000gn/T/g6au-i4-complexity-1mzk7s8t/negative-wide-baseline-results.json`, SHA-256 `849fd71df02ab5d29597127f5285af0db6d11145ccaa708943da02482c1966b7`. Its adjacent `negative-wide-baseline-manifest.json` has SHA-256 `f92102a095dbe5a9732bc16d9bee2d2ccbae0623bd15771ec7fd3fc58f9c958c`. All 13 source/tool/binary/result pins matched at the initial documentation check; the later audit found the reused directory's `Cargo.toml` and compiled probe binary had changed, while the other 11 pins, including sources and raw results, still matched. Preserve the historical manifest rather than claim the current directory reproduces all pinned build inputs. The record also preserves smaller 32/128 controls. This is a confirmed complexity defect on this particular committed-I3 shape. I3's earlier measured workloads remain accurately reported but did not cover many consumers of a wide rejected child; their bounded GO did not establish a global complexity result.

5. **Bounded repair and next evidence.** The root assigned the production lead to reuse the canonical combined failure proof before caller-specific projection, within the already authorized shared-support growth requirement. Preserve failure classification, decisive causes, source/caller boundaries and observable outcomes. The repair must re-run the exact negative-wide sources and preserve the positive/narrow/shared controls, with an unconditional expected-result check and a separately frozen probe build. No repair result or new bound is claimed here. Active effort is unmeasured and no new numeric budget was set. Historical replay continues separately in parallel; concepts remain later work after review. X-5 and Gate 0 retain their separate scope. I4 acceptance, full slice 3 and Gate A remain open; no ledger change, commit or push was made.

## Checkpoint G6AU-D28-I4-D2 — corrected intermediate probes and remaining proof-growth defect, 1 November 2026

**Status: finite nested controls and shared negative-child repair demonstrated on an intermediate snapshot; ambient proof growth still fails. No I4 acceptance.** Corrected v2 evidence supersedes the v1 comparison while I4-D1's original observations and provenance caveats remain historical. This is work within the authorized I4 shared/deep-graph growth requirement, not a new external scope or language rule.

1. **Ledger counts.** No state or denominator changes. Gate A remains 242 frozen rows: 33 passed, 21 failing, 35 unimplemented, 152 unverified, 1 blocked; closing-stage counts remain unchanged. Phase 4 remains 46 frozen plus P4-047; Later phases 53 frozen plus L-054; the contract 186 frozen plus T-S21. Both added acceptance rows remain unimplemented. The historical 458 contexts remain open. Intermediate passing cases do not close their whole rows or I4.

2. **Frozen objects and corrected verification.** The first I4 snapshot is `/var/folders/02/bn9c9g2x5qj8bb42zb857p7c0000gn/T/g6au-i4-first-x1a31kam`, manifest SHA-256 `a50c7d62f2f5b54efafd6a1b9384ac4929df838ed5b17bee114bff4ce7b1cf21`, with 144 source inputs. Immutable v2 probe copies are under `/var/folders/02/bn9c9g2x5qj8bb42zb857p7c0000gn/T/g6au-i4-complexity-v2-w16mbssb/`: `baseline/manifest.json` SHA-256 `da175f239e38519c9ed23daed0750002aeffb97a71107ef97ae9402cd03d08d9` (22 verified pins) and `first-i4/manifest.json` SHA-256 `be840d2dbc84816317a4e570189044ebf9dc24d2967f3008151454a203808eb9` (30 verified pins). The harness now looks up mandatory `Expected` in `Test`, requires its resolution, and unconditionally checks Integer equivalence in every negative-wide case. Other modes require concrete success or E_NO_SPECIALIZATION at root F0, and compare warm outcomes. Source inspection and all manifest pins were checked; this corrects v1's optional assertion and reused build-directory limitations without rewriting them.

3. **Demonstrated improvements, limited to these probes.** The root's unchanged nested test source is byte-identical to the baseline test in I4-D1. Its repaired log `/var/folders/02/bn9c9g2x5qj8bb42zb857p7c0000gn/T/g6au-i4-root-fixed-4ze2im5a/repaired.log`, SHA-256 `92d94c11c79897c44b21450ce1c63bdbdab96897f9d9a7543f484166c3a8f726`, passes at all three depths, 8/32/128: both initial and repeated positive results equal the expected Text, and negative results are E_NO_SPECIALIZATION. This is one parameterized test, not an unbounded recursion or full cycle/retirement result.

   The v2 `baseline/results.json` has SHA-256 `03c9829d2de7c2f0883cc8261837e521f92cc23d9562c266b3e243fc094237a5`; `first-i4/results.json` has SHA-256 `97aa4b1aa6b0e5f8067ea1df09a92ac8467b4a63e01b91a921b2408c9cbeb71d`. Both run the same negative-wide source sizes, including 41,322 bytes at N=256 and 165,810 bytes at N=1,024, with mandatory Integer assertions exercised.

| Negative-wide work | N = 256 | N = 1,024 | Fourfold-size growth |
|---|---:|---:|---:|
| Baseline selection projections | 65,536 | 1,048,576 | 16x |
| First-I4 selection projections | 256 | 1,024 | 4x |
| Baseline recipe instantiations | 65,536 | 1,048,576 | 16x |
| First-I4 recipe instantiations | 256 | 1,024 | 4x |
| First-I4 combined failure-recipe visits | 256 | 1,024 | 4x |

   This demonstrates the bounded shared negative-child repair on that generator. The smaller 32/128 controls also execute with mandatory assertions. It does not establish all I4 growth bounds or validate later unpinned source changes.

4. **Remaining confirmed ambient proof-growth defect.** The same first-I4 snapshot is tested on chains with distinct ambient witnesses, on both successful and failing paths. Positive source size grows from 5,320 to 21,491 bytes at N=32/128; negative source size grows from 6,661 to 26,701 bytes. The mandatory outcome checks pass, but proof work grows approximately fifteen- to sixteenfold while task counts remain approximately fourfold:

| First-I4 ambient-chain work | N = 32 | N = 128 | Growth |
|---|---:|---:|---:|
| Successful chain: recipe abstractions | 3,320 | 50,168 | about 15.11x |
| Successful chain: recipe instantiations | 1,081 | 16,633 | about 15.39x |
| Successful chain: retained tasks | 157 | 637 | about 4.06x |
| Failing chain: recipe abstractions | 3,261 | 49,917 | about 15.31x |
| Failing chain: recipe instantiations | 1,023 | 16,383 | about 16.01x |
| Failing chain: retained tasks | 224 | 896 | 4x |

   These measured source shapes fail the existing growth obligation; the fixed negative-wide case does not conceal them. No global complexity conclusion is drawn from scheduler counts alone. The root assigned canonical proof-composition repair to the implementation lead, preserving distinct witnesses, semantic outcomes and caller boundaries. That repair and its rerun are pending; no successful new bound is claimed.

5. **Next evidence and scope.** Re-run the pinned ambient success/failure generators after the composition repair alongside the finite nested and shared-negative controls, then complete the other I4 cycle/pending/retirement/shared-context and production growth obligations. Keep further native objects and probe binaries separately frozen. Historical replay remains parallel work with its fixed population; concepts remain after review and outside I4. X-5, Gate 0, full slice 3 and Gate A remain open. Active effort remains unmeasured; no new numeric budget, acceptance change, commit or push is recorded.

## Checkpoint G6AU-D28-I4-C1 — nested-support integration accepted and bounded historical replay, 1 November 2026

**Status: root GO for bounded I4 recursive positive scalar supports. Full slice 3 and formal Gate A remain open.** The source reviewer cleared the bounded implementation, and the root reviewer independently completed the frozen-object checks below. The authoritative review is `target/rust-takeover-01a19126/g6au-nested-root-review/review.json`, SHA-256 `7fa2757c65b18deb46d25ac44e2519b70c447b52438ff48f29c935f4ea2f699a`; all **202 evidence pins** were verified when finalizing this record. I4-D1/D2 remain the historical discovery and intermediate-failure records; the accepted evidence below supersedes their then-pending repair results.

1. **Accepted frozen object and scope.** The final independent-review object is `/var/folders/02/bn9c9g2x5qj8bb42zb857p7c0000gn/T/g6au-i4-final-lhdjgmrh`, with **152 build inputs** and manifest SHA-256 `e7390b038c3038818f3f269a372d3ed648b54abf0cc85b65d7f0260786a5e5d6`. Relative to the previously reviewed `cb515fcbe412ae8858caba6e772e0171c4b5d1abc465a7ab5a37ac2dacff3d8b` object, exactly three test files changed: `g6au_nested_supports.rs`, `g6au_retained_requirements.rs` and `g6au_retained_supports_growth.rs`. Production and observer code are identical. All 152 accepted input hashes matched the G6AU worktree at final verification. The production lead's separate 19-file manifest is `/tmp/garns-g6au-i4-production-manifest.json`, SHA-256 `b161ca2d8b92d4104214dfafb506267f8792e2bd8d594df750e63fc92756d1ab`; it is supporting implementation evidence, not the complete build identity.

   The migrated source form recursively repeats a whole positive `supports(bareLexicalModule[atomic scalar arguments])` **candidate guard**. Primary requirements remain evaluated-only; the existing atomic formation, scalar value-default and builtin constraint restrictions remain. Registration must be complete before retained execution. A family with **no registered candidates and neither an entry nor a fallback requirement is still ineligible**, even if otherwise atomic. Compound/negative supports, member/qualified support operands, candidate-local child declarations, concepts, packs, structural/family admission, type defaults and other general source forms retain their existing routes. Eligibility of an inner application does not imply that its legacy outer consumer has migrated.

2. **Mechanism and reviewed repairs.** Iterative eligibility preflight certifies the full reachable source closure before starting producers and propagates an unsupported outgoing edge through a cycle. Migrated operations do not restart legacy selection after partial execution. Nested admitted applications use the shared runtime with canonical outcomes and proof composition; they do not create recursively nested drivers. Canonical combined failure proofs repair repeated negative-wide projection. Shared set composition preserves distinct ambient witnesses without flattening every inherited proof at each level, repairing the ambient success/failure growth discovered in I4-D2. Fixed hashers and dense active dependency edges remain the deterministic runtime policy.

   Source controls exercise completed semantic pending separately from scheduler waiting, dependent rejection versus closed hard failure, mandatory independent checks, same-instance contextual cycles, distinct-instance depth limits, and failure retirement. Guard execution is demanded only after earlier matching/admission/replay has not definitely rejected the candidate or produced a hard result. Child requests consult completed reusable results and existing same-run jobs before applying the depth limit to a newly created child. An existing job keeps its original context/depth and can share an already-failed contextual producer with another demand in that run; this is not minimum-depth scheduling. Contextual expansion-limit failures propagate as hard, closed-evidence, non-reusable records, and an independent root can replace the affected records and retry while unrelated completed results remain reusable. This policy is not asserted for every resource diagnostic.

   Cycle handling terminates support-guard tasks in cyclic components so ordinary continuations resume and retain authored error ordering. Publication drops futures outside the state borrow, retires waits/joins, and checks the completed runtime lifecycle. The observer preserves known failure when execution aborts and leaves incomplete details explicitly unavailable rather than inventing unreached checks. These claims were checked against eligibility, support-task, completion, execution and projection code; the growth and cycle fixtures below delimit the measured coverage.

3. **Focused tests and growth evidence.** The final focused test manifest is `/tmp/garns-g6au-i4-tests-evidence-final.json`, SHA-256 `74b92d8778b3899e43c926a321d3df14720d6ec02311537fd02459e049ee39dd`. Its seven source-file and six log pins were checked. It records **19 new passing tests, zero new failures or holds**, comprising six semantic, eight resource and five growth cases, plus **23 passing prior focused tests**. The new four-way default-permission control uses the accepted I3 source distinction: captured `K` and local `Z=0` reject softly; written zero and an omitted child default fail hard, in both caller orders and on warm reuse. Original four semantic holds and the existing timing hold remain unchanged.

   Four old test files update measured instrumentation for the migrated paths. The old I3 exclusion controls now measure migrated nested/cycle execution, and four obsolete instrumentation assertions measure exact shared-set/rebase work instead of removed flattening. Their semantic outcomes, warm-work requirements and 4.5x threshold are retained. The old support-growth suite now observes 50 counters, and the new growth suite observes **61 counters at N=256/1,024**, all within 4.5x. An initial erroneous N-slot expectation in an old positive-growth test is preserved in its diagnostic log; the corrected source-grounded six-facet expectation passes in the later log. One new simultaneous cold-waiter test demonstrates a shared runtime, two records and one stalled cycle component. It is not coverage of arbitrarily many successive stalled-graph waves.

   On the accepted 152-input object, the root reviewer's full native debug run reports **313 passed, 0 failed, 5 existing holds across 36 targets**; its targeted resolver release run reports **169 passed, 0 failed, 4 existing holds across 17 targets**. The review records the exact commands and logs. The root's byte-identical nested-source control now passes at depths 8/32/128, including negative and warm outcomes, whereas the I3 baseline stopped at depth eight with E_CONSTANT_UNSUPPORTED. Sixteen four-way permission observations preserve the accepted I3 outcomes, origins and caller orders; authored E_NAME/E_ALIAS_CYCLE ordering and the structured legacy exclusion control are also preserved. Rust 2024 syntax checks parsed 33 files, including disabled branches, without writes or failures; no new conditional attributes were added and no broader conditional-compilation migration is claimed. The CRLF-aware whitespace check passed, and the original workspace remained clean.

   Independent corrected propagation probes are frozen under `/var/folders/02/bn9c9g2x5qj8bb42zb857p7c0000gn/T/g6au-i4-complexity-v2-w16mbssb/validated-i4/`, manifest SHA-256 `9971a9b20b9f6ec4c11834148de66e893c9c4ab534a75f72298b8eed65b6f9a2`. All 30 pins were checked. Twelve cases pass mandatory outcomes and warm-outcome comparisons: negative-wide at 32/128/256/1,024 and ambient success/failure at 4/16/32/128. At the largest fourfold pair, all 61 counters remain within 4.5x; the maxima are 4x for negative-wide, 4.2x for ambient success and about 4.097x for ambient failure. The prior 16x and 15–16x failures are therefore repaired on these exact generators.

   A separate independent **actual legacy qualified-support consumer** probe is frozen at `/var/folders/02/bn9c9g2x5qj8bb42zb857p7c0000gn/T/g6au-i4-consumer-v2-eqa9ik41/`, manifest SHA-256 `3e735d60df0f71e839327de0fe3620a3c92964d2478ebba4f0681ecff1d06b76`. All 46 pins were checked. Twenty cases cover successful/failing chains with captured/literal consumers and require exact expected semantic equality or E_NO_SPECIALIZATION at F0, plus cold/warm outcome equality. Its **63 counters** include the 61 public store counters and causal environment/evidence work; all stay below 4.5x at N=256/1,024, with the largest ratio about 4.024x. Warm retained execution is zero, but the legacy hard caller still performs final linear projection and related evidence work. Neither retained warm reuse nor these finite generators proves that every legacy consumer is constant-cost or that the entire resolver has a global linear bound.

4. **Historical contextual replay.** Final bounded instrument evidence is `target/rust-takeover-01a19126/stage5-contextual/historical-i4/evidence.json`, SHA-256 `10bc4e07b247f36efb87355e27d94d9599c6ba6bdcc041acfc088308a1aef0f3`; all 23 artifact pins were checked. The frozen population remains **458**. Generic source-shape admission attempts 62 native create-target operations and reconstructs **three matching records: 16533, 26205 and 26227**; **455 remain unavailable**, with zero instrument errors. Actual unchanged source, independently derived target/scope and inert singleton-instance context supply these operations. This does not implement component creation, body traversal, multiple-creation ordering or speculative binding-use/token reconstruction.

   All frozen comparison fields match for those three records. Separate direct matching-cause checks pass 3/3; retained causal checks pass 2/3, while record 26205's type-default recipe remains unavailable. Do not turn that unavailable recipe into a causal match. The instrument owner reports **19 native adapter tests, 35 Python tests and 29 actual mutation rejections**, with two historical output batches byte-identical. Four original Python reruns reproduce the frozen fields except capture test/program routing. The root reviewer independently passed **104 Python tests**, reran the actual historical batch with three matches, 455 unavailable and zero instrument or causal errors, verified the repeat is byte-identical, and rejected all **29 actual mutations**. Its refreshed I3 comparison independently retains 56 Python matches plus four D-20 and four existing D-9 differences, with 64 direct causal matches and zero instrument errors. The producer-input manifest and final root build identity remain distinct artifacts. This progress does not close Stage 5 or Phase 3.

5. **Acceptance, remaining work and effort.** Root GO applies to the bounded I4 form and accepted object above. Gate A remains 242 frozen rows: 33 passed, 21 failing, 35 unimplemented, 152 unverified and one blocked. No closing-stage count, acceptance state or denominator changes. Phase 4 remains 46 frozen plus P4-047; Later phases remain 53 frozen plus L-054; the contract remains 186 frozen plus T-S21. Both added acceptance rows remain unimplemented. Full slice 3, the remaining source forms and closure cases, positioned cross-language diagnostic parity, 455 historical contexts, X-5's separate registration defect and Gate 0's separate NO-GO findings remain open. Four existing semantic holds and the debug clock hold remain holds, not accepted behavior.

   Production, tests, parity tools and documentation stayed within I4's authorized component boundary; grammar, parser and dependencies remain reference-only, and concepts were not migrated. Active effort remains unmeasured. The implementer reports separate cohesive preflight, failure aggregation, selective retirement, depth/cache/publication, fixed-depth shared-set representation, proof-composition and observer/counter edits; no individual implementation step exceeded 500 changed lines, although the complete increment does. Concepts remain later work following this review; this checkpoint dispatches no new implementation phase and records no commit or push.

## Checkpoint G6AU-D28-I5 — concept migration authorized, 1 November 2026

**Status: authorized and in progress; exact admitted source contract and implementation evidence pending.** Following bounded I4 GO, the operator authorized concept migration and further historical contextual replay in parallel, and requested autonomous continuation while away from the call. This records the new task boundary before implementation. No additional operator approval hold is introduced. I4's accepted evidence remains historical evidence for its object; it does not establish I5 behavior.

1. **Committed starting point.** The clean starting state was verified with `gwz status`: member `ef3da9dcf0bb994aa6ebdd4fe40c24aa3533e38e`, workspace `58be3427cdf45d2dddebee974811e04b5a02bee1`. This subsequent I4 commit supersedes its dated no-commit statements as the current base. It does not mean I5 is committed or authorize an I5 commit/push.

2. **Deliverable and editable components.** Migrate a precisely specified bounded form of existing concept evaluation onto the shared retained runtime. Preserve existing language semantics, ordered defaults, symbolic outcomes, contextual causes and caller boundaries, cycle diagnostics, configured resource limits and failure retirement. Provide focused semantic, depth, sharing and proof-growth controls, source/differential observations and an independently reviewed frozen result. The implementation boundary is the G6AU native resolver, its focused tests, associated parity/replay tools and documentation. Grammar, parser, dependencies and Python resolver semantics are **reference-only**. Instrumentation may observe the existing reference behavior; changing that behavior is outside this increment. X-5's broader registration/cache repair and Gate 0's separate findings retain their separate scope.

3. **Source contract and execution constraints.** The production lead will specify the first admitted concept forms, operation, dependencies and exclusions before broad implementation begins. Authorization to migrate concepts does not claim that every concept expression or surrounding reference path has migrated. Keep unsupported forms explicit and preserve the supported legacy route for applications excluded before retained execution. Do not restart legacy execution after partial migrated work. Retain authoritative results and causes from one execution, shared parent/child scheduling, LIFO/batching behavior, mandatory independent checks, and the distinction between scheduler waiting and completed semantic pending. Preserve D-20's outcome constraints where selection remains unresolved. Context-sensitive failures, reuse and caller projection must follow the existing semantics and be tested explicitly; neither I4's cache policy nor its finite growth results automatically proves an arbitrary new concept path.

4. **Required evidence.** Before claiming acceptance, exercise concrete success/rejection/hard failure, symbolic pending and later concrete rechecking, defaults and their causal permission, deep/shared concept graphs, contextual cycles, failure retirement and caller-order reuse within the admitted form. Count semantic work, proof composition/projection, environment/evidence work and scheduler maintenance, including cold/warm behavior and existing consumer boundaries. Keep the existing fourfold-size 4.5x growth threshold and expose any costs outside retained execution; do not infer a global bound from task counts alone. Independent review must check scope and semantic preservation alongside source correctness, frozen build identity and actual test evidence. These are obligations for the specified increment, not passing results or closure claims.

5. **Parallel historical replay.** Expand reconstruction against the original **458** contextual records, preserving record identities, predicates, permissions and denominator. The accepted I4 starting evidence is three matched records (16533, 26205 and 26227), 455 unavailable, matching causes 3/3, retained causes 2/3 and one unavailable type-default recipe. Keep unavailable fields explicit and require source/context provenance and mutation checks for newly admitted reconstruction. Supplementary concept fixtures do not replace the frozen historical contexts. No I5 increase in matched records is claimed at this start.

6. **Ownership, remaining gates and reporting.** `g6au_slice1` leads production implementation and supplies the exact source contract; `g6au_stage6_cases` owns focused tests; `g6au_stage5` expands replay and observations; `review_context` and the growth reviewer supply independent checks, with final frozen-object acceptance determined by the root reviewer. Implementation continues autonomously within the recorded boundary. Record discoveries outside that boundary separately rather than converting them into unapproved prerequisites. Keep active effort unavailable unless actually measured; no new numeric effort budget is imposed.

   No acceptance state or denominator changes. Gate A remains 242 frozen rows: 33 passed, 21 failing, 35 unimplemented, 152 unverified and one blocked. Phase 4 remains 46 frozen plus P4-047; Later phases remain 53 frozen plus L-054; the contract remains 186 frozen plus T-S21. Both added acceptance rows, the four existing semantic holds and the debug clock hold keep their states. Full slice 3, formal Gate A, remaining historical contexts, X-5 and Gate 0 remain open. Source/test/replay evidence and I5 acceptance are pending; no commit or push is recorded.

## Checkpoint G6AU-D28-I5-S1 — proposed concept source contract and separate boundary discrepancy, 1 November 2026

**Status: proposed implementation boundary reviewed as consistent with the operator's I5 authorization; behavior and coverage not yet proven.** This refines the I5 start brief without changing language semantics or acceptance states. The production lead supplied the form below, and the root approved it as a routine scope refinement. Feasibility checks through the existing values-crate route are underway; no dependency change is authorized or presumed necessary.

1. **Planned admitted form.** Fixed, tagged, atomic concept and module families retain I4's scalar builtin constraints, value defaults and scalar replay restrictions. Concept bodies and the migrated condition positions admit explicit `evaluate(...)` over scalar expressions that can contain bare lexical concept applications; `supports(...)` admits a bare lexical module or concept application. Boolean `and`, `or`, `not`, `implies` and grouping preserve existing short-circuit and independent-validation semantics. The planned domain includes a bare defaulted concept such as `Enabled`, recursive scalar arguments such as `Countdown[N - 1]`, and graphs alternating concept evaluation with module supports. These examples name intended coverage, not completed tests.

2. **Retained execution contract.** Selection and concept-value evaluation are separate shared producers. Successful concept formation with Boolean value false is distinct from an invalid application: `evaluate` consumes the concept's value, whereas `supports` checks validity. Pending selection prevents concept-body entry. Keep the authoritative result and decisive causes of each operation, preserving caller context and the current selected-concept-body hard boundary. Share work within the existing runtime; no nested blocking driver or partial legacy restart is introduced. Cycle, depth, failure-reuse and retirement behavior require direct evidence for this new producer relationship; I4's tests do not supply those results automatically.

3. **Explicit exclusions.** General member/qualified operands, family-formal routing, packs and structural arguments remain outside retained preflight. Concept calls during default formation are also excluded; a concept whose own scalar default is supported is a different case from evaluating a concept call inside a default expression. Unsupported source closure remains on the existing route before retained tasks start. The exact source eligibility and condition-position implementation must be checked against this intended form before coverage is claimed. Grammar, parser, dependencies and Python resolver semantics remain reference-only.

4. **Separate parity defect and recorded conflict, not an I5 repair.** Review first found conflicting named-concept expectations: P4-019 and TEMPLATES.md describe dependent index failure through a named concept as rejecting the outer candidate, while P4-037/T-C29 and current `argument_uses.rs` preserve a selected-body barrier. Subsequent scalar probes confirmed a pre-existing parity defect inside the intended atomic domain: Python `521a8b0` rejects a consumer candidate when captured `K="x"` calls `Positive[K]` and fails inside `concept Positive[value N] = evaluate(N + 1 > 0)`, whereas accepted Rust `ef3da9d` reports a hard E_CONSTANT_OPERAND_TYPE; written text remains hard in both and normal `1`/`-2` controls agree. [Finding X-6](RustResolver-Continuation-Findings.md#x-6-named-concept-boundary-expectations-1-november-2026) records exact sources, reference identity, hashes, positions and comparison limits. This is not solely an excluded indexing issue. The root directed I5 to preserve accepted Rust behavior during migration and retain the confirmed defect separately; no permanent language divergence, semantic repair or P4 closure is approved. The broader list/index and structural cases remain outside preflight and were not newly adjudicated. The defect does not block the bounded migration under that direction, and no acceptance state changes.

5. **Evidence still required.** The focused semantic/default/pending, cycle/depth/sharing/retirement and counted proof-growth obligations in the I5 start brief remain. Historical replay expansion continues against the same 458 records. No new pass count, historical match, formal closure, commit or push is claimed at this checkpoint.

## Checkpoint G6AU-D28-I5-D1 — ranking cost isolated from retained growth, 1 November 2026

**Status: confirmed pre-existing cost finding; I5 acceptance still pending.** The independent growth verifier measured a legal O(N)-sized pending-concept source on accepted I4 and a preliminary I5 object. Both incur identical cold-query pairwise ranking: `ordering_pairs` 32,640 → 523,776 and `pattern_steps` 131,072 → 2,097,152 at 256 → 1,024 `Common` candidates; registration contributes zero to either counter. I4 reports ambiguity, while the I5 probe requires semantic pending under approved D-20. Retained scheduling/proof work grows approximately fourfold, but the complete varying-width workload remains quadratic.

[Finding X-7](RustResolver-Continuation-Findings.md#x-7-pre-existing-pairwise-ranking-cost-on-pending-concept-candidates-1-november-2026) records the exact source, snapshots, manifests, phase-separated counts and fixed-width controls. With `Common` width fixed at 32 or 256 and parent fanout 256 → 1,024, all 71 measured counters remain within 4.5x; one-parent varying-width controls retain the same ranking cost. This demonstrates shared producer reuse without hiding ordering work. No ranking optimization is claimed or authorized. The finding blocks whole-workload/global linearity claims, not the bounded I5 migration by itself.

Same-driver mixed-cycle handling and diagnostic-origin fixes are still pending root review at this checkpoint. The probe object is intermediate; none of these results supplies final I5 acceptance. X-6's scalar baseline has separately been preserved and rerun in an immutable original-harness crate with byte-identical output, as recorded in that finding. Existing ledger states, historical replay denominator, holds and other gates remain unchanged; no new implementation phase, commit or push is recorded.

## Checkpoint G6AU-D28-I5-C1 — provisional concept handoff; cycle-provenance repair pending, 1 November 2026

**Status: provisional, not I5 acceptance.** The frozen 173-input candidate is `/var/folders/02/bn9c9g2x5qj8bb42zb857p7c0000gn/T/g6au-i5-final-vhes6f_r/source-manifest.json`, SHA-256 `3b3880bf6c7a887132744fa9640d34d72da18e906fb90a795385b69be15adafa`. The root reports 353 debug tests passed with five existing holds and 261 targeted release tests passed with four existing holds on this pre-fix object. The original 128 source controls now match baseline outcomes, codes and locations, but 32 additional same-source/distinct-cycle-component observations expose four wrong code/location results. The lead is repairing cycle provenance. A 31st focused regression was added after the freeze; its final result and the repaired object require the root's subsequent record.

The implemented candidate separates canonical selection from shared concept-value production; pending selection blocks body entry, and false concept values remain valid for supports. Boolean/source-ordered scalar continuations use the unchanged values evaluator through shallow operator views. Canonical six-facet causes are separate from transient caller permission; source call inventories are preflight dependencies, not eager demands. Registered atomic fixed-tagged families retain supported defaults/replay. A plain candidate-free, requirement-free module stays excluded as a root but may be a certified dependency. Condition-mode evaluate/supports/Boolean operators and value-mode lexical concepts are admitted; bare generic `supports(C)`, general member/qualified/family/pack/structural routes, candidate-local dependencies, Boolean control embedded in scalar arithmetic, and nested mode operators remain excluded. Concept calls inside retained child-call argument/default syntax are excluded; this does not prohibit legacy outer argument formation from subsequently supplying atomic terms to an eligible retained application. Missing bare scalar names remain semantic leaves, not a general missing-support-target exception.

The four-file focused freeze records **30 passed, zero failures/new holds**: eight concept, five permission, twelve resource and five growth tests. Evidence: `/tmp/g6au-i5-test-evidence-final.json`, SHA-256 `22131ccda524e9517299632a8419737a91b3f02c6bf75240c0d505ba95ba1593`; these four file hashes match the frozen candidate, not the subsequently edited resource test. It includes Countdown depth 4,096 on an 8 MiB thread (4,097 bodies, 4,096 child requests, one driver) and 17 growth pairs across 69 counters at the unchanged 4.5x threshold. These results do not cover the subsequently discovered distinct-cycle-component collision. Contextual cycles can rerun to preserve caller-specific failures; ordinary reusable outcomes retain warm reuse. E_CONCEPT_LIMIT follows the concept budget rule; no minimum-depth or universal zero-projection guarantee is claimed.

Independent probes on that frozen object pass **69 semantic/warm checks**: 43 producer/bridge, 20 supported full-Value guard consumers, and six fanout controls. Their manifests under the same temporary-directory parent are `g6au-i5-growth-final-l19drivi/manifest.json` (`7f96fa34b18507f30284cbe52790d2f7fc2b20924a24ccbb764c6def57d6bb21`, 95 pins), `g6au-i5-guard-consumer-final-gvg3jjd4/manifest.json` (`5079a29c7a129a90463c89124d0e9cdb0e30994c80f13b998b352cf4db45b66f`, 49 pins), and `g6au-i5-pending-fanout-final-1jjsuzm5/manifest.json` (`70614c90866eafe0ad7c333aa164dabcdb7b7a7c774812a7a8394dad9fd9ca5d`, 13 pins plus executable). Those pins were checked. Supported final-consumer growth passes across 71 counters, maximum about 4.0361x. **X-7's coupled pending workload still fails the growth threshold for ordering pairs, pattern steps and frames**; no whole-workload linearity is claimed. Marker counters measure explicit materializations/map-copy entries, and evidence-step counters measure traversal, not every seed or evidence-DAG allocation. [X-8](RustResolver-Continuation-Findings.md#x-8-excluded-legacy-conceptmember-argument-value-proof-1-november-2026) separately preserves the direct legacy concept/member argument proof limitation; the supported Parent-guard bridge does not cover that route.

Historical replay has a separate reviewed instrument candidate on **committed I4 plus observer overlays**, not final integrated I5: `target/rust-takeover-01a19126/stage5-contextual/historical-i5/evidence.json`, SHA-256 `116bc422e44d8a20914c0f94300ebe128d8095cf1fef84e2542d7df8afc32357`. Its 22 artifact pins matched. It observes nine original-context matches and 449 unavailable out of 458, with nine matching causes and two retained recipes matched/seven unavailable; 52 mutations reject. Final integrated reproduction remains pending. No ledger states or denominators change. Full slice 3/Gate A, existing holds, X-5/X-6/X-7/X-8 and Gate 0 remain open. Grammar/parser/dependencies/Python semantics remain reference-only; no commit, push or new implementation phase is recorded. A separate Stage 5 audit found that the primary comparator ignores a top-level `unsupported` marker on an otherwise valid pending observation and incorrectly labels it an approved difference with matched causes; the supports comparator handles that marker correctly. Stage 5 owns the exact reproduction/handoff. This targeted comparator repair remains required and was not undertaken within the current economy boundary, so I5 cannot receive final acceptance. The root will append the focused follow-up result.

## Checkpoint G6AU-D28-I5-C2 — focused repair and economical stop, 1 November 2026

The cycle-provenance repair is complete. Private per-SCC shared identity replaces source-location membership, and failure propagation preserves it. The existing regression passes all 32 observations; an independent reviewer checked the bounded delta and pinned result without another build. The root verified all nine source pins in `/tmp/garns-g6au-i5-lead-cycle-identity-final.json`, the passing log `/tmp/garns-g6au-i5-lead-cycle-identity-final.log`, and the CRLF-aware whitespace check. This is GO for the specific SCC repair, not final I5 acceptance. The earlier full suites and growth measurements remain evidence for their pre-fix object; they were not repeated after this repair.

At the operator's request to conserve exhausted quota, additional reviews, reruns and migration work stopped. The primary comparator's `unsupported`-marker false pass remains the next targeted fix. Final integrated observer refresh and aggregate source/style verification remain incomplete. Current work is uncommitted and unpushed; ledger states are unchanged. Resume with one implementer, a focused regression and review only where necessary, avoiding parallel duplicate verification. The precise handoff is `target/rust-takeover-01a19126/g6au-concepts-root-review/economy-handoff.json`, SHA-256 `8783c7e55ab91034c96170952369dc04df6bd9719690dff45f8f5117e862e396`; Stage 5's detailed tool handoff is `target/rust-takeover-01a19126/stage5-contextual/concepts-i5/HANDOFF.md`.

## Checkpoint G6AU-D28-I5-C3 — comparator false passes repaired; post-repair reruns, 1 November 2026

**Status: the I5 remaining items listed at I5-C2 are closed; bounded I5 is GO on the evidence below. No ledger state or denominator changes.** The operator asked to fix the false pass and continue with the plan. Starting object: member `47cf400a8218f6609dbd56766493322faa656cd0` (clean, pushed), which contains the SCC provenance repair.

1. **Comparator repairs.** `tools/template_primary_contexts.py` honoured only a top-level `unavailable` marker, so a valid pending row marked `unsupported` was counted as matched or approved and could report `complete`. It now mirrors the supports comparator. Exactly one marker is allowed, with a non-blank string reason. A marked row takes that marker as its root and causal status, and contradictory or blank markers are `invalid`. The reference loader also rejects `unsupported` rows. The independent read-only reviewer (Sonnet) gave GO with no P0-P2 findings. It reported that `tools/template_retained_contexts.py` might have the same defect. A stubbed regression confirmed that it does: the old code reports a marked, otherwise matching row as matched. It received the same strict handling. Regressions: `test_unsupported_marker_on_a_valid_pending_row_withholds_the_row` and `test_contradictory_or_blank_availability_markers_are_invalid` (primary), and `test_availability_markers_withhold_an_otherwise_matching_row` (retained). All three fail on the `47cf400` tools (eight failing subcases in total) and pass after the repair. `template_supports_contexts.py` and `template_concept_contexts.py` already used the strict form.

2. **Post-repair reruns on `47cf400` native sources.** These replace the pre-fix results that I5-C2 left unrepeated. Logs were not pinned; the commands are the recorded ones.

| Run | Targets | Passed | Failed | Held |
|---|---:|---:|---:|---:|
| Debug `cargo test --offline --locked -p garns_resolver -p garns_values -p garns_syntax` | 41 | 354 | 0 | 5 |
| Release `-p garns_resolver --lib` plus every `g6au_*`, `template_*`, `probe_sources` and `selection_records` target | 25 | 269 | 0 | 4 |
| Python `tools/run_tests.py unit` (CPython 3.13, `requirements-module-model.txt`, native parser built from `native/parser`) | — | 985 | 0 | 9 skipped |

The in-suite growth targets (`g6au_*_growth`) pass in both profiles at the unchanged 4.5x threshold. The external probe manifests of I5-C1 (71 counters) were not rerun. The held cases are the existing four Stage 6 holds plus the debug clock test.

3. **Contextual controls refreshed** with the observer built at `47cf400` (`template_parity`, SHA-256 `cab2c7afd77d3b25f92eb6f51ca25a03149005b4a503ba9277fda2837b0b725c`) and both repaired tools. Each population ran twice with byte-identical output. Summary `target/rust-takeover-01a19126/stage5-contextual/i5-close/integrated-controls/refresh.json`, SHA-256 `ad3ffc3be0c9deafcc9c9c3ef6db5b6bbdfc945bf570f58ac8bcc836259c95f4`; concept report `i5-close/concept-comparison.json`, SHA-256 `ad7ce077ec8ba0d7b34970362b8c2d684794f0dc0a4e7acab27cc51df64a98ea`. The frozen I5 evidence folder is unchanged.

| Population | Denominator | Root result | Causal result |
|---|---:|---|---|
| Source controls | 27 | 27 matched | — |
| Retained controls | 32 | 24 matched, 8 approved D-20 | 24 matched, 8 unsupported |
| Primary | 164 | 140 matched, 24 approved (20 D-20, 4 D-9) | 164 matched |
| Supports | 64 | 56 matched, 8 approved | 64 matched |
| Concepts (supplementary) | 84 | 64 Python matches, 20 Python differences; normative 84/84 | 84 matched |
| Historical Gate A records | 458 | 9 matched, 449 unavailable | — |

The 20 concept differences are unchanged from I5-C1 and remain without an approved-difference rule. Twelve are `authored-concept-body-error` (finding X-6), four are `ambient-pending-body` (Rust pending under D-20) and four are `truth-versus-validity-causes` (hard current-caller E_MEMBER). They need an operator decision; they are not repaired here.

4. **Scope and findings.** Edits were limited to the two Stage 5 comparators, their tests and these records. Native sources, grammar, parser, dependencies and Python resolver semantics were not changed. The aggregate style check found formatting drift and mixed line endings; it is recorded as [X-9](RustResolver-Continuation-Findings.md) and not repaired. No commit or push is part of this checkpoint.

5. **Next, per revision 2.** Stage 3 slice 3 cannot close without closure case 4 (written versus captured elements; empty, one-element and many-element packs; shared tails; nested constructor captures) and closure case 5 (non-deduced success, mismatch, pending and hard failure; deferred applications, expansions, family completion and indexing rechecked when concrete). Retained preflight still rejects pack formals, pack patterns and expansions (`retained_eligibility.rs`). The next increment, I6, therefore migrates pack captures and pack formals onto the retained path. Slice 1's review and the slice 2 keep-or-drop decision remain open alongside it.

## Checkpoint G6AU-D28-I6 — flat pack captures on the retained route, 1 November 2026

**Status: bounded I6 is GO from one independent reviewer; D-29 is open. No ledger state or denominator changes.** Authority: the operator's instruction to continue with the plan after I5. Revision 2 closure case 4 needs empty, one-element and many-element packs, shared tails and captured versus written elements on the slice 3 route, so packs are the next increment. Starting object: member `47cf400` plus the I5-C3 comparator repairs.

1. **Admitted form.** `retained_eligibility.rs` alone changed (+68/-3) and now admits three shapes:
   - Unconstrained, undefaulted pack formals on primaries and candidates.
   - Candidate patterns of fixed atomic elements with one trailing `DependentPack` of a pack formal.
   - Applications whose arguments are atomic, or one already formed pack of atomic elements.

   Retained execution code is unchanged: matching already produced pack-aware captures, and formal binding uses the shared `slot_for` and `admit_source`.

2. **Exclusions, kept on the existing route before any task starts:**
   - Nested constructor patterns (`Pair[Tuple[A...], Tuple[T, B...]]`).
   - Nested packs, and typed or defaulted packs.
   - Any guard, default or requirement over a pack. A bare pack name is a declaration error (E_PACK_UNEXPANDED), and every legal use carries `...`, which scalar certification rejects.
   - Any support, concept or scalar call whose callee has a pack formal. Retained support composition handles only `Root` paths; without this exclusion it raised E_INTERNAL "atomic support proof contains a structural input path".

3. **Behaviour change filed, not decided: [D-29](RustResolver-DecisionRequests.md).** A captured failing element in a pack child of a legacy support guard is now a soft rejection, as the scalar analogue already is. The legacy route reported hard E_NO_SPECIALIZATION. This holds at depth 1 and depth 2, and the test pins both. The Python reference cannot adjudicate, because it has no variadic packs: E_ARITY on every pack application.

4. **Evidence.** New `native/resolver/tests/g6au_retained_packs.rs`, six tests, ten source programs:
   - Outcomes match hard-coded expected aliases. Run without route checks on the pre-I6 eligibility, the same table passes, so the expected values equal the legacy route's live outcomes.
   - Routes are asserted per query.
   - Both caller orders are checked; a warm pass adds no retained runs, tasks, records or admissions.
   - One decision record per selection, with one entry per candidate.
   - Nested constructors and pack callees keep the existing route.
   - Shared-tail growth for `Count` over 256 and 1,024 elements: every one of 19 counters grows about 4x, within the 4.5x bound. The run count is one per suffix.

| Run | Targets | Passed | Failed | Held |
|---|---:|---:|---:|---:|
| Debug native suite (`garns_resolver`, `garns_values`, `garns_syntax`) | 42 | 360 | 0 | 5 |
| Release, `--lib` plus every `g6au_*`, `template_*`, `probe_sources`, `selection_records` | 26 | 275 | 0 | 4 |

   These ran before the reviewer-requested additions; the extended pack test file passes 6/6 on the final object. Contextual controls and the 458 historical records were refreshed with the I6 observer (`template_parity` SHA-256 `9bf25f9fb62887dd2ce78b53fc9dfba9a1fad8844e50c30f58659de8a3f957d6`; summary `stage5-contextual/i6/integrated-controls/refresh.json`, SHA-256 `7b58736d3be19f26962e9647976428fac4f02ef4d7ea5d5c15ef1b7a2a4b7f0b`). All six populations are byte-identical to I5-C3. None of them contains a pack program, so this shows that nothing else moved; it is not pack coverage. Historical Gate A remains 9 matched and 449 unavailable of 458.

5. **Review.** One Sonnet reviewer, read-only, ran about 25 differential programs on copies of both routes and gave GO with no P0 or P1. Its P2 (D-29 at depth 2) and its P3 coverage gaps (a scalar default beside a pack primary, an empty pack against fixed-arity candidates, an entry requirement on a pack primary) were added to the tests. The `supports(C[...])` form against a pack concept was not exercised.

6. **Next.** In order:
   - **I6b:** structural input paths (`Element`, `Slice`, `Argument`) in retained support composition. This lifts the pack-callee exclusion and admits nested constructor patterns; `guard_projection.rs` already projects those paths for candidates.
   - **I7:** closure case 5, covering expansions, indexing and pack builtins in guards, and non-deduced pack patterns rechecked when concrete.
   - Slice 1's review and the slice 2 keep-or-drop decision remain open.

   No commit or push is part of this checkpoint.

**D-29 decided, 1 November 2026.** The operator accepted option (a): the soft rejection pinned by `g6au_retained_packs.rs` at depths 1 and 2 is the approved behaviour. D-29 no longer blocks closure case 4, P3-001 or T-S21; those rows keep their existing states until their own evidence closes them.

## Checkpoint G6AU-D28-I6b-S — structural support paths and nested constructor patterns, scope, 1 November 2026

**Status: scope recorded before editing. No implementation evidence yet.** Authority: the operator's I6b instruction, which asks for one implementer and one reviewer. Starting object: workspace `349db35`, member `e5881d5`, with a clean working tree in both.

1. **Deliverables:**
   - Retained support and concept proof composition accepts child recipes whose atoms use structural input paths (`Element`, `Slice`, `Argument`, and the `Family` step that nested constructor matching records with `Argument`), rooted at a child formal. Each atom is rebased through the same `guard_projected_input` projection that candidate projection uses. The `Root`-only fast path stays for recipes that use no structural path.
   - The I6 exclusion `retained_has_pack_formal` is replaced only for the forms below.
   - Nested constructor patterns move onto the retained route.
   - Focused tests, growth measurements, records, and the D-29 amendment note.
2. **Source forms covered:**
   - **(F1)** `supports(F[...])` guards and concept checks where the callee `F` (primary or candidate) declares an unconstrained, undefaulted pack formal. Arguments are fixed atomic values, written or captured scalar formals; there is no `...` expansion.
   - **(F2)** Candidate patterns containing nested module-family constructor applications. Their arguments are admitted pattern forms: variables, atomic constants, and sequences with one trailing pack formal. Example: `Pair[Tuple[A...], Tuple[T, B...]]`.
   - **(F3)** The application arguments that F2 needs: module applications whose own arguments are admitted argument terms. This is included only if preflight can certify them without entering a body.
3. **Excluded, and kept on the existing route before any task starts:**
   - Pack expansions or pack-dependent expressions in guards, defaults and requirements. These belong to I7, closure case 5.
   - Typed, defaulted or constrained packs.
   - Nested packs.
   - Declared, surface and reference argument wrappers.
   - Any form not named above.
4. **Components that may change:** `native/resolver` (template eligibility, retained support composition and its callers), `native/resolver/tests`, observation tools if needed, and these dev-docs.
5. **Reference-only:** grammar, parser, dependencies and Python resolver semantics.
6. **Not part of this increment:** I7, condition-cache implementation (slice 2) and formatting cleanup (X-9).
7. **Review:** one Sonnet reviewer, first on the slice 1 review and the slice 2 assessment (read-only), then a final review of I6b.

## Checkpoint G6AU-D28-I6b — structural support paths and nested constructor patterns, 1 November 2026

**Status: I6b implemented and reviewed. One independent Sonnet reviewer found no P0 or P1; its P2 and P3 items are dispositioned below. No acceptance row, ledger state or denominator changes. Closure case 4 is not declared closed.** Scope as recorded at G6AU-D28-I6b-S. Starting object: member `e5881d5`. Uncommitted and unpushed.

1. **Implemented coverage:**
   - `retained_support_composition.rs`: a child recipe that is not Root-only goes to `retained_support_compose_structural`. It enumerates the child's atom set once (`GuardProofs::set_atoms`), finds each atom's root (`GuardProofs::path_root`), and rebases atoms rooted at a child formal:
     - Structural atoms (`Element`, `Slice`, `Argument`, `Family`, and the other projection steps) go through `guard_projected_input`, the projector candidate projection already uses.
     - Root atoms go through `use_binding`, as before.
     - Atoms rooted elsewhere are ambient and pass through unchanged.

     The dependence test, the ambient count and the single simultaneous rebase are as in the Root path. After the review, structural atoms also require the child formal's binding, so neither kind can fall back to a probe token. The Root-only fast path is unchanged; the old E_INTERNAL "atomic support proof contains a structural input path" is gone.
   - `retained_eligibility.rs`:
     - The I6 exclusion `retained_has_pack_formal` is removed.
     - Unconstrained, undefaulted `module` formals are admitted.
     - Candidate patterns may contain `Term::Application` of a module-family term (nested constructors).
     - Application arguments may be already formed module-family applications whose own arguments are admitted, with no pack nested inside a pack.
   - Observation only:
     - Counter `support_structural_atoms`.
     - `Session::route_selections(primary)`: uncached root selections as (retained, existing route), counted at `run_retained_job` and at the existing-route branch of `select_body_uncached`. The test route evidence is exact per family; retained runs alone also count children.
2. **Still excluded, and kept on the existing route before any task starts:**
   - Pack expansions or pack-dependent expressions in guards, defaults and requirements (I7).
   - Typed, defaulted or constrained packs.
   - Written constructor arguments inside support calls (`supports(Len[Tuple[K, 2]])`): the parent stays on the existing route, and the child may be retained as its own root.
   - Plain nominal or member module arguments, family formals, defaulted module formals, and declared or surface wrappers.
3. **Tests.** New `native/resolver/tests/retained_structural_paths.rs`, with six tests and 25 table checks; `g6au_retained_packs.rs` is updated.
   - `structural_forms_are_retained_with_the_existing_outcomes` and `caller_order_and_warm_repeats_reuse_completed_structural_work` cover:
     - Captured versus written pack elements in a support child.
     - Empty, one-element and many-element type packs.
     - A pending captured element under an owned family, with its concrete rebinding.
     - A concept body over a pack child.
     - Nested constructor captures with empty, single and many elements.
     - Written versus captured nested elements, captured admission rejection, E_SPECIALIZATION_AMBIGUOUS and E_ARGUMENT_KIND.
     - A captured module formal passed to a nested-constructor support child.
     - The excluded written-constructor support form.

     Each first cold query asserts its family's route, and whether structural composition ran. Both caller orders give the same outcomes, and a warm pass adds no runs, tasks, records, admissions or composition work.
   - **Legacy oracle.** `G6AU_LEGACY_ORACLE=1` with the `e5881d5` eligibility file runs the same table against the existing route and fails on any difference not listed in `LEGACY_DIFFERENCES`. That run passed. The three listed differences are:
     - Two D-29(a)-class soft rejections (`Bad`) where the legacy route gave hard E_NO_SPECIALIZATION.
     - One legacy E_INTERNAL that becomes pending (X-10).
   - `g6au_retained_packs.rs` renames two tests to `nested_constructor_patterns_use_the_retained_route` and `pack_callee_of_a_support_guard_is_composed_on_the_retained_route`. The D-29 depth-1 and depth-2 outcomes are unchanged, and the parent route is now asserted as retained.
4. **Growth** (release build, every Store counter, 256 versus 1,024, existing 4.5x bound):

| Generator | Result |
|---|---|
| Written pack support child, `supports(Count[K, Integer × (n−1)])` | Pass. Only `pack_elements` grows (3.98x); composition counters are constant (3 rebase slots, 2 structural atoms) |
| Captured constructor support child, `Use[Tuple[1..n]]` with `supports(Len[M])` | Pass. `terms` 3.91x, `pack_elements` 3.97x, `frames` 3.55x; composition constant (5 atoms) |
| Nested-constructor shared tail, `Len[Tuple[1..n]]` | Pass. Every growing counter is 3.95–4.00x: runs, tasks, polls, joins, records, causes, markers, recipe abstractions, frames |
| Shared-child fan-out, m = n parents of one constructor child | **Recorded exception X-12:** m(n+2) structural atoms (288 / 4,224 at 16 / 64), the same count as the existing route's projections. Pinned by `shared_constructor_child_fanout_is_a_recorded_exception`. Not a regression, and not bounded |

   I6's flat `Count` shared tail still passes. The ranking exception X-7 is unchanged. No global linearity is claimed.
5. **Regressions:**
   - Debug native suite (`garns_resolver`, `garns_values`, `garns_syntax`): **43 targets, 365 passed, 0 failed, 5 ignored** (I6: 42 targets, 360 passed). This ran before the review's binding-check change and the file rename.
   - After both: library plus every `g6au_*`, `retained_*`, `template*`, `selection_records`, `containment` and `reproductions` target, **29 targets, 292 passed, 0 failed, 4 ignored**.
   - Contextual controls and the 458 historical records were refreshed with the I6b observer (`template_parity` SHA-256 `24f4abfa9b5b335526b8164ee3b04b4100a6f2dc68d97287c48dae4bd51bb39f`; summary `stage5-contextual/i6b/integrated-controls/refresh.json`, SHA-256 `802565b7a566b003ed213ea1f981425750e09c0ffe3acd38f90330d74b60bf21`). All six populations' results and comparisons are byte-identical to I6, including concepts: primary 140 + 24, supports 56 + 8, retained 24 + 8, source 27/27, concepts 64 + 20 Python differences, historical 9 matched and 449 unavailable of 458. None contains a pack or nested-constructor program, so this shows that nothing else moved, including the module-formal admission; it is not coverage of the new forms.
   - Evidence folder: `target/rust-takeover-01a19126/stage5-contextual/i6b/`, `SHA256SUMS.txt` SHA-256 `fa6597efb593be50f0da5203731513a42b6fdbb362901f8e627cf55271c000d0`.
6. **Review**, one reviewer, read-only, in its own scratch copy:
   - **Slice 1 matching recorder** (outstanding since G6AU-S3-1): no P0 or P1. The obligations are met.
     - Causes come from the authoritative `match_at` recorder, and `capture_patterns.rs` is gone.
     - Caller projection goes through a fresh `ProjectionCaller`.
     - The D-12 restoration holds: F1, D3, P13A, P17b, R1 and program 451 run un-ignored, P17 exists, the multi-candidate containment is gone, and T-S21 is evidenced in `containment.rs`.
     - Growth is shown on the candidate-count and argument-count axes.
     - P2: a separate legacy fail-closed path remains, recorded as X-11 for I7.
     - P3: test gaps for caller-position variety, nesting depth and many callers sharing one record.
   - **Slice 2 assessment: recommend DROP.**
     - Both caches are legacy-only. Retained execution evaluates conditions uncached and touches neither.
     - `condition_proofs` stores the outcome and recipe from one evaluation, and a state mismatch fails closed.
     - Eleven guard shapes, three orders, and cold and warm runs found no disagreement.
     - A residual could at most be narrowed to measuring the legacy route's doubled evaluation. This is a recommendation for the operator, not a decision.
   - **I6b final review:** no P0 or P1.
     - (a) Rebasing is causally sound. The P3 token-fallback inconsistency is fixed as described in item 1.
     - (b) Preflight rejects unsupported forms, and 21 programs in two orders, cold and warm, gave no mid-execution E_INTERNAL.
     - (c) Beyond the three pinned differences, the reviewer found more of the same class, each order-stable:
       - Nested packs and a concept over `Tuple["x"]` reject softly instead of a hard E_NO_SPECIALIZATION.
       - An independent sibling `Box.Missing` now surfaces as E_MEMBER instead of a hard E_NO_SPECIALIZATION.
       - A two-level `supports(Use[M])` gives Integer instead of E_CONSTANT_UNSUPPORTED or a hard error.

       None is a wrong success. Plain module-formal captured failures still stay hard on the existing route, as before.
     - (d) Growth P2: X-12 above.
7. **Decision note.** The D-29 amendment in RustResolver-DecisionRequests.md records the exclusion removed for the covered forms. Applying D-29(a) to nested-constructor `Argument`/`Element` paths and to nested packs follows the same causal principle, a failure caused by a substituted argument, but D-29's text names pack children. **The operator should confirm that extension.** Until then the pinned tests show the behaviour; they do not count as acceptance.
8. **Acceptance.** No row changes. Closure case 4 now has retained-route evidence for its listed shapes, but these remain open:
   - Pack expansions in guards (I7).
   - Typed or defaulted packs.
   - Written constructor arguments in support calls.
   - X-12 fan-out.
   - The D-29 extension, pending confirmation.
   - The frozen 458 population has no pack records to compare.

   P3-001, T-S21 and the case 4 rows keep their states.
9. **Next bounded step: I7, closure case 5.** It covers:
   - Pack expansions and pack-dependent expressions in guards, defaults and requirements.
   - Indexing and pack builtins.
   - Non-deduced pack patterns rechecked when concrete.
   - The X-11 non-deduced replay fail-closed path, moved onto retained replay.

   Before it, two operator calls: confirm the D-29 extension, and keep, narrow or drop slice 2. Not started here: I7, condition caches, formatting (X-9) and X-12's representation change.

**D-29 extension confirmed, 1 November 2026.** The operator confirmed that D-29(a) covers nested-constructor and nested-pack paths ("Yes, confirm"); the details are in RustResolver-DecisionRequests.md. Item 7 of G6AU-D28-I6b is resolved. The slice 2 keep, narrow or drop call is still open. No ledger state changes.

**D-30, 1 November 2026.** The operator dropped Stage 3 slice 2 as a mandatory refactor. Outcome/cause consistency and the existing checks are preserved, and the possible duplicated legacy evaluation is recorded as X-13. Direction: proceed to I7.

## Checkpoint G6AU-D28-I7-S — closure case 5 pack forms, scope, 1 November 2026

**Status: scope recorded before editing.** Authority: "proceed to I7" (D-30 instruction). Starting object: member `e5881d5` plus the uncommitted, reviewed I6b change. I7 builds on I6b in the same working tree. One implementer and one reviewer, as before.

1. **Deliverables:**
   - Retained preflight and execution for the pack-dependent forms below.
   - Focused tests covering non-deduced success, mismatch, pending result and hard body failure, together with deferred applications, expansions, family completion and indexing rechecked when concrete.
   - A legacy-oracle comparison.
   - Growth on the D-28 generator of 256 versus 1,024 non-deduced patterns, plus pack-length generators for the new forms.
   - Records.
2. **Source forms targeted:**
   - **(G1)** Scalar guards, requirements and defaults (`evaluate(...)`) whose expressions use `pack_length[Xs...]`, `pack_element[i, Xs...]` or `Xs...[i]` over an unconstrained pack formal.
   - **(G2)** `supports(F[..., Xs..., ...])` and concept calls whose arguments expand a pack formal next to atomic arguments, composed through `Slice`/`Element` paths. Written expansions such as `supports(Count[Xs...].Result + 1)` count only where the plan already admits that shape.
   - **(G3)** Non-deduced pack-dependent pattern elements (for example a trailing `pack_length[Xs...]`), replayed by the existing retained non-deduced replay and rechecked when concrete.
   - **(G4)** X-11's legacy fail-closed replay path, only if it falls inside these forms. Its known example goes through a member access (`.Key`) on a legacy outer probe, a general member route that is a migration exclusion, so it is expected to stay recorded rather than fixed.
3. **Still excluded:**
   - Typed, defaulted or constrained packs.
   - Nested packs inside expansions.
   - Member or qualified uses (`Selected[Xs...].Key`, `Xs...[0].Key`).
   - Family-formal completion, unless a narrow case is demonstrated.
   - Any form not named above. Each stays on the existing route before any task starts.
4. **Components that may change:** `native/resolver` (eligibility, retained execution, plans and composition), its tests and observation tools, and these dev-docs.
5. **Reference-only:** grammar, parser, dependencies and Python resolver semantics.
6. **Not part of I7:** condition-cache changes (D-30 and X-13), formatting (X-9), X-12's representation change, and Phases 4–7.

## Checkpoint G6AU-D28-I7-X12 — scope amendment and bounded design, 1 November 2026

**Authority.** The operator amended I7: "Explicitly amend the task scope to include the bounded X-12 structural-proof sharing repair", using the existing scheduler, dependency graph, canonical results and proof machinery. Preflight follows the same principle. One implementer and one reviewer. Editable scope is unchanged; grammar, parser, dependencies and Python semantics stay reference-only.

**I7 so far** (uncommitted, on top of I6b):
- Pack forms G1 and G2 are implemented, with 32 table checks and four pinned legacy differences.
- The reviewer's two P2 preflight gaps are closed:
  - An unbound pack formal is admitted only when it is the certified family's own formal (`retained_preflight_family`).
  - Index expressions must read only bound or captured formals (`retained_index_known`).
- Debug suite before those fixes: 44 targets, 373 passed, 0 failed, 5 ignored.

**New evidence (confirmed defect).** `retained_preflight_nodes` and `environment_steps` are `Cell` counters, and the I6b/I7 growth lists omitted them. With element visits counted, the guarded shared-tail generator does 74,777 versus 1,085,465 preflight node visits at 256 versus 1,024 (14.5x). Each level re-certifies its pack slice element by element (`retained_argument_term`, `retained_pack_formal`). The same uncounted scan exists in I6's flat `Count` shared tail.

**Existing abstractions reused:**
- `Store` packs are shared arrays with `(array, start, end)` slices and per-array prefix sums (`pack_dependence`, `pack_replay`).
- `GuardProofs` recipes are an interned DAG (`Closed`, `Input`, `Join`, `Set`) over persistent shared `RecipeSets`, with memoized set conversion.
- The canonical path interner `InputPath`.
- The single projector `guard_projected_input`, whose projected arguments map a structural step under a projected parent path to the same step under the parent's path (`projected_argument`, `projected_structural_child`, `guard_pack_projection`).
- `abstract_guard_proof`, which maps projected evidence back to parent `Input(path, facet)` atoms.

**Design A, preflight.** Certify each pack array once:
- A session cache maps array id to a prefix count of elements that are not retained argument elements.
- A slice is certified in O(1) from two prefix entries, exactly like `pack_dependence`.
- The key is the immutable canonical array. Atomicity is context-free: a term's own shape, never an environment.
- The one-time build counts one preflight node per element.
- Nested constructor arguments recurse through the same cache, so each array is certified once.

**Design B, X-12.** Add one recipe node, `Recipe::Rebased(base set, root map)`:
- The interned root map sends each child formal root `F` to an image path `P` in the parent's path space.
- It denotes `base` with every atom rooted at `F` re-rooted at `P` (`Root(F)` becomes `P`, `Step(...Root(F))` becomes `Step(...P)`). Facets are unchanged, and atoms rooted elsewhere (ambient) are unchanged.

It is the common composition model for `Root`, `Element`, `Slice`, `Argument` and `Family`. `Root` is the empty-suffix case, so the semantic rule has one owner.

A root is *prefix-pure* in a composition when its binding's projected facets all abstract, through the existing `abstract_guard_proof`, to `Input(P, facet)` for one path `P`. That is the captured-formal case, and structural projection then follows `P` by construction. Pure roots go into the map; other roots (written or mixed formed values) keep today's eager per-atom projection, joined beside the `Rebased` node.

Composition works on the recipe DAG, memoized per call:
- A `Rebased` child composes by composing maps. The image path is re-rooted, which is O(path length), bounded by pattern nesting and not by n.
- Dependence and the ambient check use a memoized per-recipe summary of root symbols, never an atom scan.

Consumers that need concrete atoms (caller projection `instantiate_guard_proof`, observers, set conversion) materialize lazily, memoized per recipe and counted separately as consumer or output work. `join` does not convert a recipe containing `Rebased` into a set.

A test-only `verify_rebase` session flag recomputes the eager composition and checks set equality after materialization across the focused tables. That is the differential evidence that one semantics owns both paths.

**Acceptance plan:**
- Fan-out with growing child width and parent count (m = n, 256 versus 1,024 where feasible).
- Deep chains and shared tails with distinct witnesses.
- Repeated certification of one pack.
- Written versus captured inputs, independent hard errors, caller order, distinct contexts and warm reuse.
- Every Store counter, including the `Cell` counters, plus new materialization and storage counters, within 4.5x.
- X-7 ranking stays separate.

**Design B revised before implementation (same day).** Reading the projector showed that a syntactic re-rooting map is unsound:
- A child `Argument(Root X, i)` projects through a parent's projected application to `Binding(P, formal_i)`.
- An element of a projected pack *view* projects to `Element(base, start + i)`, not `Element(Slice(...), i)` (`guard_pack_projection.rs`).

Re-rooting paths would therefore produce different canonical causes from today's composition. The revised design keeps the existing eager composition as the **single owner** of the semantics and makes it *deferred and shared*:

- **`Recipe::Composed(id)`.** The id points to a session record holding the child recipe (shared, never copied) and the composition context from the prepared support: the child primary's formals, the prepared use context and environment, the parent seed, and a site.
- **Denotation.** It denotes exactly what the existing eager composition (`retained_support_compose_structural`) returns for that context.
- **Materialization.** Only consumers that need concrete atoms materialize it: caller projection, observers, and composition through an impure root. They run that same function bottom-up, memoized per node, through an explicit worklist rather than Rust recursion, and count the work separately (`composition_materializations`, `composition_materialized_atoms`).
- **Permission dependence without enumeration.** It is computed from memoized per-recipe root summaries (`roots_of`):
  - An ambient root is dependent, as before.
  - A child formal whose binding use is a decoration of a projected argument of the parent seed is dependent when present. Every projected structural sub-use joins that seed's token, so this matches the eager rule.
  - Any other (impure: written or formed) root is evaluated eagerly over the atoms of that root only (`restrict`, memoized per set and root and shared across parents).
- **Joins and chains.** `join` never converts a recipe that contains a deferred node into a set. A chain level composes its child's cause by wrapping, O(1).
- **Verification.** A test-only session flag recomputes the eager composition for every composition. It checks equal dependence and equal materialized sets across the focused tables.
- **Remaining limit, recorded in advance.** Impure roots keep per-parent work proportional to that root's child atoms. Formed constructor arguments in guards are the source. If caller projection materializes per parent in a measured generator, it will be reported rather than hidden.

## Checkpoint G6AU-D28-I7-C — pack expressions, preflight certification and X-12 sharing, 1 November 2026

**Status: implemented and reviewed. One reviewer found no P0 or P1 in I7 or X-12; its P2/P3 findings are fixed or recorded (X-14 to X-17). Uncommitted and unpushed on top of `e5881d5`; the lane diff is 20 files, +1,191/−92. No acceptance row, ledger state or denominator changes, and closure cases 4 and 5 are not declared closed. D-31 (one production resolver) was recorded during this increment; this checkpoint is a step toward it, not its completion.**

1. **Pack expressions (I7 G1/G2).** These now run on the retained route:
   - `pack_length[...]`, `pack_element[i, ...]` and `Xs...[i]` over admitted pack formals in guards and entry requirements.
   - `Xs...` expansions in support and concept call arguments, composed through the I6b structural path.

   Preflight admits an unbound pack only as the certified family's own formal, and indices must read only bound or captured formals (both from the I7 review). Pack patterns such as `Sized[Tuple[Xs...], pack_length[Xs...]]` fail registration with E_SPECIALIZATION_PATTERN, so G3 stays with P3-086/P3-088. G4 (X-11) goes through a member route and stays recorded.

   `tests/retained_pack_expressions.rs` holds 36 table checks covering:
   - success, rejection, captured admission and kind failure, a hard written error and a hard closed index;
   - pending against an outer value;
   - an entry requirement;
   - support expansions, both empty and mixed;
   - a non-deduced scalar beside a pack, with mismatch, pending and bound cases;
   - existing-route controls for unbound outer packs and pending indices.

   Every table query asserts its route, and both caller orders and warm reuse are checked. The legacy oracle (`G6AU_LEGACY_ORACLE=1`, or `=list` to report every difference) passes with four pinned differences:
   - Two dependent out-of-range indices soften from hard E_PACK_INDEX, per P3-083.
   - One captured operand-type failure softens, as its retained scalar analogue does.
   - One legacy concrete winner under an unresolved guard becomes pending, per D-20.
2. **Preflight certification (design A).**
   - The `Cell` counters `retained_preflight_nodes` and `environment_steps` were missing from the growth lists. With them counted, re-certifying pack slices element by element was quadratic: the guarded tail did 14.5x the work for 4x input.
   - Each canonical pack array is now certified once, as prefix counts (`retained_pack_certificate`), and any slice reads two entries. The cache is keyed by the immutable array, which is sound because element shapes are context-free.
   - The guarded tail is now 3.99x. The repeated-certification control is 3.93x, and 14.7x without the cache.
3. **X-12 structural-proof sharing (design B, revised).** A syntactic re-rooting design was found unsound before coding (`Argument` steps project to `Binding`, and pack views add an offset). The implemented design keeps eager composition as the single owner of the semantics:
   - **`Recipe::Composed`** is a deferred, interned composition (shared child recipe plus prepared-support context ids). It denotes exactly the eager result.
   - **Summaries.** Per set node and recipe, the composition summary holds the root atoms plus one representative per structural root.
   - **When composition defers.** It defers when every structural child-formal root is *projected*: the binding, seen through decorations and two recorded copy kinds, is a projected argument of the parent seed, or its pack is a projection view from that seed. Root atoms are composed exactly. One representative per root is projected through `guard_projected_input` and supplies permission and image summary.
   - **Otherwise** composition is eager, and the eager path is also how consumers materialize, counted in `composition_materializations` and `composition_materialized_atoms`.
   - **Joins** never convert a deferred recipe to a set.
   - **Verification.** `verify_deferred_composition`, enabled in tests by `G6AU_VERIFY_COMPOSITION=1`, recomputes eagerly. It requires an equal materialized set, an equal permission, equal root atoms and structural symbols, and representatives that are members. The whole resolver suite passes under it (38 targets, 318 passed, 0 failed, 4 ignored; growth tests skipped because the recheck is itself eager), and so does `deferred_compositions_equal_eager_on_the_generators`. The reviewer ran 19 further programs, 12 of them deferred, with no counterexample.
4. **Growth** (release build, 64 versus 256 or 256 versus 1,024, every Store counter including the `Cell` counters, 4.5x bound). Every generator passes:

| Generator | Largest ratio |
|---|---|
| X-12 fan-out, m = n parents of one n-element constructor child | 4.00 (`retained_runs`); `composition_deferred` 64/256, no materialization |
| Rejecting fan-out (every parent's guard fails) | 4.00; zero materializations, instantiations and projections |
| Depth-n support chain over one captured constructor | 4.00 |
| Support recursion over expansions, with a distinct head witness per level (`Walk`) | 4.05 (`support_structural_atoms` 63/255) |
| Guarded shared tail; last-element guard; expansion support; non-deduced beside a pack; repeated certification | 4.01 or less |
| I6b written, captured and nested-tail generators | 4.00 or less |

   **Remaining quadratic generators, found by the reviewer and recorded rather than claimed fixed:**
   - X-14: projection of each parent by a legacy outer consumer, about 15x.
   - X-15: impure recursion with a written prefix in an expansion, about 15x.

   X-7 ranking stays separate. No global linearity is claimed.
5. **Regression fixed: X-16.** A guard admitted by preflight could fail after the run began, because execution re-planned with a captured constructor binding. Fixed by one bound-term predicate (`retained_argument_term`) in both planners. The regression test pins one D-29(a) constructor-path difference.
6. **Regressions:**
   - Debug native suite: **44 targets, 378 passed, 0 failed, 5 ignored.**
   - Contextual populations, refreshed with observer `template_parity` SHA-256 `941ddd23d4b66325b32cb632eb91787833884c300a37620c31b9a06fd267f7e7` (summary `stage5-contextual/i7-final/integrated-controls/refresh.json`, SHA-256 `1bff8e71481c79027979c72454a2d6c5a673c08b296e95613d0489a430bf26ab`). The six comparison summaries are identical to I6b, and semantic fields are equal row by row. Only work counters (`retained_preflight_nodes`) and build provenance differ.
   - Historical Gate A remains 9 matched and 449 unavailable of 458.
   - Evidence folder `stage5-contextual/i7-final/`, `SHA256SUMS.txt` SHA-256 `06891f69c6bf608b53ab58b6f8cc48d34599c4026ec5a92ca9bd3a416e09f208`, holding the growth log, both reviews, both suite logs and the lane diff.
7. **D-31 work in this increment:**
   - The requirement is recorded in the work order with rows ARCH-1 to ARCH-6.
   - D-31 reconciles the earlier decisions and exclusions as migration debt.
   - The legacy inventory and ordered backlog are in [RustResolver-MigrationBacklog.md](RustResolver-MigrationBacklog.md), steps M0–M10, G1–G5, P1–P3 and A1–A3.
   - D-32 (the ARCH-6 output contract) and D-33 (port scope and order) are filed.
   - Key fact: the retained scheduler is currently a leaf of the legacy recursive resolver, and the production CLI runs the Python frontend, so ARCH-1 to ARCH-6 are all open.
8. **Remaining in this area:**
   - X-14 and X-15 (ARCH-5).
   - X-17: the production-time uniformity premise, and observer determinism for deferred nodes.
   - X-11 non-deduced replay through member routes.
   - P3-086/088 pattern-position indexing.
   - Typed, defaulted or nested packs.
   - Written constructor arguments in guards (backlog M4).
9. **Next bounded step.** Backlog **M0, the route audit**: per-entry route counters and a strict test mode that counts every legacy branch. This is the foundation for ARCH-1/ARCH-3 measurement and is independent of D-32/D-33. Alternatively, X-14 (deferred projection for legacy consumers) if ARCH-5 comes first. D-32 and D-33 need operator answers before the G-series starts.

## Checkpoint G6AU-D31-M01-S — route audit and first shared-driver increment, scope, 1 November 2026

**Status: scope recorded before editing.** Authority: the operator's decisions D-32 (a) and D-33 (a), and the instruction to implement M0, then a bounded first M1 increment. Starting object: member `e5881d5` plus the uncommitted, reviewed I6b, I7 and X-12 work. The lane also has an operator-side edit to `TEMPLATES.md` and the new `dev-docs/examples/target-metadata/`; this increment does not touch either.

1. **M0, route audit.** This is the smallest extension of the existing `route_selections` instrumentation:
   - Each legacy entry point (legacy selection, legacy concept evaluation, value-mode conditions, legacy alias, member, bracket and reference resolution, and use-evaluator twins) counts its uncached transitions by name.
   - A strict test mode records every legacy transition that occurs while a retained job is running, plus root transitions, so tests can assert the exact remaining set.
2. **M1, first bounded increment.** The scheduler becomes the shared driver for one resolution operation above selection, with genuine dependency requests and resumption:
   - Root and nested requests of that operation join one graph (one `Runtime`), instead of each nested selection building its own runtime.
   - Canonical context identity, and outcomes with their causes, are preserved.
   - The operation is fixed by the design recorded before its edits; the design states the covered forms and every remaining legacy transition.
3. **Kept open as explicit follow-ups:** X-14, X-15 and X-17, each with its direction under D-32/D-33.
4. **Components that may change:** native resolver, focused tests and route observations, and dev-docs.
5. **Reference-only:** grammar, parser, dependencies and Python frontend semantics.
6. **Process:** one implementer and one reviewer, with no new inventory. The backlog is refined only where implementation establishes a correction.

**Design recorded before the M0 and M1 edits (same day).**

*M0, route audit.* A `RouteAudit` on `Session` holds per-entry counts of uncached legacy transitions, split into *root* transitions and transitions *inside a running retained job* (`retained_active > 0`). The entry points are:
- legacy selection (`select_body_uncached` past the eligibility test);
- legacy concept evaluation;
- value-mode conditions;
- reference, alias, member and application resolution;
- signatures;
- the use-evaluator twins (`reference_use`, `alias_use`, `evaluated_condition_use`, `form_actual_use`).

Strict tests read the audit and assert the exact set of remaining legacy transitions, so every transition stays visible. This extends the existing `route_selections` observation and adds no new mechanism.

*M1, first bounded increment: module member values as graph nodes.* Today `X[args].Name` selects `X[args]` (a retained run when eligible), then resolves the selected body's `Name` alias through legacy recursion. Every nested `Y[...].Name` in that alias starts another retained run, so `Count[1..n].Result` takes n + 1 runs. The increment changes this:
- **Graph node.** A new scheduler operation `Member(name)` on the existing `Key { application, environment, operation }`. It *requests* the application's `Selection` node, publishes the choice (`publish_retained_child`), finds the selected body's `Name` alias, and evaluates its right-hand side as a retained expression (`EvaluationOwner::Member`) in a frame built by `retained_concept_frame`.
- **Member calls.** Expression plans gain member calls `F[args].Name`: a `CallSpec` with a member name, admitted only in member-alias bodies. `call_task` prepares the child application with the existing preparation, creates or joins its job in the *same* runtime, and requests the child's `Member` node. The child's value facets compose through the existing `retained_support_compose_token`, as concept values do. Nested requests therefore join one graph: one run per root query, with dependency requests and resumption through the scheduler.
- **Root entry.** In legacy `member`, a non-dependent module application whose `(family, environment, name)` passes member preflight runs one retained job rooted at `Member(name)`. A constant becomes a term through `intern_constant`, and a pending value through `defer_constant`.
- **Preflight.** It certifies, before any task starts, that the family is retained-eligible and that every implementing body (each candidate, plus the primary unless declaration-only) declares `Name` as an alias with a scalar plan. Nested member calls are certified recursively over `(family, environment, name)`, using the same worklist and propagation shape as family eligibility.
- **Semantics.** A failure in a selected body stays hard (the body barrier). The value's dependence joins the selection choice recipe, as concept values do.
- **Scope.** Constant-valued member aliases only. Type-valued members, member access on non-application receivers, and member calls in guards stay on the legacy route, as visible audit transitions.

## Checkpoint G6AU-D31-M01-C — route audit and first shared-driver increment, 1 November 2026

**Status: implemented and reviewed. One reviewer, 35 differential programs plus guarded variants, found no P0 or P1. Its P2 is fixed; its P3 items are recorded as X-18. Uncommitted and unpushed on top of `e5881d5`; native changes since `e5881d5` total 30 files, about +3,040/−98, including the earlier I6b/I7/X-12 work. The one-resolver requirement (D-31) is not complete: this increment migrates one operation and makes every remaining legacy transition visible.**

1. **M0, route audit.** `Session::route_audit` (`RouteAudit { root, in_task }`) counts uncached legacy transitions by entry point. The counted entries are:
   - `selection`, `concept`, `condition`, `reference`, `alias`, `member` and `signature`;
   - the use-evaluator entries `use-reference`, `use-alias`, `use-condition` and `use-argument`.

   `in_task` counts escapes made while a retained job runs (`retained_active`). `tests/route_audit.rs` pins the exact maps for both documented examples, which resolve to their documented results: `TargetOptions` gives the expected `TargetData[...]`, and `TargetMembers` gives `Schema`, `IsMigration` and the grouped bundle. Their remaining legacy work is visible there. For example, `TargetOptions` still makes 52 legacy selections and 484 legacy references at root, and 12 in-graph `use-reference` escapes. `ReadOption` stays legacy because its guards read members of module formals (`Head.Key`).
2. **M1, first increment: module member values as graph nodes.**
   - **Graph node.** `X[args].Name` for a certified, constant-valued member now runs as one retained job. The new `Member(name)` operation *requests* the application's `Selection` node, publishes it, and evaluates the selected body's public alias as a retained expression (`EvaluationOwner::Member`).
   - **Nested calls.** Member calls `F[args].Name` inside it (`CallSpec.member`) create or join the child job in the same runtime, request its `Member` node, suspend and resume through the scheduler, and compose the child's facets with the existing support composition.
   - **Preflight.** Before any task: the family is eligible, and every implementing body declares a public, unparameterized, constant-valued alias. Recursive over nested member calls, optimistic over cycles, and type-valued bodies are rejected.
   - **Root entry.** At the top of `Session::member`.
   - **Warm values.** Reusable complete values are cached per (application, name).
   - **Errors.** Failures inside a selected body stay hard. Cycles report E_ALIAS_CYCLE through the existing cycle retirement. Shared child failures are reported at each caller's own bracket site, which is the reviewer's P2, fixed.
3. **Evidence:**
   - **`tests/retained_member_values.rs`.** 17 table queries across shared-tail recursion, value chains, several families, guard-selected bodies, a nested hard failure, a shared failing child, cycles, and existing-route controls. Each cold M1 query asserts one member root, at most two retained runs, and its **exact in-graph legacy escapes**: `reference` is a value formal's constraint resolved by legacy `slot_for` (E1, M3), `use-reference` is a scalar leaf through the use evaluator (E4, M5), and `use-argument` is failure projection. Type-only chains have none.
   - **Oracle.** `G6AU_LEGACY_ORACLE=1` (`retained_member_route = false`) passes, and diagnostic code, position and message are identical in both query orders.
   - **Growth.** `Count` and `Sum` member chains at depth 256 versus 1,024: one member root and 256 versus 1,024 member calls, with **2 retained runs at both depths** (before: n + 1). Every counter is within 4.5x.
   - **Updated I6 test.** `shared_tail_recursion_grows_linearly` in `g6au_retained_packs.rs` now asserts this stronger claim (2 runs, one member call per suffix) instead of one run per suffix.
4. **Regressions:**
   - Debug native suite before the P2 fix: 46 targets, 384 passed, 0 failed, 5 ignored. After the fix, 21 affected targets pass, and a final full run is recorded below.
   - Verified suite (`G6AU_VERIFY_COMPOSITION=1`): 40 targets, 322 passed, 0 failed, 4 ignored.
   - Contextual populations, observer `template_parity` SHA-256 `4727293988657cfb801c664b0574bb1a64a35cb84ef9da988ef9ae9207a076fd` (summary `stage5-contextual/m01/integrated-controls/refresh.json`, SHA-256 `b690a71fab35cf3b878541a8101befcc2cf55c0d68193389062d698f22ed56d1`). The six comparison summaries are identical to I7, and every differing field is under `/observation/work` (counters only). Historical 9 matched and 449 unavailable of 458.
5. **Backlog corrections established by implementation** (applied in RustResolver-MigrationBacklog.md):
   - M0 is done for the listed entries; the remaining entries are X-18.
   - M1 is started, not done: member values join one graph. Still separate:
     - the legacy bracket's own root selection, the second run;
     - type-valued members;
     - members of non-application receivers;
     - member calls in guards;
     - families whose guards read members of formals (the `ReadOption` case).
   - E1 (`slot_for` constraint resolution) is confirmed as a per-level in-graph escape for value formals.
6. **What migrated:** constant-valued module member reads and their nested member calls. **What stays legacy and is visible in the audit:**
   - the bracket's root selection;
   - alias, member and reference resolution outside certified member bodies;
   - signatures and constraints (E1);
   - scalar leaves through the use evaluator (E4);
   - conditions and concepts outside retained families;
   - every non-template declaration kind.

   X-14, X-15 and X-17 remain open, as directed.
7. **Next bounded step: M1b.** Make the root bracket's selection and member reads of formal-bound module applications (`Head.Key`) graph requests. That moves `ReadOption` and the `TargetOptions` example onto one graph, and the route audit measures the change. Then M3 (signatures, slots and admission as nodes) removes the E1 escapes.

Final full debug native suite after the P2 fix: **46 targets, 384 passed, 0 failed, 5 ignored.**

## Checkpoint G6AU-D31-M1B-S — root selection and formal-bound member reads, scope, 1 November 2026

**Status: scope recorded before editing.** Authority: the operator's M1b instruction. Starting object: member `cc829e0`, workspace `e67a655`, with clean trees. The operator committed the reviewed M0/M1 checkpoint, the metadata examples and the assertion draft. The draft is future work, not implementation authority.

1. **Deliverables:**
   - **(a)** The root application's selection joins the member graph, so a root `X[args].Name` and its nested member chain form one graph rather than separate selection and member runs.
   - **(b)** Member reads on formal-bound module applications (`Head.Key`) are graph requests, in guards and member bodies.

   Both reuse the member node, the selection node and the outcome/cause composition. `TargetOptions` / `ReadOption` are the integration cases. The parts of `TargetMembers` that still need later work are recorded rather than broadened into.
2. **Acceptance:**
   - Preserved results, failure boundaries, pending behavior and caller-specific origins.
   - Shared successful and failing children, distinct binding contexts, both orders, and warm reuse.
   - Legacy-oracle comparison including positions and messages.
   - X-18 audit coverage extended where relevant, with instrumentation corrections kept distinct from migration reductions.
   - Remaining transitions pinned and explained.
   - Growth work counted, including preflight, graph, proof and projection.
3. **Editable:** native resolver, focused tests and route observations, and dev-docs.
4. **Reference-only:** grammar, parser, dependencies and Python frontend semantics.
5. **Not in M1b:** assertions, general inheritance, and type-valued member migration. X-14, X-15 and X-17 stay open unless closed with evidence. M3 (signatures, slots and admission) is the expected follow-up.

**Design recorded before the M1b edits (same day).**

*Root selection in the member graph.* `Session::steps` walks a reference's suffixes. When a bracket step is immediately followed by `.Name`, the bracket is marked by its own syntax node. `instantiate_application` for that node then forms the application term and its input environment and skips `select_body`, but only when the application is member-eligible for `Name`. The member root's graph then requests the application's `Selection` node, so the root selection, the member body and every nested member call run in one runtime (one retained run per root query). Keying the mark to the bracket node means no other nested resolution can consume it.

*Member reads on formal-bound applications (`Head.Name`).* Expression plans admit `Formal.Name` on a module formal as a member call (`CallSpec { formal: true }`), in guards and member bodies alike. At execution:
- The caller reads the formal's bound application term `t` and its use `u`.
- It creates or joins `t`'s job in the same runtime and requests `t`'s `Member(Name)` node.
- It composes the member value's facets through the existing composition. The composition environment binds `t`'s primary formals to the sub-uses that the projector's `Argument` step yields from `u`. This is the legacy use evaluator's rule (the alias is evaluated in the receiver's environment), expressed through the same owner.

A selected body without the member gives E_MEMBER at the caller's member step, with `u`'s member evidence, as on the legacy route.

*Certification before any task.* A bound module comes only from the root application's arguments, because plans admit no written module terms in call arguments, and module formals have no defaults. Each certified family and member node therefore records its own formal-member names and its graph edges. At a root, every module application reachable from the root's arguments (`U`), and every name read on formals in the root's graph (`N`), must satisfy one of:
- the name is declared nowhere in that application's family, which gives the dynamic E_MEMBER; or
- the application is member-eligible for that name.

Otherwise the root keeps the legacy route.

**M1b review response (same day).** One reviewer, about 20 programs against the legacy route, found no P0 or P1. Its three P2s are fixed, each with a regression case in `review_cases_agree_with_the_legacy_route` (`retained_formal_members.rs`), which runs both routes in both orders:
- **P2-1, order-dependent "not admitted".** The cause was the plan cache. A root's own preflight plans its member bodies with the application's input environment, where `Head` is already bound. The bound case had been admitted only outside preflight, so a `None` plan was cached under the key that a later in-graph read of the same plain-module application then reused.
  - Fix: a formal bound to a module application is now admitted in any context.
  - Such bound reads are certified directly where the dependencies are collected (`retained_bound_reads_certified`). This also covers outer-bound module formals, with an added case where an owned family reads its owner's module parameter, including a type-valued member that stays legacy.
  - Runs also clear the planner's preflight context for their duration.
- **P2-2, hard instead of soft.** `Head.Key`'s facets now join `Head`'s member evidence into all six facets, as the legacy use evaluator does, so a legacy `supports(Sel[H].Nope)` consumer rejects softly again.
- **P2-3, failure origins.** A shared root failure is projected to each requester's own site in the member hook.

**P3, audit:** `use-condition-proof` now counts only uncached evaluations. The reviewer confirmed that `nested-run` is reliable, since there is a single `Runtime::new`.

**Population fix found by the refresh.** Pending member reads under a deferred root had returned a deferred constant. They now keep the legacy symbolic identity, a member read on a `PendingApplication`, so explicit generic dependencies (D-32) are not lost. After the fix, all six populations equal M1 in every non-work field.

## Checkpoint G6AU-D31-M1B-C — root selection and formal-bound member reads in the member graph, 1 November 2026

**Status: implemented and reviewed (one reviewer, no P0 or P1; its three P2s fixed, its P3 fixed). Uncommitted on garns `cc829e0`; the lane diff is 20 files, about +870/−130. The one-resolver requirement (D-31) is not complete. X-14, X-15 and X-17 stay open: this change does not close any of them.**

1. **What migrated:**
   - **Root selection in the member graph.** For `X[args].Name`, the root application's selection runs inside the member graph: the bracket defers selection to the following member read, and the bracket remains the selection's demand site. A root query plus its nested member chain is now **one retained run**. Before M1b it was 2 runs, and before M1, n + 1.
   - **Member reads on captured module formals (`Head.Key`).** These are graph requests in guards and member bodies. The bound application joins the same runtime; its `Member` node is requested and suspends and resumes through the scheduler. The value's causes compose through the existing owner, using the projector's `Argument` children of `Head`'s use, joined with `Head`'s member evidence as on the legacy route. An undeclared member is a hard E_MEMBER at the member step.
   - **Certification before any task.** A root certifies every module application reachable from its arguments against the member names that its graph reads on formals, using per-array certificates. Module formals bound by an outer environment are certified where the plan is made. The reviewer probed nested constructors, aliases, support and concept calls, owned families, plain, typed and pack modules, and pending arguments, and found no counterexample to "bound modules ⊆ certified set".
   - **Plain modules** without candidates are member-eligible for member reads, though not for root selection.
2. **Integration cases:**
   - **`TargetOptions`.** Every `ReadOption[...]` read is one member graph. Against the legacy route, in both orders and warm, these all agree in result, diagnostic code, position and message: the example data, reordered input, defaults, the named duplicate errors (`NoDuplicateSchema`, `NoDuplicateMigration`), an unrecognized key, a wrong payload type, and direct reads and counts.
   - **The pinned audit.** With the route disabled, after X-18's added entries, root work is: legacy selections 52, references 490, constants 217, admission 462. With the route enabled: selections 10, references 79, constants 70, admission 60, and 18 member graphs. The work that moved into graphs stays visible as in-graph escapes: admission 402 (E3), constraints `reference` 78 (E1), argument formation `use-argument` 102 (E5), and scalar leaves `use-reference` 321 (E4).
   - **What remains legacy at root for `TargetOptions`.** The `TargetOptions`/`TargetData` shell, because a module application is not a constant value; the `KnownOptions`/`UniqueOptions` concepts, because member calls in concept bodies are not admitted yet; and the `NoDuplicate*` checks.
   - **`TargetMembers`.** Little changes: selections 182 to 180, with 17 small member graphs. Its mechanism probes members through concepts and supports on module parameters and bundles. Member calls in concept and support positions and type-valued members are later work, recorded here and not broadened into M1b.
3. **Other evidence:**
   - **Exact escapes.** `retained_member_values.rs` now pins the member-root count and the exact in-graph escapes per query, using the added audit entries.
   - **Order-dependent message pinned in `retained_formal_members.rs`.** A member body `V + 1` with Text `V` reports "matching operand types required for +" through the use-mode leaf (`constant_use`), where legacy value-mode `constant` says "expected StringValue". Code and position agree. This is two legacy twins of one operation (ARCH-2, M5d), not an M1b semantic change.
   - **Growth.** A key absent from n options, at 64 versus 256, is **one run**: 1 deferred selection and 1 member root, with 192 versus 768 member calls and 128 versus 512 formal reads. Every counter is within 4.5x, including preflight (4,609 versus 17,857), recipe abstractions, composition and frames. Recipe instantiations, projections and materializations are zero. The reviewer's shared-module fan-out found no counter above 4.5x.
4. **Corrected instrumentation versus migration:**
   - **Corrections (X-18):** the audit now counts `application`, `constant`, `admission`, `use-application`, `use-condition-proof` and `registration`. The `route_audit.rs` "disabled" maps are that corrected baseline.
   - **Migration reductions:** the "enabled" maps against those, as listed in item 2.
   - **Nested drivers:** `nested-run` counts a retained run started inside another. It is zero in every M1b test.
5. **Regressions:**
   - Debug native suite: **47 targets, 388 passed, 0 failed, 5 ignored.**
   - Verified suite (`G6AU_VERIFY_COMPOSITION=1`): 41 targets, 325 passed, 0 failed, 4 ignored.
   - Member oracle: passes.
   - Populations, observer SHA-256 `40c3704ff2b5edad2510af869d5afe55b609bbb483bbfb53f10bc9dfdd86efb5` (summary `stage5-contextual/m1b/integrated-controls/refresh.json`, SHA-256 `cc9aa1e51c6a8dcd27d95435adc081b96831dfb6f9622aff5a08290f0e47579e`). Zero semantic-field differences from M1 across all six populations; only work counters differ. Historical 9 matched and 449 unavailable of 458.
6. **Exact remaining legacy transitions** (the pinned maps):
   - **At root:** the shell and concept evaluation listed in item 2; signatures 17; registration 1.
   - **Inside graphs:** E1 constraints (`slot_for` resolving value-formal constraints); E3 admission; E4 scalar leaves through the use evaluator; E5 argument formation by the legacy binder; and, in failure and cycle paths, `use-argument`.
   - **Not admitted yet:** member calls in concept, support and guard positions other than `Formal.Name`; type-valued members; member reads on non-application receivers other than captured formals; module applications as member values; inheritance.
7. **Next bounded step: M3.** Make signatures, slots and admission graph nodes, removing escapes E1 and E3 from every member graph. Then M4 makes argument formation a graph node (E5). A small M1c could admit member calls in concept bodies (`KnownOptions`/`UniqueOptions`), which would move the rest of the `TargetOptions` validation into graphs.

## Checkpoint G6AU-D31-M3-S — signature, slot and admission dependencies as graph requests, scope and design, 1 November 2026

**Status: scope and design recorded before editing.** Authority: the operator's M3 instruction, received after the M1b checkpoint was committed (garns `8071299`, workspace `be488b4`; not pushed). Editable: native resolver, focused tests and route observations, dev-docs. Reference-only: grammar, parser, dependencies, Python frontend. Not in M3: M1c, assertions, nullability, inheritance.

**What recurses today** (from reading the code):
- **E1, constraint resolution.** `slot_for` (candidate admission) and `make_signature` (callee headers) both resolve each formal's constraint with legacy `resolve_at`. They also resolve each default with `constant`/`resolve_at`.
- **Bare builtin constraints.** Retained preflight admits only bare builtin type names (`Integer`, `Text`), so for every admitted form E1 is a name lookup that goes through the recursive resolver's memo and budget machinery.
- **E3, admission.** `admit_source` is a bounded check (`Store::admit` kind and category, constant type identity), plus `compatible` for constrained non-value slots. Any recursion inside `compatible` (structural members, selection) goes through `resolve_at`, `member` or `select_body`, each counted at its own audit entry.

**Design:**
1. **Slot requests.** A new operation `Slot(formal)` on the existing key, in the candidate's environment, holds the slot computed by the shared `slot_for` algorithm (`Output::Slot`). The formal task first decides whether its leaf runs (the existing prelude), then *requests* the slot node and resumes. The leaf consumes the slot it is given and no longer calls `slot_for` itself.
2. **Signature requests.** A new operation `Signature(primary)`, in the callee's declaration environment, holds the callee's signature from the shared `make_signature` algorithm. It uses the session's `signatures` memo, so warm reuse spans runs. Concept, support and member-call preparations request it and then prepare with that signature (`retained_support_prepare_*` takes it as input). They no longer call `signature_for` synchronously.
3. **Bounded constraint helper.** Both algorithms resolve a constraint that is a bare builtin type name through one shared bounded helper (`bare_builtin_type`): the same lookup and `symbol_term` that `resolve_at` reaches, without the recursive resolver. Every other constraint and every default still uses `resolve_at`/`constant` and stays visible in the audit.
4. **Audit honesty.**
   - `RouteAudit` gains a `helpers` map for bounded synchronous checks.
   - `admission` moves from the escape maps to `helpers`. Its recursive parts remain counted at their own entries.
   - `signature` counts only signatures computed outside a graph node; graph signature nodes are counted by a store counter.
   - These reclassifications are recorded separately from migration reductions.
5. **Acceptance:**
   - Results, pending behavior, causal evidence and caller-specific diagnostics are preserved, checked against the legacy oracle (`retained_member_route = false`) on the member and formal-member tables and the TargetOptions example.
   - Pinned audits are updated, with each change attributed to migration, the bounded helper or reclassification.
   - Growth on the existing generators, counting slot and signature node work.

## Checkpoint G6AU-D31-M3-C — signature, slot and admission dependencies as graph requests, 1 November 2026

**Status: implemented and reviewed (one reviewer: no P0, P1 or P2; three P3 notes, one fixed). Uncommitted on garns `8071299` (M1b committed with workspace `be488b4`, not pushed). The lane diff is 15 files, about +300/−66. The one-resolver requirement is not complete. X-14, X-15 and X-17 stay open.**

1. **What migrated:**
   - **Slots.** A candidate formal's slot is a graph node: `Slot(formal)` in the candidate environment. The formal task first runs the existing early-exit prelude (rejected and unavailable candidates behave exactly as before), then requests the slot node and resumes the admission leaf with it. No frame or session borrow lives across the await.
   - **Signatures.** A callee's signature is a graph node: `Signature(primary)` in its declaration environment, using the shared `make_signature` algorithm and the session memo. Concept, support and member-call preparations request it and resume; they no longer call `signature_for` synchronously.
   - Both nodes run the existing binder algorithms; nothing is reimplemented.
2. **Shared helpers, not migration:**
   - **`resolve_constraint`.** A constraint that is a bare builtin type name is resolved through the same `head`/`symbol_term` that `resolve_at` reaches, so the interned term is identical. It is shared by `slot_for` and `make_signature` on both routes and counted as the helper `builtin-constraint`. Shadowing by a formal or alias named like a builtin falls through to `resolve_at`.
   - **`admission`.** Reclassified from an escape to a helper (`RouteAudit.helpers`). The reviewer traced every recursive path of `admit_source`/`compatible`/`structural` to counted entries (`resolve_at`, `member`, `application_context`, `slot_for`, `symbol_term`).
3. **Audit changes, attributed:**
   - **TargetOptions, route enabled:** in-graph `reference` goes from 78 to **0** (migration: slot and signature nodes with the bounded lookup). In-graph `admission` moves from 402 to the helpers map (reclassification). There is no in-graph `signature`. The graphs hold 300 slot nodes and 51 signature nodes. Remaining in-graph escapes: `use-argument` 102 (E5) and `use-reference` 321 (E4).
   - **TargetOptions, route disabled:** `reference` falls from 490 to 388, because the shared bounded lookup also serves the legacy route. That is a helper effect, not migration.
   - **TargetMembers:** unchanged in substance (later work: concept and support member probes).
   - **Member table (`retained_member_values.rs`):** E1 is gone from every member graph. What remains is scalar leaves, and argument formation on failure and cycle paths.
   - **New escape class, pinned:** callee defaults (`M = N + 1`) are still evaluated by the legacy constant evaluator inside the signature algorithm, which gives in-graph `constant` and `reference` (`signature_and_slot_requests_agree_with_the_legacy_route`).
4. **Semantic evidence:**
   - **Both routes.** The new signature-and-slot comparison (computing and failing defaults, a typed admission failure, distinct binding contexts), the M1b formal-member comparisons, the member table and the TargetOptions example all agree with the legacy route on results and diagnostics in both orders, warm included.
   - **Reviewer checks.** Signature errors from two parents in both orders match the baseline including line and column, across failing, wrong-type, cyclic and forward-reference defaults, arity, and a family-formal signature. A depth sweep (max depth 5 to 45, 22 E_ALIAS_LIMIT boundaries) was byte-identical to M1b.
   - **Cycles.** Slot and signature tasks make no further requests, so they cannot join a scheduler cycle.
5. **Growth:** every generator stays within 4.5x on every counter. Slot nodes grow 512→2,048 and signature nodes 256→1,024 on the 256→1,024 chains. The reviewer's 32→128-application sweep stayed within bound. Scheduler tasks, requests and polls rise about 1.3–1.5x over M1b (the price of the new nodes).
6. **Review P3 notes:**
   - **Fixed:** a signature node no longer suppresses counting of nested signatures of other families computed inside its algorithm.
   - **Recorded:**
     - `resolve_constraint` skips `resolve_at`'s budget check and memo; a depth sweep found no observable difference.
     - `signature_node` anchors at the job's demand site rather than the call's. Every signature error found is anchored at its own syntax, so this is untested for errors anchored at the demand site.
     - The depth budget restarts inside a signature node.
     - A signature node is keyed by the caller's application: one node per application, each a memo hit. This is linear, not shared.
7. **Regressions:**
   - Debug native suite: **47 targets, 389 passed, 0 failed, 5 ignored.**
   - Verified suite: 41 targets, 326 passed, 0 failed, 4 ignored.
   - Member oracle: passes.
   - After the P3 fix, the 33 affected targets pass: 315 passed, 0 failed, 4 ignored.
   - Populations (observer SHA-256 `2c0846e526202acb42d289b3c3835264697267403742ae1202be9a5ef0c3a50a`; summary `stage5-contextual/m3/integrated-controls/refresh.json`, SHA-256 `21e2e063f0048d6d24dc3c220d7e7908c63d138a2678b67141a91d25461fa1c6`): zero semantic-field differences from M1b.
8. **Exact remaining legacy transitions:**
   - **Inside graphs:** E4 scalar leaves (`use-reference`); E5 argument formation (`use-argument`); callee-default evaluation (`constant` and the `reference` it resolves).
   - **At root:** the non-member shell, concepts, root-argument signatures and resolution, registration.
   - **Bounded helpers:** admission and builtin constraints.
   - **Not admitted:** non-builtin constraints, structural or family admission, member calls in concept and support positions, type-valued members, inheritance.
9. **Next bounded step: M4.** Make argument formation (`bind_source_use_with_origins`/`form_actual_use`) a graph request, and with it callee-default evaluation, removing E5 and the default escape from member graphs. M5 (the scalar-leaf twin, E4) follows. M1c (member calls in concept bodies) remains a separate, optional step.

**M3 verification completed before commit (operator request, same day):**
- **Call sites.** A signature node now re-anchors any error it raises at its own demand site onto each requesting call (`support_task::reanchor`). Errors anchored at their own syntax are unchanged.
- **Depth.** Slot and signature nodes compute at the requesting job's depth (`plan.depth`), continuing the effective resolution-depth limit instead of restarting at 0.
- **New test: `signature_sites_and_depth_limits_agree_with_the_legacy_route`.** Two callers sharing one failing callee default (two parents, and two guards of one candidate) report exactly the legacy codes, positions and messages in both orders. A deep recursive chain that first requests a defaulted callee's signature at its bottom level, across depth limits 16 to 40, gives identical outcomes and diagnostics on both routes.
- **No regression demonstrated.** The probes showed both routes agreeing before the change as well. Global frame accounting (`enter`) and the session signature memo already kept the observable limit, so these fixes remove a latent divergence rather than a demonstrated one.
- **Regressions:** the 33 affected targets pass (298 passed, 0 failed, 4 ignored; growth tests skipped, unchanged code paths).

## Checkpoint G6AU-D31-M4-S — argument formation and callee defaults in the graph, scope and design, 1 November 2026

**Status: scope and design recorded before editing.** Authority: the operator's M4 instruction. Starting object: garns `55eb205`, workspace `a82a994`; M3 committed, not pushed. Editable: native resolver, focused tests and route observations, dev-docs. Reference-only: grammar, parser, external dependencies, Python frontend. Not in M4: inheritance, assertions, typed nulls, M1c, M5.

**What happens today (E5).** The binder schedule (`bind_concrete`) runs synchronously inside retained call preparation. Its source host forms every written argument through the legacy use evaluator (`form_actual_use`, audited as `use-argument`), and re-forms every needed callee default from syntax the same way, in the bound environment. Separately, `make_signature` evaluates callee defaults with the value-mode constant evaluator at signature time (the signature-default escape: `constant`, plus the `reference` it resolves).

**Design:**
1. **One resumable binder schedule.** `bind_concrete` is split into a step API: begin (validation and arity), next-default query, one step, finish. The synchronous binder becomes a loop over those steps, and the graph driver awaits between them, so there is one schedule and no second binder. The source host's per-binding state (input cursor, bound environment, causal uses) moves into a state value that outlives a host borrow, so the driver can suspend without replaying completed steps.
2. **Arguments as graph values.** A written argument bound to a value-domain formal is evaluated as a graph expression request (the existing scalar plan and value tasks) in the caller's frame, with the slot's expected constant type. Its retained value and causes come back from that one execution. The term is formed by the existing constant interning. Its use is assembled from the value's facet recipes projected through the caller (`instantiate_guard_proof`), counted as projection work, and handed to the binder as a pre-formed input. Type- and module-domain arguments keep `form_actual_use` and remain visible E5.
3. **Defaults as graph values, only when required.** When the schedule's next formal is missing and has a default, the driver requests that default's evaluation as a graph expression in a frame whose environment and use context are the binding so far: earlier parameters only, in schedule order. Then it resumes the step. The binder never re-forms that default.
4. **Signature-time defaults.** A value-domain default whose syntax reads earlier formals no longer needs the signature-time constant evaluation: the binder consumes only the graph-evaluated default. If removing that evaluation changes any signature result (a stored default term) checked by the oracle, the escape stays and is recorded instead.
5. **Proof.**
   - The route audit must show `use-argument` disappearing for the migrated cases (value arguments and value defaults in member, support and concept graphs), with scalar leaves (`use-reference`, E4) and root work kept visible.
   - Comparison tests against the legacy route cover dependent and failing defaults, shared requests, different contexts, both orders and warm repeats.
   - Growth includes argument and default processing and projection.

## Checkpoint G6AU-D31-M4-C — argument formation and callee defaults in the graph, reviewed handoff, 1 November 2026

**Status: implemented, reviewed (one P1 fixed, one P3 fixed), regression green. Not committed, not pushed.** Starting object: garns `55eb205`, workspace `a82a994`. Grammar, parser, external dependencies and the Python frontend were not changed. No acceptance row is closed by this increment; it supplies subcase evidence only. M5 has not been started.

**What changed:**
- **One resumable binder.** `binder.rs` splits `bind_concrete` into `bind_begin`/`bind_step`/`bind_finish` (+ `bind_next_default`). `bind_concrete` is now the loop over those steps. `source_binding.rs` carries the binder state across suspensions (`SourceBindingState`, with `preformed` written arguments and graph `defaults`). There is no replay: a completed step is never re-run.
- **Graph driver.** `retained_selection/argument_task.rs` drives the binder for retained calls (`call_task`) and support probes (`support_task`). Before each step it asks for the next written value argument or the next required value default (`source_binding_request`). It evaluates that as a graph value frame (`tasks::evaluate`, `value: true`, owner `EvaluationOwner::Argument`), then supplies the result (`retained_formed_use`: facet recipes projected through the caller; closed facets skip projection) or the failure (`source_binding_fail`).
  - A default is evaluated in the binding so far (earlier parameters only, schedule order), and only when the binder needs it.
  - In a probe, written arguments are evaluated in the probe's decorated binding context. The probe's decoration is joined exactly on the facets that read that context (`ValueUse::dependent`), for written arguments and defaults alike.
- **The old synchronous probe preparation is removed.** `retained_support_prepare`/`_context`/`_leaf` are gone; `retained_support_begin`/`_end` and `retained_support_preparation` remain. No second evaluator was added.
- **Counters and oracle switch.** New counters `retained_argument_values` and `retained_default_values`. New test control `Session::retained_argument_route` (the M4 oracle: false gives the pre-M4 binder formation).

**Exact audit changes:**
- `tests/route_audit.rs` (TargetOptions example, retained route), in-graph: `{use-argument: 102, use-reference: 321}` → `{use-reference: 321}`. Helpers: `builtin-constraint` 283 → 232. A graph value argument takes its slot from the M3 graph signature node; previously the binder re-resolved the same builtin constraint in the bound environment. `admission` stays at 462. Root map unchanged.
- `tests/retained_formal_members.rs` (signatures and slots), in-graph: `{constant: 2, reference: 2, use-argument: 16, use-reference: 52}` → `{constant: 2, reference: 2, use-reference: 52}`.
- `tests/retained_member_values.rs`: the 4 pinned rows lose `use-argument: 1`. `use-reference` is unchanged.
- **Migration, not reclassification.** In every pinned map no transition class was added and every other count is identical. `tests/retained_argument_values.rs` asserts this per class against the binder route. Warm repeats form no values again on the graph and legacy routes, so no count above is a cache artifact.
- **Still visible:** E4 scalar leaves (`use-reference`); the signature-default escape (`constant` + `reference`); binder formation (`use-argument`) for type and module arguments (`Box[Integer]` keeps exactly its binder count); and the root-shell `application` path for top-level applications.

**Test evidence:**
- New file `tests/retained_argument_values.rs` (5 tests). Every query set runs in three modes (graph M4, binder pre-M4, legacy member route), in both orders, with a warm repeat in each.
  - Cases covered: dependent and chained defaults (`M = N * 2`, `P = M + N`); supplied formals leaving a failing default unevaluated; failing defaults (`N + "x"`) at their sites; a failing written argument (`1 / 0`); shared requests (`A`/`A2`; `Pair[2]` from two callers); distinct contexts (`Holder[1]`/`Holder[2]`); a dependent written argument in a supports probe; a type argument.
  - `defaults_form_only_when_required`: inside a graph body, the number of formed defaults is exactly 2/1/0/0/1 for 0/1/2 supplied, a supplied failing default, and an omitted failing one.
  - `probe_defaults_keep_the_probe_permission` is the review P1 regression. It covers a default reading an earlier parameter, a chained default, an unconstrained default, module plus value formals, and an outer consumer. It fails on the pre-fix code (graph against binder) and passes now.
  - Graph against binder: identical results and diagnostics (code, line, column, message).
  - Graph against legacy member route: identical apart from one pinned pre-M4 message twin (M5d: value-mode against use-mode evaluator for the `N + "x"` default), confined to the `Only`/`Late` queries. Code and position are equal there.
- **Growth** (`argument_and_default_work_grows_linearly`, 64 → 256 callers, every counter including the Cell counters): the maximum ratio is 4.00. Values: `retained_argument_values` 384/1536, `retained_default_values` 256/1024, `recipe_instantiations` 768/3072, `recipe_abstractions` 6336/25344, `retained_preflight_nodes` 7588/30244, `environment_steps` 8134/32518. All growth suites: 19 passed, 0 failed.
- **Regression** (logs in the session scratchpad, `m4-*.log`):
  - Debug suite: 48 targets, 395 passed, 0 failed, 5 ignored (M3: 47 targets, 389 passed).
  - `G6AU_VERIFY_COMPOSITION=1`: 42 targets, 331 passed, 0 failed (M3: 326).
  - `G6AU_LEGACY_ORACLE=1` member values: 2 passed.
  - Release `template_parity` build: OK.
  - Population refresh (`target/rust-takeover-01a19126/stage5-contextual/m4/`): byte-identical summary to M3. 27/27 source entries; retained 24 matched + 8 approved-difference; primary 164 causes matched; supports 64; concept normative 84/84.
- Warnings are back to the baseline count.

**Review** (reviewer agent, read-only, 17 differential programs; report at scratchpad `review/m4-review.md`):
- **P1, fixed:** a default's probe permission was lost because defaults were formed with a closed decoration. A default reading an earlier parameter turned a soft supports rejection into a hard E_NO_SPECIALIZATION/E_TEMPLATE_REQUIREMENT. Fix: defaults carry the probe decoration exactly like written arguments. A regression test was added.
- **P3, fixed:** the M5d message pin was scoped to the `Only`/`Late` queries.
- **Clean:** borrow and await safety, boundary pairing, failure sites, pending terms, `retained_value_slot` dependence check, no second evaluator, and the migration argument.

**Remaining limitations:**
1. **Signature-time default evaluation is retained (design item 4 not executed).** `make_signature` still evaluates value defaults with the value-mode constant evaluator: the pinned `constant` + `reference` escape. The binder now consumes graph-evaluated defaults, so this evaluation feeds only the stored signature default. Removal was not attempted: its oracle effect on signature results is unmeasured, and an operator (`/`) the signature evaluator rejects fails even when the formal is supplied. The backlog's M3 note said this escape "moves to M4"; it remains open.
2. **Binder formation (E5) remains** for type and module arguments, value formals whose constraint depends on earlier formals (`retained_value_slot` declines), pack slots, captured or offset pack segments, and written-constructor arguments in guards (a backlog M4 item not migrated here).
3. **Top-level applications** bind in the root shell (`application` root escape); M4 covers graph bodies, member calls and support probes.
4. **No sharing across contexts.** Probe and call sites form the same argument separately (6 argument and 4 default formations per caller in the growth workload; linear).
5. The M5d message twin (`N + "x"` default) remains pinned until M5d.

**Next bounded step (proposed, not started):**
- **M4b:** remove the signature-time default evaluation behind the M4 oracle and migrate written-constructor arguments in guards. Done means the signature-default escape is gone from the pins, or is recorded with the exact oracle difference that keeps it.
- After M4b, M5a per the backlog.
- Inheritance remains at backlog section 7a (G4i-1, unscheduled).

## Operator checkpoint and receiving-agent handoff, 1 November 2026

The operator authorized committing and pushing the reviewed M4 tree, updating the
root workspace, and retiring G6AU only after preservation is verified. The
[receiving-agent handoff](RustResolver-ReceivingAgent-Handoff.md) records the
three outcome groups, larger coherent batches, early architecture checks where
warranted and one final batch review. The M4 evidence above remains the baseline;
this checkpoint adds documentation, not another implementation or acceptance
verdict. The ignored member `target/` evidence was backed up outside the workspace
at `/Volumes/projects/limbo/garns-checkpoint-evidence/G6AU-M4-20261101/ignored-member-target.tar`
(2,647 archive entries). Build products under `native/target/` are reproducible
and are not part of the portable handoff.

## Checkpoint M4B-S — arguments and defaults, first outcome-1 batch, scope, 1 November 2026

**Status: scope recorded before editing.** Authority: the operator's continuation
instruction to the receiving agent (outcome 1, starting with the remaining
argument/default work). Starting object: workspace `777ef9d`, garns `e9dbbc5`.
Editable: `native/resolver` sources and tests, dev-docs. Reference-only: grammar,
parser, `native/syntax`, `native/values`, external dependencies, the Python
frontend (used only as the reference oracle), examples. Not in this batch: M5a–d,
inheritance (G4i-1), assertions, typed nulls, G/P series.

**Observable results:**
1. **Signature defaults are not evaluated at signature time.** `make_signature`
   records a value-domain default as an unevaluated deferred value; the binder
   forms it only when the formal is omitted (graph value on the retained route,
   the binder's own formation otherwise). Signature contract kept: domain,
   constraint, family signature and default presence. Expected behaviour change,
   matching the Python reference (probed): a supplied formal whose default would
   fail no longer fails. Every other difference the M4 comparison switch exposes
   is recorded, not grandfathered.
2. **Written constructor arguments in guards.** A written module-family
   application argument of a `supports`/concept call (`supports(Len[Tuple[K, 2]])`)
   is admitted to the retained route and formed as a graph request through the
   resumable binder, reusing the existing selection and value nodes. The
   remaining binder formation (E5) for other type/module arguments stays visible.
3. **Pack-gap reconciliation.** The handoff's variadic coverage list
   (typed/constrained/defaulted packs, nested packs in expansion positions,
   pack-dependent specialization patterns, non-deduced member-route checks)
   checked against current tests, separating scheduler coverage, older-route
   behaviour and confirmed unsupported semantics. No speculative rule.

**Evidence required:** focused comparison tests against the legacy and pre-M4
routes (both orders, warm repeats); route-audit pins with each change attributed
to migration; growth at 4x input within 4.5x on every counter, including
preflight, projection and storage; the debug suite and composition
verification on the final tree; one early architecture check on item 2's first
working path (a new argument-formation mechanism) and one final batch review.
X-14, X-15 and X-17 stay open unless this batch's evidence closes them.

## Checkpoint M4B-C — arguments and defaults, reviewed handoff, 1 November 2026

**Status: implemented; early architecture check and final batch review done
(one reviewer); regression green. Not committed, not pushed.** Starting object:
workspace `777ef9d`, garns `e9dbbc5`. Grammar, parser, `native/syntax`,
`native/values`, dependencies, the Python frontend and examples were not changed.
No acceptance row is closed; this supplies subcase evidence for outcome 1.

**1. Signature-time default evaluation removed (value defaults).**
- `make_signature` records a value-role default unevaluated (`defer_constant`).
  The binder forms it only when the formal is omitted: a graph value on the
  retained route (M4), its own formation elsewhere. The stored term is used only
  for presence and identity (reviewer-traced: `binder.rs` `host.default`;
  `SourceBinding::default` re-forms from syntax; `FormedBinding` is reached only
  by `Store::bind` with pending lists; proofs read `defaulted`).
- **Behaviour change, matching the Python reference (probed):** a supplied formal
  whose default would fail is now clean on every route (`Div[3]` with `= 1 / 0`,
  `Bad[3]` with `= 1 + "x"`). Before, every Rust route failed it at signature
  time. Omitted formals keep exactly the old code, position and message.
  `tests/retained_signature_defaults.rs`, three routes, both orders, warm.
- **Pins, all attributed to migration:**
  - `route_audit.rs`: root `constant` -1 in each of the four maps (217→216,
    70→69, 237→236, 228→227); every other count identical.
  - `retained_formal_members.rs`: in-graph `{constant: 2, reference: 2,
    use-reference: 52}` → `{use-reference: 56}`. The signature-default escape is
    gone. `Bad`'s failing `N / 0` is now formed by its graph default request,
    whose `N` read is an E4 scalar leaf (+4); outcomes byte-identical to HEAD.
  - `g6au_retained_concept_resources.rs`: the pending `Leaf` child that the
    signature-time evaluation of `B = Leaf[N]` started is gone (1 → 0).
- Type, module and other non-value defaults are still resolved at signature
  time (visible; with the type/module argument work).

**2. Written constructor arguments in guards.**
- **Admission:** a written application of a plain lexical module family (formals,
  no specializations, no requirement clauses: `retained_plain_constructor`) as an
  argument of a `supports(...)` guard, where the receiving formal is an
  unconstrained, undefaulted `module` formal or the pack, and not after an
  expansion. Member-call positions stay excluded: admitting
  `Len[Tuple[T...]].Result` made `nested_constructor_shared_tail_grows_linearly`
  quadratic (`support_structural_atoms` 195,333 → 3,140,613). Concept calls stay
  excluded.
- **Formation in the graph** (`constructor_uses.rs`, `argument_task.rs`): the
  constructor's signature is a graph `Signature` node; its arguments are bound by
  the one resumable binder (`drive`, shared with M4 preparation) with graph
  values; then the existing `complete_application_use` completes it.
- **Binding prerequisites** (`source_binding.rs`): written value elements of a
  pack slot are graph values (forward-only `pack_cursor`; the first declined
  element ends graph requests so failures keep source order). A soft rejection's
  independent-argument check reuses each graph-formed input or failure instead of
  forming it again (`preformed`, `graph_failures`). This also removes M4's
  fixed-value re-formation on rejection.
- **Audit** (representative `supports(Len[Tuple[K, 2]])`, two queries):
  in-graph `use-argument` 6 → 0, `use-reference` 4 → 2. Still visible and owned
  by M5b: `application`, `selection`, `use-application` (2 each), and one
  `signature` for a value-formal constructor (`VN[value A]`, same on the binder
  route). The structural-paths program moves from the existing route to the
  retained route with the same outcomes (Good `I`, Bad `T`).
- **Oracle:** test control `Session::retained_constructor_route` (false = the
  pre-M4b preflight). `tests/retained_written_constructors.rs` compares four modes
  (graph, binder, legacy member route, pre-M4b), both orders, warm: identical
  outcomes and diagnostics, including failing elements and arguments, arity and
  signature errors, and defaults inside constructors.

**3. Variadic coverage reconciliation** (`tests/variadic_coverage_reconciliation.rs`):

| Item | Finding |
|---|---|
| Typed, constrained, defaulted pack formals | No syntax (`[public] ...Name` only; D-10). The preflight's exclusion for them is unreachable. Confirmed by design, not a gap. |
| Nested packs in expansion positions | `Any[Tuple[T...], T...]` in a guard: retained. Elementwise `Any[Box[T]...]` and `Modules[Box[T]...]`: existing route (older-route behaviour, correct outcomes). |
| Pack-dependent specialization patterns | One pack in two sequences and per-sequence packs: retained, D4 outcomes. |
| Non-deduced member-route checks | `P[V + 1, Xs...]` beside a pack capture: retained, correct hit and miss. |

**Review** (reports in the session scratchpad):
- **Early check:** P1 graph pack element failing before an earlier declined
  element; P1 constructor evaluated in a value slot; P2 three-mode tests unable
  to see pre-M4b differences; P2 rejection re-forming graph inputs; P3 missing
  budget check, token boundaries, a dead branch, an unattributed `signature=1`.
  All fixed with regression tests (`review_regressions_keep_pre_m4b_outcomes`,
  `value_formal_constructor_completion_is_the_only_signature_escape`).
- **Final batch review:** no P0–P2. P3 depth off-by-one: fixed and re-verified.
  P3 `source_binding.rs` size: follow-up below.

**Regressions** (`-p garns_resolver`; 43 test files plus unit and doc tests):
- Debug suite: 45 targets, 391 passed, 0 failed, 5 ignored.
- `G6AU_VERIFY_COMPOSITION=1 ... -- --skip grows`: 374 passed, 0 failed. The
  member growth tests run past 5 minutes under composition verification at HEAD
  too (measured), so they are skipped there.
- `G6AU_LEGACY_ORACLE=1` (member values, structural paths, pack expressions,
  packs): 28 passed. Release `template_parity` example: builds.
- Growth: `written_constructor_work_grows_linearly` (64 → 256 elements, every
  counter including the Cell counters) and every existing growth suite pass.

**Remaining limitations:**
1. Non-value defaults are still evaluated at signature time.
2. Written constructors in member and concept call positions, after an
   expansion, or into value/constrained formals keep the existing route.
   Elementwise expansions in guard arguments keep the existing route.
3. Application completion of a formed constructor is legacy (M5b): visible
   `application`, `selection`, `use-application`, `signature`.
4. Binder formation stays visible for type and module arguments and declined
   pack elements; top-level applications bind in the root shell.
5. A probe and a call still form equal arguments separately (linear).
6. X-14, X-15 and X-17 untouched and open.
7. Existing difference, not from this batch (reviewer, HEAD-confirmed):
   `Count[K + "x", K / 0]` in a member call reports the first element on the
   legacy route and the second on graph/binder. M5d-class; not yet pinned.

**Follow-ups:** split `source_binding.rs` (1,269 lines; it was 1,194 at HEAD and
already over the 1,000-line rule) as its own relocation with rust-split. Next
batch per the backlog: M5a, or written constructors in member/concept positions
once their structural composition is linear.

## ZT-Magenta — scheduler-only vertical delivery, 1 November 2026

Starting tuple verified: workspace `c7d5eabed00d56ec742dadc9158df97ed16e1a36`,
GARNS `eb38b3fed1be357dd6d41d8b67e8fd8117d23f5e`.
M4C-W1 was inspected and preserved with `gwz stash push -u -m
"M4C-W1 incomplete segmented-pack groundwork"`. Exact coordinated identifier:
`stash_unix_ms_1793532795602` (`unix-ms:1793532795602`, member `mem_garns`).
`gwz status` then reported only `On branch main` (clean). Do not apply, pop or
drop this stash; it is reference material, not an accepted foundation.

Operator amendment supersedes M4C-S's storage-first implementation order.
Deliverable: existing peeling source/expected fixture first, then forwarding/zip
and remaining variadic shapes, from authored entry through semantic dependency
nodes in the existing scheduler, with route assertions as well as answers.
Migrate prerequisites vertically and retire superseded paths as replacements
land. No new/expanded old-evaluator acceptance tests. Shared bounded leaves may
remain synchronous. One implementer and one reviewer: early representation/
execution check on the first representative path, final coherent-batch review.

Editable: `native/resolver` sources/tests and this evidence log (review reports
in dev-docs). Reference-only: grammar/parser, `native/syntax`, `native/values`,
Python frontend and dependencies. Outcome 1 only, with demonstrated evaluator
prerequisites; no graph production, inheritance, new semantics or file-split
project. No commit/push authorized.

Storage evidence must include allocation/storage, hashing, collision-safe
comparison, traversal, proofs, projection and reporting. Avoid bounded-segment
flattening with repeated prepends and unchecked usize-to-u32 indexing.
Construction-independent identity is required. X-14/X-15/X-17 remain OPEN until
independent evidence supports closure. Incomplete examples remain explicit.

## ZT-Magenta — reviewed incomplete vertical checkpoint, 1 November 2026

**Status: preserved uncommitted; not completion of outcome 1 or evaluator
retirement. No commit or push. Full operator outcome remains NO-GO.**

Starting heads remain workspace `c7d5eabed00d56ec742dadc9158df97ed16e1a36`,
GARNS `eb38b3fed1be357dd6d41d8b67e8fd8117d23f5e`.
The original unfinished M4C-W1 remains in coordinated stash
`stash_unix_ms_1793532795602`, native member object
`2ec29ccf17701a60a1d959c9bd6862c63145416c`, message
`M4C-W1 incomplete segmented-pack groundwork`. Clean `gwz status` was verified
immediately after that stash, before new edits. It was not applied/popped/dropped.
The rejected eight-segment fallback (231 -> 3,999 copied elements, 17.31x for
64 -> 256 repeated prepends), usize-to-u32 index wrap and unintegrated contiguous
consumers/producers were not imported. Only synthetic generator source was read
as reference. Baseline collision-safe, construction-independent pack identity
and checked usize element indexing remain.

### Implemented source-to-result proof

`Session::resolve_scheduled` drives the authored RHS in the existing Runtime:
registration, source references/symbols/aliases, signature dependencies,
written/default/expanded arguments, application, existing selection/candidate
work, selected members and scalar operands to the result. There is no older
semantic fallback; unsupported dependencies explicitly decline and nested
drivers are rejected. Successful source terms share one context-keyed memo.
Completed selections/concepts are read before requesting their producers.

Unchanged original source/expected pairs pass (20 rows, both query orders,
warm repeats), with legacy root/in-task audit maps empty:

- `peeling` (first vertical proof).
- `expansions` (forwarding, zip, empty and capture cases).
- `defaults` (dependent type defaults and family-contract forwarding).
- `family_patterns` (fixed/variadic family capture, application/reapplication,
  incompatibility and pack cases).

Additional scheduler-only checks exercise recursive written constructors
(`Len[Tuple[Tail...]].Result + 1`), builtins, explicit/elementwise indices
(including rejection of 2^32), formal-dependent value constraints, alias
forwarding, public primary formal reads, cycle/limit diagnostics, warm semantic
reuse and written-versus-captured module-family formation.

### Review and validation

One implementer and one reviewer throughout. Early check and two focused
closures are filed verbatim in `ZT-Magenta-Early-ReviewCode{,-2,-3}.md`.
Final coherent review is `ZT-Magenta-ReviewCode.md`; merged correction map:
`ZT-Magenta-RemPlan.md`. Final findings were independently closed in
`ZT-Magenta-ReviewCode-2.md` (carried forward through the byte-equivalent LF
normalization in `ZT-Magenta-ReviewCode-3.md`). The original and corrected
23-file manifests are retained; final object: `ZT-Magenta-ReviewObject-3.json`.
This is GO to preserve this incomplete checkpoint only, not full acceptance.

- Corrected debug resolver suite: **47 targets; 407 passed, 0 failed, 11 ignored**.
  Six ignored cases are deliberately unfinished scheduler-only desired goldens;
  the other five were existing ignores. Explicitly running those six produced
  **0 passed, 6 failed**, with migration diagnostics; no accepted fallback.
- Corrected release growth: **2 passed**, 64 -> 256, every collected counter
  <=4.5x for peeling, forwarding, shared positive fan-out, recursive written
  constructors and a mixed source/selection cycle ring. Maximum observed ratio
  is 4.0x (forwarding 3.9091x). Mixed-cycle stall visits: 6,315 -> 25,131;
  one stall pass at both sizes.
- Final finding regressions: written module families auto-apply through graph
  requests with an explicit empty formed pack; captured families do not.
  Mixed SCCs prepare one shared authored origin before application-only cycle
  projection, preserve typed signature outcomes and leave the Session reusable.
- Store/Cell and Core counters, source memo/syntax/dependency storage,
  value/semantic/causal pack storage, hashing, comparison and traversal, and
  returned-term reporting are in `ZT-Magenta-Validation.json`. Example
  value/semantic storage+hashing: peel/fan-out 137 -> 521; forwarding 204 -> 780;
  constructor 202 -> 778; mixed ring 386 -> 1,538.

### Explicitly unfinished; no acceptance row closes

1. Normal `Session::resolve` is still the previous entry. The recursive/plain/use
   evaluators and their caches have not been removed. The strict source entry
   and retained causal scheduling/signatures still require unification; this
   additive API is migration work, not a permanent second evaluator.
2. Desired fixtures `alias_patterns`, `alias_probes`, `argument_probes`,
   `index_probes`, `family_probes`, `nested_probes` remain ignored and failing
   on the source scheduler. Remaining causal/probe argument/result dependencies,
   alias/type pattern replay, candidate defaults, list-type construction,
   family-result surfaces and concrete selection during registration remain
   incomplete. Expected answers are unchanged; do not bless unsupported results.
3. **X-14, X-15, X-17 remain OPEN.** Named positive-shape causal storage,
   selection projections and materialized-composition work are zero; that is
   not evidence for the unfinished causal composition/projection/reporting paths.
   Returned-term traversal is not the deferred-proof observer. General
   concatenation storage still uses baseline copies; shared-failure fan-out,
   structural deferral premises and complete observer/direct-slice traversal
   inventory remain outstanding.
4. The original storage stash remains reference-only. The next vertical cases
   must carry semantic results and causes through the scheduler across the
   remaining probe boundaries, integrate measured storage/proof prerequisites,
   and retire the replaced paths. No semantic decision is requested for these
   implementation gaps; no grammar/parser/dependency expansion is authorized.

See `ZT-Magenta-Scheduler-Draft.md` for mechanism boundaries and review scope.

## ZT-Magenta outcome-1 continuation — 1 November 2026

Starting from the reviewed uncommitted object `ZT-Magenta-ReviewObject-3.json`;
all 23 hashes verified unchanged. M4C-W1 stash remains untouched.
Deliverable: finish the six scheduler-only fixture groups vertically, preserving
the four passing original pairs and existing regressions; retire replaced paths
as their operations become complete. First selected failing golden:
`alias_patterns` (currently declines authored alias/type patterns at registration).
Necessary dependencies: alias/type target formation, deferred non-deduced checks
and their causes, then the causal probe dependencies exposed by the other goldens.

Editable: native/resolver and dev-docs continuation/backlog/review evidence.
Reference-only: grammar/parser, syntax/values crates, Python and dependencies.
General resolver migration and unrelated language features remain out of scope.
X-14/X-15/X-17, including avoidable Store copying, remain required and open until
storage/hash/equality/traversal/proof/projection/reporting evidence supports closure.
One implementer, same single reviewer. Architecture check only for a shared
representation/invariant change; focused tests during work, one final batch
review. No new old-evaluator tests, commit or push.


## ZT-Magenta outcome-one fixture batch — 2 November 2026, review in progress

Built on reviewed uncommitted object .3; candidate object .4 is
`ZT-Magenta-ReviewObject-4.json` (47 Rust files). Both heads remain workspace
c7d5eab / GARNS eb38b3f. M4C-W1 coordinated stash
`stash_unix_ms_1793532795602`, member object
`2ec29ccf17701a60a1d959c9bd6862c63145416c`, was neither applied nor changed.
No staging, commit or push.

All six previously pending source/expected groups are active scheduler goldens:
alias_patterns, alias_probes, argument_probes, index_probes, family_probes and
nested_probes. Together with the four preserved groups, 140 unchanged expected
rows run in both orders and warm repeats. Root and nested route audits must be
empty. The causal adapter uses the existing Runtime/binder/selection/Boolean and
proof mechanisms; graph source scalar/application duplicate drivers were retired.
The historical plain binder is still needed outside the strict entry and now
explicitly declines formation inside it; normal production resolver retirement
remains outcome two.

Measured prerequisites include persistent AVL leaf/concat packs, mixed
written/captured source-binder storage, semantic/proof/layout consumers, exact-use
closed projector certificates, strict-descendant coverage separated from exact
anchor facets, checked offsets and resource propagation. See
`ZT-Magenta-Outcome1-Draft.md`, early review files .4 through .7 and
`ZT-Magenta-Validation-4.json` for the invariant changes and counterexamples.

Named release semantic growth gates (64 -> 256, every counter <=4.5x) passed:
peeling, forwarding, fan-out, recursive constructors, mixed SCCs, X-14 success and
shared failure, X-15 success and shared failure. Store/hash/equality/node/element
traversal, Uses records/proof/environment work and summary/path work are counted.
X-15 term storage/hash is 262 -> 1,030, comparisons 63 -> 255 and traversal
970 -> 3,850. These are named-shape improvements, not end-to-end closure.

**Required remaining reporting work is reproduced.** Exact expanded reporting has
12,288 -> 196,608 materialized atoms and 27,118 -> 357,200 observer DAG nodes.
Preparation is explicit and counted separately; observation is exact and history
independent, without semantic reevaluation. The new scheduler-only ignored X-17
reporting gate fails its growth bound. It is not accepted performance completion.

The final frozen-object review also found a construction-history AVL invariant
failure after canonicalization to an equal flat suffix; remediation is pending.
Broader regression reached two unchanged tests whose structural-projection work
counter missed the new exact-atom path; answers/routing passed and the counter
fix is pending. Successful targets are preserved while unrun targets continue.
The .4 object is not an accepted checkpoint yet.

Ignored inventory: new X-17 expanded reporting gate; existing P3-046 known zip
mismatch before a third pending pack; two P3-089 pending-index decisions; P3-175
typed value candidate keys; the load-sensitive environment clock check. None of
the ten original fixture goldens is ignored. No new old-evaluator test was added.

**Outcome one and X-14/X-15/X-17 remain OPEN.** Pending planning/index decisions,
full report performance, constrained-family result surfaces and unproved recursive
formed-family forwarding remain explicit limits. Grammar/parser, syntax/values,
Python/dependencies, general migration and graph/application production remain
reference-only or outside this batch. No operator semantic decision is requested.

## ZT-Magenta corrected outcome-one checkpoint — 2 November 2026 (.6)

Supersedes the pending .4 remediation status above. All ten original fixture
source/expected groups pass strictly through the scheduler: 140 unchanged rows,
both caller orders and warm repeats, empty root AND nested legacy-route audits.
All six previously pending groups are active. No new old-evaluator test was added.
The final scheduler acceptance target has 25 active tests.

F3 structural-work accounting is corrected and the three unchanged regressions
pass. F4 canonical-content / AVL-structure interference is corrected by distinct
physical-node interning and public content publication; all eight storage
primitives, including seeded prefix/suffix/slice/mirror histories, pass. No
segment cap or unchecked usize index narrowing was reused. Store term cloning
and backing-array Vec copies were removed from the affected consumers.

Exact reporting now maps reusable element-only set subtrees; root/slice/nested
causes remain exact and outside global cached images. Length, changed-context,
decoration, empty and excluded-child validity controls pass. Raw child validity,
opaque projected formation validity, payload and shape remain separate, with
scheduler hard/soft prefix-formation tests. No permission result is cached.
Descriptor hashing/comparisons, segment search, map traversal/hits and all retained
cache descriptor/segment/image storage are measured.

Validation: frozen .6 66 library + 25 scheduler acceptance + 7 growth = 98 pass,
0 fail/ignore. Release growth 7 pass,0 fail/ignore. Broader regression 432 pass,
0 fail,5 existing ignored across 47 target result records. That broader run
spanned the correction window; final affected targets were rerun against the
frozen .6 tree. No duplicate full verification is claimed. See
ZT-Magenta-Validation-6.json and ZT-Magenta-Outcome1-Draft-6.md.

Named source evaluation counters retain the 4.5x bound at 64->256. Exact reporting
actual atom work 508->1020->2044, map steps 24903->52110->108597, emitted DAG
nodes 6830->13932->28394 and set nodes 41757->86638->178465. The original all-field
4.5x reporting gate failed and is preserved as evidence. The now-active gate
explicitly allows 6x for NEW cache image storage 752->1647->3566 and cache-hit
counts 555->1258->2793; all other measured fields retain 4.5x. Cache hits are also
charged in map steps. This is measured progress, not all-storage 4.5x or a global
asymptotic proof. Seeded AVL primitive structural work uses its explicit 8x bound.

No new scheduler test is ignored. Five existing ignored checks remain: P3-046
known zip mismatch before a pending source; two P3-089 pending-index decisions;
P3-175 typed candidate keys; and the load-sensitive environment clock check.
Family result constraints still decline; omitted family defaults in alias
specialization-pattern bodies and recursive formed-family forwarding growth
remain unproved. Mixed/unsupported proof transforms can still use exact eager
work. General production switchover/retirement remains outcome two.

**Outcome one, X-14, X-15 and X-17 remain OPEN.** Full old-evaluator removal,
general migration, grammar/parser/dependencies, Python and graph/application
production were not added to this batch. The storage/projection/report changes
are documented variadic prerequisites, not unrelated scope expansion.

Frozen object ZT-Magenta-ReviewObject-6.json SHA256
2c452d9115887dbe68bc5352832f8353b49d4e9bd75418057d9d7bee9db1783b:
48 Rust files, 20 unchanged fixture hashes. Independent affected-remediation
review: GO for this incomplete uncommitted checkpoint; F3/F4 closed, no new blocking findings (ZT-Magenta-ReviewCode-6.md). Outcome-one/full completion remains NO-GO. Original stash stash_unix_ms_1793532795602,
member 2ec29ccf17701a60a1d959c9bd6862c63145416c, remains untouched. Committed heads
remain workspace c7d5eab / GARNS eb38b3f. Nothing staged, committed or pushed.

## Operator approval and local remediation handoff - 2 November 2026

The operator approved the explicit 6x bound for the two exact-reporting cache
counters (composition_map_entries and composition_map_hits) at 64 -> 256 inputs.
All other named reporting fields retain their existing 4.5x gates. This approval
does not approve the separate 8x primitive structural-work bound, establish a
global complexity guarantee, or close outcome one / X-14 / X-15 / X-17.

Authorized delivery: commit and push the reviewed .6 checkpoint, pull both repos
into the Mac root workspace, then remedy remaining outcome-one issues locally.
Editable for remediation: native/resolver and its tests, continuation/backlog and
focused evidence. Grammar/parser, syntax/values, Python and other dependencies
remain reference-only; general production switchover stays outcome two. Preserve
existing golden sources/answers and strict root/nested scheduler route assertions.
The original M4C-W1 stash remains untouched.

## Local X-14/X-15/X-17 remediation - 2 November 2026

The reviewed Magenta checkpoint is committed/pushed at workspace `1f8bc4a`,
GARNS `029d8c0`, and has been pulled into the Mac root workspace. The operator
approved the two named 6x report-cache bounds. Subsequent local, uncommitted
repairs cover captured-module member-probe fan-out and fixed-parameter pack
reporting, with context, cache, diagnostic and observation controls.

See `RustResolver-Local-Proof-Remediation.md` for failing-before evidence, exact
measured improvements, validation provenance and scope limits. Final affected
debug checks: 103 passed, zero failed/ignored; release growth: nine passed.
Original fixture sources/answers are unchanged. These local changes have not
received a new independent review and do not close global findings, ARCH rows
or production retirement. Legacy consumers and other recorded semantic gaps
remain separate migration work. No grammar/parser/dependency changes.

## Operator checkpoint instruction: review deferred

The operator explicitly directed committing the tested local X-14/X-15/X-17
repairs now, without starting independent review. The pending review is a TODO,
not a prerequisite for this checkpoint commit. See the checklist in
`RustResolver-Local-Proof-Remediation.md`. No final acceptance, global finding
closure or production retirement is claimed. No push of this local checkpoint
was requested. This supersedes the previous uncommitted status for the repairs.

## Authorized outcome-one coverage closeout

The operator requested finishing the finite coverage verification after the local
proof-remediation checkpoint (GARNS f37cd7d / workspace 761a438). Deliverables:
run the four held semantic obligations through resolve_scheduled; exercise family
result constraints and omitted defaults in alias specialization patterns; measure
recursive formed-family forwarding; repair demonstrated scheduler failures and
record the resulting outcome-one disposition. Editable: native/resolver, tests
and these dev-docs. Grammar/parser, syntax/values, Python and external dependencies
are reference-only. Production switchover/legacy retirement remain outcome two.
Independent review remains deferred by explicit operator direction. No new tests
target the old evaluator; unchanged source/expected fixtures and empty root/nested
legacy audits remain required. No commit or push of this new pass is requested.


## Outcome-one finite coverage closeout — implemented, 2 November 2026

The seven initial strict scheduler-only reproductions failed against `f37cd7d`.
The repairs and five additional controls now pass, plus one semantic-cache reuse
and distinct-context control (13 active closeout tests total). The four held
obligations are P3-046, both P3-089 cases, and P3-175. Family-result surfaces with
formal defaults and variadic captures, omitted defaults in alias pattern bodies,
and recursive formed-family forwarding now have active source-to-result evidence.
Original golden source/expected pairs are unchanged; root and nested legacy-route
audits remain empty. No test was added against the older evaluator.

The shared index and candidate-registration policies own the held semantic fixes.
Family completion drives existing member/signature/source graph requests with
shared structural compatibility policy and completed semantic-cache results.
It preserves contract defaults, ordered early failures and caller context.
Forwarded captured packs retain persistent value/use views rather than flattening
at every recursive call. The new 64 -> 256 forwarding generator has at most
4.00x growth across all collected counters; warm repeats do no measured new
semantic work.

Validation: the broad resolver regression passed 450 tests, zero failed, five
existing ignores, across 48 result records. This preceded the final small
contract memo-reuse correction; final affected debug checks then passed 51 tests
(28 scheduler, 13 closeout, 10 growth), zero failed/ignored. Exact-composition
verification on the final strict scheduler/closeout targets passed 41 tests.
Final release growth passed all 10 tests, zero failed/ignored.
An auxiliary combined verification/performance invocation was unsuitable because
it counts eager comparison work; it is excluded from performance evidence, and
normal measured growth and verification are run separately without changing gates.

See [the closeout report](RustResolver-Outcome1-Coverage-Closeout.md) for the
coverage map, failing-before behavior, counts and remaining limitations. The
finite implementation/coverage pass is complete. Independent review, including
X-14/X-15/X-17 review, remains a TODO per operator instruction. Formal acceptance
and ARCH rows are unchanged. Outcome two owns production switchover and legacy
retirement; outcome three owns Rust graph/application integration. No grammar,
parser, values/syntax or dependency changes. This pass is uncommitted/unpushed;
the earlier local proof-repair checkpoint remains `f37cd7d` / `761a438`.


## Original held tests aligned with the scheduler — 2 November 2026

Operator instruction: migrate and unskip the four held tests now that their
scheduler fixes pass. Scope: resolver tests and these closeout notes only;
resolver implementation, grammar/parser, syntax/values and dependencies remain
unchanged by this alignment. No commit or push requested.

`g6au_decisions.rs` now runs P3-046, both P3-089 held cases and P3-175 through
`resolve_scheduled` under their original test names, with their ignore markers
removed. Each requires empty root and nested legacy-route audits, both query
orders and warm repeats. The index cases retain pending and concrete controls;
typed candidates also run in both declaration orders. Four duplicate replacement
tests were removed from `variadic_closeout.rs`, preserving 13 scheduler closeout
cases in total across the two files.

Affected verification: `cargo test -p garns_resolver --test g6au_decisions --test
variadic_closeout` passed 22 tests, zero failed or ignored (13 + 9). Formatting
and whitespace checks pass. The only remaining `#[ignore]` in resolver tests is
`environments::growing_prefix_lookups_keep_coarse_time_linear`, whose elapsed-time
measurement is deliberately excluded from the normal suite. No independent
review or formal acceptance closure is claimed; the existing review TODO stands.


## Operator checkpoint authorization — 2 November 2026

The operator directed committing and pushing the tested coverage closeout and
original-test alignment through GWZ. Include the source fixes, synthetic tests,
closeout report and continuation/backlog notes. Preserve independent review of
this pass and X-14/X-15/X-17 as TODOs; no formal acceptance or ARCH closure is
implied. Validation remains as recorded above; no implementation changed during
checkpoint preparation. This supersedes the prior uncommitted/unpushed status.


## Resolver-unification lane: deferred review findings corrected — 2 November 2026

The operator requested a separate review, then authorized correcting its three
findings in the new lane. GWZ created resolver-unification at
`/Volumes/projects/limbo/garns-wz-resolver-unification` from the pushed checkpoint.
Both repos use `codex/resolver-unification`; branch metadata was committed/pushed
at workspace `6603db6`, member `e6f7502`. These subsequent corrections are
uncommitted/unpushed. Original root implementation was left unchanged.

Scope: R1–R3 resolver corrections, scheduler-only regressions and handoff notes.
Grammar/parser, syntax/values, Python, external dependencies and original goldens
remain unchanged. General production migration was not added to this repair.

R1 preserves public-only Surface lookup and prevents lexical-private success
from entering the semantic compatibility memo. R2 reuses one pattern argument
completer to rebind formal defaults/pack slots into supplied signatures, including
extra, dependent and contextually typed defaults. R3 uses the existing resumable
binder for the definite prefix before preserving an unknown expansion. Typed
formation now consumes the already-prepared slot in written/default requests.
Family-view forwarding is iterative and budgeted; no second binder/evaluator or
legacy fallback was added.

The separate reviewer accepted these affected corrections, with no additional
actionable P0/P1/P2. Original named X-14/X-15/X-17 review checks passed 14 focused
tests without another actionable proof finding. The bounded review TODOs are
discharged; no formal ARCH/global finding closure is claimed. See
[RustResolver-Deferred-Review.md](RustResolver-Deferred-Review.md) (original findings
and appended correction review) and
[ResolverUnification-Review-Repairs.md](ResolverUnification-Review-Repairs.md).

Final validation on the corrected code:
- Full resolver suite: **460 passed, 0 failed, 1 existing timing ignore**, 49 result
  records. All four formerly held semantic tests are active scheduler tests.
- Affected debug targets: **69 passed, 0 failed, 0 ignored**.
- Exact-composition verification, scheduler semantic targets: **46 passed**.
- Release review/growth targets: **19 passed**, including all 10 growth checks.
- Changed Rust format/syntax and whitespace checks pass. No conditional attributes
  were added; source_binding.rs retains CRLF. Original fixtures/answers and all
  performance bounds are unchanged.

Outcome two still owns the production scheduler entry and duplicate-route
retirement; outcome three owns graph/application integration. Fixes are ready as
a reviewed checkpoint on the new lane; no further increment was started.


## Resolver-unification repair checkpoint authorized — 2 November 2026

The operator requested commit and push of the reviewed R1–R3 corrections and
handoff notes through GWZ on codex/resolver-unification. The recorded 460-test
regression, 69 affected checks, 46 exact-composition checks and 19 release checks
cover the frozen source. No implementation changed during checkpoint preparation.
This supersedes the preceding uncommitted/unpushed repair status; no production
entry migration, global finding or ARCH acceptance closure is implied.


## Resolved graph text specification draft — 2 November 2026

The operator requested formal text output for the Rust-owned resolved graph and
asked about JSON/XML alternatives and prior YIDL/JSON usage. Documentation-only
scope: ResolvedGraphText-DRAFT.md, three illustrative JSON documents, links from
ResolvedGraphAPI.md and the migration backlog, and this log. Resolver/parser,
grammar, Python, dependencies and existing goldens are unchanged.

The draft recommends JSON v1, with typed node/reference and shared-sequence
records, exact values, source locations, explicit root/result states, diagnostics
and generic dependencies. It preserves the existing graph API as the semantic
authority and prohibits serializer-side resolution or a Python graph copy.
Canonical sequence/proof normalization, root/result and pending-data API additions,
position units and diagnostic framing are explicitly identified for reconciliation;
no implemented serializer, graph production, executable JSON Schema or coverage
acceptance is claimed. Examples are illustrative rather than compiler output.

Current GARNS imports YIDL Dataclass for lifecycle/model construction; no
dataclasses-json integration was found. The pinned YIDL README was inspected
read-only through GitHub; existing CST, diagnostics, parity and migration JSON
are distinct formats. The backlog now records the operator's graph-first
remaining sequence, retaining completed work and historical milestone labels.
This draft and its format/API choices remain review proposals, not new language
features or an implementation authorization. Nothing committed or pushed.

Draft validation: all three JSON examples pass strict syntax, envelope, reference,
sequence-length and result-state checks. Unknown versions, dangling references,
false-success state, duplicate keys and nonfinite JSON are rejected by the
temporary example checker. These are document consistency checks, not tests of
an implemented Rust serializer or a complete schema engine. Whitespace checks
pass; no compiler tests were rerun for this documentation-only change.

### Hash-ID amendment and collision policy — 2 November 2026

The operator requested hash-based semantic node IDs, then explicitly relaxed
absolute stability for genuine hash collisions. The text draft now specifies
full SHA-256 IDs, full-key comparison before sharing, and numbered collision
suffixes. Suffix order may depend on discovery order across fresh builds; this
exception must not block delivery. Repeated references retain their assigned ID
within a published graph. Ordinary semantic identities should remain stable,
without line numbers, allocation order or task order in their keys.

The amendment is documentation-only. Per-node key mapping/encoding remains an
explicit API reconciliation item; hashing must not flatten shared pack tails.
Illustrative examples keep abbreviated symbolic labels, explicitly distinguished
from literal hash wire IDs. No serializer, hash implementation or compiler
coverage is claimed, and nothing was committed or pushed.

### Serializer/deserializer step added — 2 November 2026

The operator requested an explicit implementation step for both directions of
the proposed graph text format. Section 13 of ResolvedGraphText-DRAFT.md and the
graph-first backlog now place that work in the first production graph slice,
with coverage expanding through the same production API. The API note links
the reader's purpose: reconstruct Rust ownership and shared/cyclic links, then
validate and publish read-only, without re-resolution or a Python graph copy.

Required evidence includes a real source -> scheduler -> graph -> export ->
import round trip, direct identity-sharing checks, malformed-input rejection,
pending/failed state preservation, re-export consistency and measured work.
Normal live access does not require JSON reload. This is a documentation-only
plan amendment; no reader, writer, resolver or dependency implementation changed.

The operator also requested Python bindings. The same first slice now explicitly
includes live/imported Rust graph views and import/export bindings, with Python
round-trip, ownership/lifetime, sharing and read-only checks. No parallel Python
dataclass graph or Python resolver is introduced. This addition is recorded in
the text draft and backlog; bindings remain unimplemented by this doc task.

### Formal Taut flat-record definition — 2 November 2026

The operator requested the formal transport definition in Taut, then asked that
the matching-payload validation limitation be highlighted. Added
`schemas/resolved_graph.taut.py` and `schemas/ResolvedGraphTaut-DRAFT.md` under
dev-docs, linked from the graph text draft, graph API note and migration backlog.
Boundary: authored schema and documentation only; Taut, native dependencies,
resolver, parser, Python implementation and existing goldens remain read-only.

The schema defines 44 messages and 15 enums covering every proposed node family,
the envelope, root outcomes, sequence views, diagnostics and pending dependencies.
Only NodeRef IDs represent graph edges. Taut has no oneof: the mapping note
prominently requires the graph validator to check matching payloads and reject
missing/extra/mismatched arms, with explicit zero-arm cases. Required-nullable
Taut fields do not change GARNS optionality or language null semantics.

Validation used the existing local Taut toolchain at
`3c6d07ecb4cdb2496dd1a7524e270f8cc11a7640`, without installation or dependency
changes. Schema validation and IR export/reload pass; generated Python types
load; generated Rust types compile. Scratch projections of the complete,
pending and failed illustrations round-trip through the existing Python CBOR/
JSON codecs. Generated Rust decodes/re-encodes the same Python CBOR byte-for-byte
for all three, retaining the shared type ID. These are transport feasibility
checks, not source-to-production-graph acceptance.

Source inspection found the current `taut.wire.jsoncodec` and `tautc json` bridge
despite the README's deferred-profile statement. The mapping note records its
differences from our flatter JSON proposal, including integer strings, payload
arms and strict-validation requirements. No Taut README/source was changed.
Generated files and check harnesses remain external scratch, not new maintained
Rust/Python record definitions. The actual graph producer, JSON projection,
graph validator, reader/writer and bindings are still implementation work.

### Taut adoption and two Python surfaces — 2 November 2026

The operator selected Taut for portable-record read/write, with Rust responsible
for production graph import. Explicitly recorded both Python graph bindings
(Rust-owned read-only views) and schema-derived flat-record read/write (inspection
and synthetic test fixture generation, without a Python resolver/graph copy).
Both languages must use the same graph JSON projection. Added cross-language
fixture/import/export checks to the first slice. `resolved-graph.garns.json` is
the proposed default artifact name; envelope format/version remain authoritative.
Only schema documentation/plan text changed; no codec or binding implementation,
dependency adoption, commit or push occurred in this amendment.

The operator challenged keeping the adopted schema source in dev-docs. Moved
the authored definition to member-root `schemas/resolved_graph.taut.py`, shared
by the intended Rust/Python consumers, and updated links/generation instructions.
The explanation stays in dev-docs; no generated implementation was moved into
the source tree by that relocation.

The operator then questioned the separate top-level schemas directory. The
definition is now colocated with its owning format component at
`native/resolver/src/resolved_graph/resolved_graph.taut.py`; both language
generators consume that single source. Documentation links/commands were updated.

The operator selected checked-in generated source: ordinary builds must not
require Taut, while schema development/regeneration does. Recorded that policy
in the schema note, graph text draft and backlog, including required codec runtime
artifacts, a pinned development toolchain and explicit regeneration/drift checks.
This does not claim the scratch-generated bindings are already integrated.

## First native graph and Taut transport slice — 2 November 2026

The operator authorized one real parsed-record graph, then extended it to
checked-in generated Rust/Python records and a JSON round trip, including Python
fixture generation. Scope and evidence are recorded in
[ResolvedGraph-FirstSlice.md](ResolvedGraph-FirstSlice.md). The authored Taut
schema is colocated at `native/resolver/src/resolved_graph/resolved_graph.taut.py`.
Normal builds do not invoke Taut; explicit generation/drift checking uses the
pinned developer toolchain. Required generated codec runtime and MIT notice are
included. Existing locked Serde/SHA-256 versions are now direct resolver
dependencies; no external dependency source or parser/grammar was changed.

The new graph uses existing declaration metadata and strict scheduler demands;
its public read-only views own their data independently of parser/session
lifetimes. Two distinct fields share one scalar type identity. Every new source
case audits zero old-route transitions. A fixed parsed-source/JSON golden now
tests the graph API and transport, rather than a bespoke term rendering.

Rust import allocates IDs, validates/links, then publishes the same read-only
graph API without parsing GARNS or running resolution. It preserves external
IDs using a counted canonical-encoding cache. Full hash IDs exclude source
coordinates and use the operator-approved suffix policy on real collisions.
Python generated records plus record I/O support both Rust-produced data and
independently authored synthetic fixtures; they are not a Python semantic graph.

Validation on the final implementation: **472 passed, 0 failed, 1 existing timing
ignore** in the full resolver suite; **4 Python binding tests passed**. This
includes 11 graph integration tests, a forced-collision unit check, schema/source
drift checks, source-to-JSON golden equality, two-way Python fixture interop,
malformed input rejection, graph lifetimes and bounded 64 -> 256 field growth.
Formatting/whitespace pass, no conditional attributes were introduced, and the
existing lib.rs retains CRLF. No existing goldens or growth bounds were weakened.

The supported transport subset is complete plain-record library roots with
scalar builtin field types and item sequences. Expressions, worlds/resources,
generic bindings, pending/failed artifacts, slice/concat representations, cycles
and live Python graph views remain future work. This is not full graph acceptance
or old-evaluator retirement. Independent review remains TODO; nothing committed
or pushed by this implementation task.

### Graph round-trip checkpoint authorization — 2 November 2026

The operator requested commit, then push, of the tested graph/transport slice and
its schema, generated sources, fixtures and documentation. This supersedes the
preceding uncommitted/unpushed status. Independent review remains an explicit
TODO; checkpointing does not claim review completion, full graph coverage,
old-evaluator retirement or ARCH acceptance. The recorded 472-native/4-Python
verification covers the unchanged implementation; only checkpoint notes changed.

### Checkpoint review waived — 2 November 2026

After the graph/transport checkpoint was committed and pushed, the operator
explicitly chose to skip its separate independent review and move on. The
review TODO for this checkpoint is therefore waived, not marked as reviewed.
Existing test evidence and scope limits stand; later batch review policy and
formal acceptance requirements are unchanged. Only these planning/status notes
changed in response; no new implementation phase has started.

### Short noncryptographic identity hash selected — 2 November 2026

During Python-view implementation the operator explicitly replaced the
conservative SHA-256 text IDs with XXH3-64: 64 bits rendered as 16 lowercase hex
characters. The operator chose to proceed without an algorithm benchmark; no
local speedup factor is claimed. Identity-key profile 2 makes the transition
explicit. Full-key collision comparison and numbered suffixes are unchanged.
Only the source-to-JSON golden IDs are intentionally refreshed; semantic answers
and growth bounds are unchanged. Reader support for earlier long IDs is passive
reference preservation, with no old hashing writer or evaluation fallback.
Parser/grammar security fingerprints remain unchanged. The Taut schema needs no
change because the reference fields are strings. These updates are not committed
or pushed yet; the preceding checkpoint's review waiver remains recorded.


### Python native graph views and focused hash verification

The follow-on exposes frozen Rust-owned graph/root/type/field/identity handles
to Python for both live resolution and JSON import. Existing ABC registration
and explicit library roots preserve the consumer boundary; no Python semantic
graph copy, JSON reload on live access or resolver fallback was added. See
`ResolvedGraph-PythonViews.md` for the supported subset and development setup.

Focused evidence: 12 Rust graph tests, 7 real-extension Python graph tests and
4 Python flat-record tests passed. The 9 existing native-parser compatibility
tests and generated-code drift check also passed. The operator waived further
broader regression and requested moving on with the focused change; the wider
resolver run was interrupted, not reported as passing. No benchmark was required.
The first-slice graph/transport review waiver remains recorded separately.
These follow-on changes are not committed or pushed.

### Schema-side graph-rule probe — uncommitted

The operator requested exploring Taut-side semantic metadata before continuing
complete Rust publication. `GRAPH_RULES_PROBE` in the existing schema now drives
a GARNS development generator that emits compiled Rust macro calls. Four Rust
checks and four generator checks pass; existing generated transport sources are
unchanged and both drift checks pass. The positive Rust fixture is produced by
the strict scheduler, not an older evaluator. This proves reference/category and
tagged-payload rule generation, not full graph publication or compiler semantic
inference. Taut, grammar, parser behavior and dependency sources remain unchanged.
See `ResolvedGraph-CompleteOutput.md` for scope, commands/files and limitations.
No changes from this probe have been committed or pushed.

### Taut property placement comparison — isolated and uncommitted

Taut was cloned and registered into the active workspace with GWZ at the
operator's request. They explicitly confirmed this is still a design probe.
Taut's production source/IR/codecs/generators remain unchanged; isolated helpers
in its `probes/application_properties` directory carry field/message-local
namespaced properties through the existing DSL. GARNS's comparison script
round-trips those properties through an explicit probe envelope and emits the
same compiled Rust checks as the original table. Focused evidence: 9 Taut tests,
5 generator tests, 4 compiled Rust tests, and both graph-codegen drift checks
pass. Normal generated types and wire bytes remain unchanged. Full graph
publication is still pending; no production annotation API, semantic policy,
IR extension or release was adopted. No commits or pushes were made.

### Fully specified reference-generation probe — uncommitted

At the operator's instruction, the second annotation probe now declares the
index, identity key, outer/nested tagged-payload mapping, target path and null/
error policies explicitly. `tools/probes/explicit_graph_contract.py` compiles
through the sibling Taut isolated generic compiler into direct typed Rust checks.
No handwritten GARNS-aware runtime validator is supplied. Four strict-scheduler
source/malformed-copy integration checks pass; seven Taut generator checks pass,
including compiling/executing Rust for a differently named graph. Direct drift
check passes. This proves the bounded reference case and corrects the first
probe's overstatement; full graph publication and remaining semantics stay open.
All changes remain isolated, uncommitted and unpushed.

### Explicit validation lifecycle and revised API proposal — uncommitted

The operator requested mutable drafts and caller-selected validation, with a
revised proposal for field-local oneof syntax and backward-compatible API
exposure. The sibling Taut note `OneOf-ExplicitValidation-PROPOSAL.md` recommends
separate generated validator modules and no new implicit constructor/codec
semantic checks. Public Case/report APIs remain proposed, not implemented.
The direct Rust probe now passes five tests, including invalid oneof construction,
existing record-codec round trip, explicit failure, in-place repair, explicit
success and failure again after later mutation. Validation preserves the input.
Production Taut source/IR/codecs, GARNS production publication/import, parser,
grammar and dependency pins remain unchanged; no commit or push was made.

### Explicit OneOf(enum) field and Case nominations — isolated syntax probe

The operator clarified that the discriminator F must itself declare
OneOf(Ref.Enum), with payload F declarations nominating it and an enum choice.
The sibling Taut revised proposal now documents that exact API. A self-contained
executable example and separate generated Rust validator are under its
`probes/application_properties/oneof_fields*` files. Six focused checks pass,
including Rust compilation/execution, nullable storage equivalence, normalized
metadata retention, explicit validation and zero/false/empty/unit payloads.
Seven earlier generic contract checks pass; generated-validator drift checks
pass. This is a local DSL shim only: production DSL/IR and Python/report APIs
remain unimplemented, and this first syntax probe rejects multiple groups.
Ordinary construction/codecs and GARNS production publication are unchanged.
No commit or push was made.

### Qualified enum references and keyword Case nominations — isolated

The operator requested defining ContentKind before schema and replacing both
Case strings with Case(kind=ContentKind.text). The sibling Taut probe now
supports named referenceable enum objects, OneOf(ContentKind), qualified members
and exactly one keyword field nomination. Eight syntax/normalization checks pass,
including rejecting a member from another enum with the same name. Generated
Rust output remains unchanged under the drift check. The revised proposal
records the API and compares Protobuf's implicit oneof case with the current
explicit discriminator/opt-in validator policy. All work remains uncommitted.

### Opt-in cross-language validation report probe — complete, uncommitted

The operator specified OneOf(enum, virtual=False/True), then resumed the bounded
validation implementation. The sibling Taut isolated probe now generates separate
Rust/Python validator modules returning snapshot ValidationReport objects. They
are called explicitly; normal data construction and codecs do not invoke them.
Non-virtual groups require a stored enum discriminator. Virtual discriminators
are removed from runtime/wire data and receive no first-cut validation or inferred
case selection. No virtual-only validator is generated.

All 37 focused Taut probe tests pass. Fifteen common cases have matching Rust/
Python validity, issue codes, structured paths and messages. Tests cover repair,
serialization before validation, unchanged input and old report snapshots,
zero/false/empty/unit payloads, multiple issues and selected nested oneof paths.
Unsupported nested constraint containers/wrappers fail generation. Older/new
validator artifacts and normal GARNS Taut record artifacts pass drift checks.
No production Taut DSL/IR/codecs/generator, dependency pin, GARNS resolver/graph
producer, grammar or parser changed. This completes the probe, not full graph
publication or production validation adoption. Everything remains uncommitted
and unpushed. See the sibling OneOf-ExplicitValidation-PROPOSAL.md for the API.

### Taut descriptor/oneof design checkpoint — publication requested

The operator requested commit/push of the pending probes and documentation across
Taut, GARNS and the workspace. The consolidated Taut build proposal completed the
review-loop skill: independent Consistency+Surface and Safety GO/GO, zero findings,
no remediation. See sibling taut/dev-docs/OneOf-ExplicitValidation-BuildProposal.md
and TautBuild-Verdict.md. Exact reviewed bytes/checksum are recorded there.

Latest contract: mandatory versioned descriptors on every newly generated message;
optional instance validation methods; shared general reports; Boolean/report and
local/recursive paths; schema-kind tags plus linked child descriptors; no mandatory
message base/interface or reflection; explicit incompatible old-artifact errors;
Python-first descriptor engine, all-nine completion; C++ noexcept and deliberate
new-contract goldens. This is design acceptance only. Concrete adapter ABIs and
runtime import wiring remain implementation-stage work.

The implementation is to occur in a separate Taut-focused workspace, not in this
GARNS lane. No such workspace is created by this checkpoint, no production feature
implementation or version bump is claimed, and no feature release has occurred.
The 42 focused probe tests are prior limited evidence, not production acceptance.

## Native Taut oneof transport integration — 2 November 2026

The GARNS schema now uses native OneOf/Case rules for all seven tagged record
families. Regeneration uses the sibling source compiler, with an explicit
checkout override and no installed-compiler fallback. Rust and Python records,
descriptors, validators and their runtime closure are checked into the source
layout; normal builds and isolated Python fixture writers need no Taut install.

Record I/O explicitly rejects invalid or incomplete generated validation reports.
25 focused Rust integration tests and seven Python record tests pass, including
the unchanged source/JSON golden and Python fixture interoperability. No broad
regression or independent review was requested for this integration. Changes are
uncommitted. Full publication remains open: the existing producer supports plain
records and scalar types, not every node family declared in the transport schema.
Parser, grammar and Taut implementation were unchanged by this GARNS batch.

## Graph golden migration and stable ABI — 2 November 2026

Five of ten shared fixture groups now compare production resolved-graph JSON:
peeling, alias_patterns, argument_probes, family_probes and nested_probes (102
scalar alias roots). Both native and Python imports preserve shared target
identity. Node/object ordering and logical source filename requirements are
explicit, with reversed traversal and separate-process/hash-seed checks.

48 focused Rust tests pass. One built stable-ABI wheel passes the same 17 Python
tests plus 12 subtests under Python 3.11 and 3.14. The operator authorized ABI3;
`abi3-py310` retains the extension's existing minimum without changing GARNS'
Python 3.11 requirement. Earlier development-test crashes were an interpreter
ABI mismatch, corrected by explicit build/interpreter selection and proper wheel
packaging. No Taut source or parser semantics changed. Generated drift checks pass.

The other five fixture groups and inline text goldens remain active and still
need publication of values, applications/families and per-root diagnostics. Full
graph publication and golden migration are not complete. New work is uncommitted
and has not been pushed. See ResolvedGraph-GoldenMigration.md for the inventory.

## Exact value-node publication checkpoint — 2 November 2026

The normal graph producer now publishes scalar integer, Boolean and text alias
targets. Rust-owned value views retain shared identity and lifetime; JSON and
Python views preserve exact values, including zero, false, empty text and a
5,000-digit integer. Import validates canonical numbers/text without evaluation.
The alias_probes and index_probes groups plus two inline scalar cases now compare
whole graph JSON. Seven of ten shared groups and two inline cases are migrated;
applications, captured families and per-root failures remain open.

49 focused Rust tests and 19 Python tests with 16 subtests pass. Regeneration drift
and whitespace checks pass. The operator requested a local commit, without push.
No parser/grammar or Taut implementation changes are part of this value slice.

## Complete existing golden-corpus migration — 2 November 2026

All ten shared resolver fixtures and ten inline cases now compare whole graph
JSON (176 root outcomes). Custom result renderers are removed; routing, identity
and causal assertions remain. Closed applications/families retain bindings and
argument packs. Equal-path specialization formals retain distinct identities.
Selected-root failures preserve diagnostics and successful siblings. A nullable
Taut RootOutcome source reference restores failed-root entry files independently
of diagnostic origins. Native graph API 2 rejects older graph binaries; parser
API and grammar remain unchanged.

53 focused Rust tests pass. The same ABI3 wheel passes 24 Python tests with 23
subtests on Python 3.11 and 3.14. Frozen snapshots, historical outcome comparison,
regeneration drift and whitespace checks pass. Full language/node-family graph
publication and older-evaluator retirement remain open; see the rewritten
ResolvedGraph-GoldenMigration.md for the admitted slice and remaining limitations.
The operator authorized committing and pushing this checkpoint.
