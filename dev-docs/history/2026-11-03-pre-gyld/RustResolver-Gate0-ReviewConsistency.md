# Rust resolver Gate 0 — CONSISTENCY-AXIS REVIEW

**Review object:** commits ad0cc73..6f7fa8e and dev-docs/RustResolver-Gate0-Checkpoint.md at 8042c21, garns member; Gate 0 checkpoint for review; 31 October 2026
**Baseline:** sources were read only from git history: `git show`, `git diff` and `git log` at ad0cc73, 6dd92bc, e3a3472, 2382018, 46c327e, 3e7dbbe, 6f7fa8e and 8042c21. A `git archive 6f7fa8e` export in the reviewer's scratch directory was also used. Rust checks ran in that export on macOS (Darwin 25.6.0) with rustc and cargo 1.96.0. The working tree was not read.
**Date:** 1 November 2026
**Axis:** Consistency. The gate document and the six commits are checked against the plan, the Phase 0 log, variadic D1 and §5.1, the depth findings and the repository rules. Independent, adversarial, read-only. The other axis runs in parallel; nothing here relies on it. Filed verbatim by the lane owner.

**Verdict: NO-GO** — 0 P0, 0 P1, 1 P2, 7 P3. I pre-commit to GO on a revision that resolves P2-1 as specified.

---

## 0. Evidence base

**Tuple.** `git rev-parse ad0cc73 6f7fa8e 8042c21` returned the same three commits at the start and at the end of the review: ad0cc73b61e7…, 6f7fa8e6c33b… and 8042c21574b4…. `git log ad0cc73..6f7fa8e` lists the six commits. `git diff --stat` reports "33 files changed, 4412 insertions(+), 379 deletions(-)". Commit 8042c21 adds only the gate document (114 lines).

**Line numbers.** The review brief cites plan lines 194-221, 223-241, 237-241 and 295-306. Those numbers match a later 330-line revision, which is out of scope. At 6f7fa8e the plan (blob 83ec368, 327 lines) has the same text at these lines:
- Phase 0: lines 191-218
- Phase 1: lines 220-238
- go/no-go: lines 234-238
- §7: lines 292-303

Every quote was checked verbatim at the 6f7fa8e lines, and this report cites those lines. Variadic D1 is at lines 57-113 and §5.1 at lines 688-703, as the brief states.

**Reproduced here:**
- `cargo test --locked -p garns_resolver -p garns_syntax` exits 0.
  - garns_resolver: 2 unit tests in `packs` and 6 integration tests in `tests/prototype.rs`, 8 in total, all pass.
  - garns_syntax: `flat_argument_lists_parse_in_linear_time` passes.
- `cargo run --release --locked -p garns_resolver --example gate0` was run twice.
  - Stack: 928 B per level for both shapes at every depth. The gate reports 1,040 B on Windows.
  - Time: chain 1.02–1.64 µs per level; peeling 1.37–4.48 µs per level.
  - Work units, chain: 8206 / 32782 / 131086 / 524302. That is 8.01 per level at 1,024 levels and 8.00 after. Growth is 3.99×, 4.00×, 4.00×.
  - Work units, peeling: 9230 / 36878 / 147470 / 589838. That is 9.01 per level, then 9.00. Growth is 4.00× at each step.
  - Both runs gave identical work counts.
  - Peeling parse time against resolution time (second run): 3.3 / 1.4, 12.2 / 6.6, 51.2 / 30.1 and 204.8 / 169.1 ms.
- `native/parser/table.json` at 6f7fa8e has 1,375 rules, 2,936 states and 2,936 per-state lexers. Its `grammar_sha256` (b4c4ef00…) equals the sha256 of `grammar.lark` at both 3e7dbbe and 6f7fa8e (same blob, 69121ae). The generator forces strict LALR (`tools/generate_native_parser.py`, `compute_lalr1_states` patched with `strict = True`).
- `tests/fixtures/candidate_carryover.json` has 198 cases, 198 distinct sources, 103 distinct origins and 16 marked `routes_disagree`.
  - The per-file split matches the Phase 0 log table exactly: 89 carried and 14 disagreeing methods, across nine files.
  - The 16 disagreeing programs break down as the log says: 5 UNSUPPORTED, 4 E_NAME, 1 missing import, and 6 programs that are true rule disagreements.
- `Cargo.lock` adds only `garns_syntax` and `garns_resolver`. No new external crate is introduced.
- Linear-depth fix, checked by code reading:
  - No table rule has a `_`-prefixed origin with a non-`_` kind. So an inlined helper's stored depth always equals the deepest of its children.
  - Tracking `deepest_child` while children are collected therefore gives the old depth for every successful parse.
  - A parse that exceeds the depth limit still ends in `Limit`.
- The 52 corpus calls are consistent with the code: `adapter.py:10` imports `analyze_resolved` at module level, so each application records `promoted`, `analysis`, `graph` and a second `analysis` entry from inside `from_documents`. 13 applications × 4 = 52.

**Not reproducible here.** Python cannot run on this host, so the following were judged from code and commit messages only:
- the unit suite passing;
- every harness figure: 1,810 calls, 2,285 calls, 52 calls, determinism, the sensitivity experiments, and 0 differences after 3e7dbbe and after 6f7fa8e;
- Lark/native parity;
- the 7 generator and safety tests;
- the 10.2 s parse time before the fix;
- all Windows timings and the 1,040 B figure;
- every handoff percentage.

Recorded evidence of 0 corpus differences exists only in the 6f7fa8e commit message. The 3e7dbbe message reports unit calls only.

**Tools used beyond git, grep, sed and wc.** `python3 -I -c` parsed JSON data in the scratch export; it never imported the reference. `awk` printed lines and `shasum` hashed the grammar. Nothing in the repository was modified.

## Problem, requirement provenance, and scope

**Requested outcome.** Phase 0 covers the R8 reference fixes, report canonicalization, harness extension, candidate-route inventory, baseline and freeze. Phase 1 covers the D1 grammar, the Cargo workspace, interners, the depth-counted thread, one prototype program shape, the measurements and the go/no-go decision. The authority is the operator's full approval (plan line 3) and the instruction to continue except for an architectural issue (gate lines 10-11).

**Prerequisites and scope-changing changes, traced to their authority:**
- **Native runtime depth tracking.** The native parser runtime was editable, and the change was shown to be necessary: flat 65,536-element lists took 10.2 s (recorded figure), and the peeling shape needs them. The change is local and has a regression test. Accepted.
- **Cargo workspace and the runtime move.** Required by plan §4, which is in the operator-approved sections 1-4. Accepted.
- **Prototype bindings in `_garns_native`.** Required by Phase 1 ("a resolved graph usable from Python"). Accepted.
- **`garns/cst.py` `reference_spine` pack_index step and the `LALR-CST-Contract.md` update.**
  - Neither is named on the brief's editable list.
  - They implement Phase 1's "add the CST roles … `pack_index`" for the R6 expression view the backends walk.
  - Without the change, `reference_spine` raises `CSTError('unexpected reference syntax child')` on any `Args...[0]`.
  - The change is additive and is disclosed in the gate's commit table. Accepted as Phase 1 work.
- **Harness `compare` change in 6f7fa8e** (tests added after the baseline are reported but not counted). Tools were editable, and the change is needed because new tests would otherwise count as differences. Accepted.
- **No new Rust dependencies.** Matches ../AGENTS.md: "Keep external dependencies reference-only".
- **Reference-only components.** Nothing under `garns/backends` or `garns/resolved_graph` changed. The report's only content change is `resolutions` (`resolver.py:836`).
- **Amendments to operator-approved text in 46c327e.** Two substantive changes were made after approval:
  - R4 gained a new diagnostic code, `E_INHERITANCE_LIMIT` (lines 108-109).
  - The Phase 0 canonicalization was rewritten (lines 195-205), adding three logs that were not in the approved list.

  The new code is supported by demonstrated necessity: R4 requires a budget diagnostic on every recursion path, and runaway inheritance hangs today (log §2 and §8). The canonicalization mechanism change is supported for `relation_checks`, because a test reads `[-1]`. The three added logs have no stated evidence. None of these amendments carries a recorded operator ratification: see P3-4.
- **The go decision's narrowing of the handoff target** has no traceable authority: see P2-1.

No unauthorized dependency or infrastructure prerequisite was found.

## 1. Findings

### [P2-1] "Decision: go" narrows the handoff target instead of stopping to re-plan

**Location:**
- RustResolver-Gate0-Checkpoint.md at 8042c21, line 88 (result cell) and line 94.
- Plan at 6f7fa8e, lines 237-238.
- `tools/probes/gate0_handoff.py`, lines 10, 49, 55 and 59.

**Violated invariant.** Plan line 237 sets the target: "a handoff that adds at most 20% to resolution time on the prototype programs". Line 238 sets the rule: "Missing a target means stopping to re-plan, not lowering the target quietly." Line 235 limits the stack and time targets to "at 65,536 levels". Line 237 has no depth limit. The probe applies the target to every shape and depth: its docstring at line 10 states the target, and line 49 runs depths 1,024 to 65,536.

**State sequence:**
1. The probe measures four depths per shape.
2. Gate line 88 reports the result as "met with the lazy handle from 4,096 levels up; at 1,024 a fixed cost of a few ms dominates". By the gate's own account, the 1,024-level programs exceed 20%. On the gate's figures, chain resolution at 1,024 levels takes about 3 ms (3.1–3.4 µs per level), so a handoff of a few ms is comparable to the resolution itself.
3. Gate line 94 states "Decision: go". No re-plan and no operator decision is recorded.

The 1,024-level numbers are not recorded, and the stated cause is not established. One candidate cause found by reading the code: CPython frees the previous depth's `copied` and `handled` results when those names are rebound at lines 55 and 59. That happens inside the next timed window. So the first peeling depth includes freeing the chain-65,536 results. This would not explain a chain-1,024 cost, because that is the first measurement.

**Impact.** The go/no-go decision, which is the purpose of Phase 1's measurements, does not follow from the plan's criteria. The choice for open decision 1 relies partly on unrecorded data. Line 99 says the lazy handle "is the cheaper option in every measurement", but the 1,024-level measurements are not shown.

**Required correction:** do one of the following.
- **(a) Re-measure and record.** Release the previous results outside the timed window, warm up each mode the same way, and use the denominator from P3-1. Record copy and handle percentages for each shape at every probe depth. If every prototype program meets ≤ 20% with the chosen handoff, state "met" without a qualifier.
- **(b) Record the miss and an operator decision.** The decision must re-plan the target, for example by stating a depth range or allowing a fixed per-call cost. "Go" is then conditional on that decision.

**Closure test.** The revised gate either:
- contains a table from which "met" can be recomputed for all eight shape/depth points, or
- cites the operator's re-plan decision.

In both cases the result cell carries no qualifier that the plan lacks.

### [P3-1] Handoff ratios divide by parse-inclusive time, while the gate's time row excludes the parse

**Location:**
- `tools/probes/gate0_handoff.py`, lines 52-53, 57 and 61.
- `native/parser/src/prototype.rs`, lines 95-97.
- `native/resolver/src/prototype.rs`, line 724: `resolve` parses before it spawns the resolution thread.
- `native/resolver/examples/gate0.rs`, lines 42-48.
- Gate lines 86, 88 and 90-91.

**Violated invariant.** "Resolution time" should mean one thing within the go/no-go table, and it should match plan line 237. It does not:
- The per-level time row comes from the example, which subtracts the parse time.
- The probe's `resolve_ms` is timed around `resolve()`, so it includes the parse and the thread start.
- The gate itself states peeling resolution "excluding the 0.32 s parse".

**Reproduction.** Take the gate's Windows figures: 0.32 s parse and 0.42 s resolution. The probe's peeling denominator is then about 1.76 times the resolution time alone. The reported "+3%" (handle) and "copy +9%" become about 5% and about 16% of resolution. On this host the factor at 4,096 levels is about 2.8: (12.2 + 6.6) / 6.6.

**Impact.** The peeling handoff percentages understate the handoff as the plan defines it. The margins, and the "from 4,096 levels up" threshold, are computed on a different basis from the plan's. The chain shape is unaffected, because its parse takes about 0.1 ms.

**Required correction.** Report parse time and resolution time separately from `prototype_resolve`, or subtract a parse-only timing. Compute the ratio against resolution time alone, and state the denominator in the gate.

**Closure test.** The probe prints `parse_ms`, `resolve_ms` and the handoff percentage for each row. The gate's peeling figures are recomputed from that output.

### [P3-2] The D1 acceptance tests cover only part of §5.1, while the gate claims every form

**Location:**
- `tests/test_pack_syntax.py`, lines 12-45 (3e7dbbe).
- Gate lines 11-12 and 43-45.
- Variadic plan at 6f7fa8e, lines 690-703.
- Plan R7, lines 136-137.

**Violated invariant.** R7 requires each rule to be implemented "as the corresponding area is built, with its acceptance tests". The gate claims: "Every new form parses with the expected CST role, every forbidden form is rejected, and the native parser matches Lark on all of them".

**Cases from §5.1 that are missing from `ACCEPTED` and `REJECTED`:**

| §5.1 line | Missing case | What the test has instead |
|---|---|---|
| 693 | Spaced pack formal `... Args` | Every pack formal in the file is unspaced |
| 694 | `Args...[0]` inside a bracket argument list | Only `alias A = Args...[0]` and the `evaluate(...)` form |
| 695 | `Box[Args]...[0]` | Only the expansion `F[Box[Args]...]` |
| 696 | `C[N > 0]` inside an expansion pattern | — |
| 697 | `M.enabled` next to `Args...` | — |
| 699-700 | `...` in a record body (must be rejected) | — |
| 701-702 | A primary header with a pack not last, or two packs, accepted by the grammar | — |

The gate's list of controlling documents (lines 11-12) cites variadic sections 2, 3, 7 and 8 but not §5. That omission is how the gap went unnoticed.

**Impact.** Neither the grammar nor Lark/native parity has any evidence for these forms, at the very gate that claims them. A lexing difference between the `...[` and `...` terminals, for example in `F[Box[Args]...[0]]`, would go unnoticed until Phase 3.

**Required correction.**
- Add every missing §5.1 grammar case, with expected roles for accepted forms. Reject the record-body form. Show that the grammar accepts `...A, type T` and `...A, ...B` in a primary header.
- Make sure the native parity test actually runs in the gate environment, and record that it ran. It is currently `skipUnless(native_available())` (line 85), so it can skip silently.

**Closure test.** There is one `ACCEPTED` or `REJECTED` entry for each §5.1 grammar bullet. The native parity test runs (it is not skipped) and every subtest passes.

### [P3-3] The candidate-route inventory omits the plan's "internals" class and part of the planned set

**Location:**
- RustResolver-Phase0-Log.md at 46c327e, lines 104-133.
- Plan lines 21-24 (decision 3), 89-90 (R3), 210-215 (inventory bullet) and 273 (Phase 7).

**Violated invariant.** The plan says: "Inventory the 202 test methods in the 15 test files … Classify each as" covered (retire), language behavior only checked through the candidate route (rewrite), or "candidate-route internals: retire". The log does something narrower:
- It classifies only the 180 methods that ran programs through the candidate collector, across 16 files.
- It uses the classes Covered, Carried over and Routes disagree. There is no internals class.
- It never reconciles its figures with the plan's 202 methods in 15 files.

**State at 2382018:**
- `tests/test_module_structures.py` has 13 methods (docstring: "Candidate data model invariants"). It imports `module_structures`.
- `tests/test_instantiation_context.py` has 7 methods (docstring: "Candidate result accounting"). It imports `instantiation_context`.
- Decision 3 retires both of those modules. Neither file appears anywhere in the inventory.
- `tests/test_module_freezing.py` has 6 methods. Only `test_collector_freezes_after_all_forward_declarations_are_present` is inventoried; it is the fixture's only origin from that file.

**Impact.** R3's exception list ("retired candidate-route tests (Phase 0 inventory)") and Phase 7 ("Tests updated per the Phase 0 inventory") are missing at least 25 methods. Those methods will fail at import once the modules are removed. Retiring them would then be unlisted: either an R3 parity failure or an unauthorized deletion at Gate C.

**Required correction.** Extend the inventory to every test method that imports or runs a candidate-route module named in decision 3. Add the internals class (retire). Reconcile the counts with the plan's 202 methods in 15 files.

**Closure test.** A listing of file, method and class covering every such test method, with totals that reconcile to the plan's figures.

### [P3-4] Post-approval plan amendments are unmarked, and §8 still states the superseded canonicalization

**Location:**
- The diff of RustResolver-ImplementationPlan-DRAFT.md in 46c327e: status line 3, R4 lines 108-109, Phase 0 lines 195-205, and §9 item 6 (lines 325-327).
- Plan §8, lines 308-311, which 46c327e left unchanged.
- Gate line 22, which describes 46c327e only as "Phase 0 log; plan approval recorded".

**Violated invariant.**
- Plan line 303: "The operator approves sections 1–4 before Phase 0 starts."
- Only traceable operator decisions are protected.
- The controlling plan must be internally consistent.

**State sequence:**
1. ad0cc73 (13:19): the plan is a draft that authorizes no implementation.
2. The operator approves the plan.
3. 6dd92bc (13:39): Phase 0 starts.
4. e3a3472 (14:22): canonicalization is done in the harness instead of in the report.
5. 46c327e (14:55):
   - changes the status to "approved by the operator in full";
   - adds `E_INHERITANCE_LIMIT` to R4, which is in section 3;
   - rewrites the Phase 0 canonicalization so that logs keep their order in the report and the harness compares them as sets, adding `selection_trace`, `template_applications` and `candidate_rejections` to the five approved logs;
   - adds open decision 6.
6. §8 lines 309-311 still say the logs are "deduplicated and ordered by content … It is made in Python before the baseline". That is now false: only `resolutions` changed in the report (log lines 62-64).

**Impact:**
- The controlling plan gives two incompatible rules for the report format that Phase 6 must reproduce. Following §8 would deduplicate and sort the Rust report, which breaks tests that read `relation_checks[-1]` (log lines 58-59).
- The R3 parity measure was relaxed for three logs with no stated evidence and no operator ratification, under a status line that attributes the whole text to the operator.
- The gate's object table does not disclose that 46c327e amended the plan.

**Required correction.**
- Amend §8 to match the Phase 0 rule.
- Mark each 46c327e change as a lane amendment, with its justification and either the operator's ratification or "pending ratification": the R4 code, the canonicalization including the three added logs, and open decision 6.
- Correct gate line 22.

**Closure test.** The plan states the canonicalization once. The status block lists the post-approval amendments with their provenance.

### [P3-5] The R8 depth-2 fix's test covers one of two changed guards and one of two recorded forms

**Location:**
- Commit 6dd92bc: `garns/frontend/representations.py` lines 75-80 (the `domain` guard), `templates.py` lines 354-360 (the `canonical` guard), and `tests/test_specialization.py` lines 101-119.
- Phase 0 log lines 9-25.
- ResolverDepthAndPerformance-Plan-DRAFT.md §1.1, line 38.
- Plan R8, line 139.

**Violated invariant.** R8 requires "Correctness fixes, each with tests". Log line 16 says "Both guards use instance identity", but the evidence covers only one of them.

**State:**
- The new test exercises only `templates.canonical`, through constraint checks on `Need[type V:Integer]`.
- `representations.domain` is reached only from `check_mapping` (lines 155-156), and no test sends a declared-type chain through it.
- The log says no existing program recursed through declared types beyond depth 1, so the harness cannot see the `domain` change either.
- Findings §1.1 records two failing forms: "`type T = C[N-1].T`, field `C[N-1].Row`". The test covers only the declared-type form.

**Impact.** The reference's new representation-domain behavior is untested and absent from the baseline. That behavior is: follow instance chains for up to 32 steps, then raise `E_REPRESENTATION_DOMAIN`. So the parity oracle for it is unverified. The fix for the field form is inferred, not shown.

**Required correction.** Add tests for both:
- `domain` over an instance-recursive declared numeric type: depth 2 or more is accepted, and a true repeat still gives `E_REPRESENTATION_DOMAIN`;
- a field typed `C[N-1].Row` at depth 2 or more.

Alternatively, record why they are unaffected.

**Closure test.** Both tests fail on ad0cc73 (or the log shows why they cannot) and pass from 6dd92bc.

### [P3-6] The recorded freeze excludes the Phase 1 grammar change and omits its interim effect on the Python frontend

**Location:**
- Phase 0 log, lines 182-183.
- Plan line 218 (freeze), lines 221-226 (Phase 1 grammar steps) and §9 item 4 (lines 321-322).
- Commit 3e7dbbe: `garns/grammar.lark` and `garns/cst.py`.
- FRONTEND_STRUCTURE.md, lines 3 and 105.
- `garns/frontend/resolver.py`, line 197 at 6f7fa8e.

**Violated invariant.** The freeze record is the coordination contract for other lanes (open decision 4). FRONTEND_STRUCTURE.md defines the frontend to include syntax: "The supported frontend includes syntax…", and line 105 lists `grammar.lark`. The log limits changes after e3a3472 to "the Phase 0 items above and to fixes needed for the reference". Yet 3e7dbbe adds new syntax to `grammar.lark` and a new step kind to `cst.py`.

**State:**
- After 3e7dbbe the shared grammar accepts `module Pairs[...Args]`.
- The frozen resolver collects formals with `children(formals, 'template_parameter')` (resolver.py:197), and `children` filters by node kind (model.py:8-10). So a `pack_parameter` is not collected.
- No frontend module names a pack node kind; grep finds only `cst.py:149-154`.
- By code reading, the pack formal therefore produces no diagnostic of its own.

**Impact.**
- An auditor reading the freeze record would find 3e7dbbe in breach of it.
- Lanes that build on the Python frontend are told nothing changed after e3a3472, when the grammar and the CST view did change.
- Until Phase 7, `python -m garns check` silently misreads pack programs.

**Required correction.** Restate the freeze to include the plan's Phase 1 grammar and CST exception. Record the Python frontend's interim behavior on pack syntax under open decision 4. Making the frontend reject pack syntax would be a separate reference change that needs its own authorization.

**Closure test.** Log §7 and the gate name both the exception and the interim behavior, and open decision 4 refers to them.

### [P3-7] The parser linearity guard is weaker than the R2 contract it cites

**Location:**
- `native/syntax/tests/linear.rs`, lines 1, 4-5 and 31.
- Gate line 60.
- Plan R2, lines 79-82.

**Violated invariant.** R2 says: "Work counters are the primary check", a linear dimension may grow at most 4.5× for 4× the size, and "Wall clock is a coarse backstop: at most 6× for 4× the size." The test cites R1 and R2 but uses only wall-clock time, with the bound `ratio < 8.0`.

**Reproduction.** Line 31 asserts `ratio < 8.0`. Because 4^1.5 = 8, any growth just under n^1.5 per 4× passes. R2's 6× bound rejects growth faster than about n^1.29.

**Impact.** The test the gate cites as guarding the removed quadratic cost accepts super-linear regressions that R2 rejects. No deterministic counter backs it. The existing `Stats` counters (tokens, reductions, tree nodes) stayed linear even under the old bug, so they cannot catch this class of regression.

**Required correction.** Bound the wall-clock ratio at 6×, as R2 requires. Add a counter of children visited in `reduce` and assert growth of at most 4.5× per 4×. Alternatively, record a justified deviation.

**Closure test.** With the old rescan reintroduced, the counter assertion fails deterministically. At 6f7fa8e it passes.

## 2. Invariant analysis

**Claims in the gate document:**

| Claim (gate line) | Evidence | Result |
|---|---|---|
| R8 depth-2 fix (32) | `canonical`/`domain` in 6dd92bc; test lines 101-119 | Holds for `canonical`; see P3-5 |
| Inheritance by instance identity is a listed Rust-only difference (33) | Log §2 table; plan's "the same way" means "otherwise record the exact expected difference" | Consistent |
| Harness records promoted reports, analyzer reports, graph walks and the corpus; deterministic and sensitive (34-35) | `report_harness.py` lines 368-373 and 473-491 | Code consistent. Not reproduced. Sensitivity was demonstrated on the candidate and graph routes only (log lines 98-100); for promoted and analysis it follows from per-field hashing in `fingerprint` |
| 198 programs pinned (36-37) | Fixture count; the test asserts 198 | Holds |
| Baseline of 2,285 unit calls and 52 corpus calls, two identical recordings (38-39) | Log §6; 52 = 13 × 4 | Consistent; not reproduced |
| Strict LALR, zero conflicts, 1,375 rules and 2,936 states (43) | Table counts, hash match, strict generator | Holds |
| D1 grammar text | `grammar.lark` lines 153, 162, 164, 211, 788-789 against D1 lines 67-78 | Verbatim match |
| `module C[module Maker[]]` is still an error | `test_parser.py:59` unchanged; `test_pack_syntax.py:41` | Holds |
| Roles, rejections and parity (43-45) | `test_pack_syntax.py` | Partial; see P3-2 |
| 0 differences after the grammar change and the native rebuild (45-47) | Commit messages only | Traceable for the final state only |
| Workspace crates (49-53) | Manifests | Holds. The binding crate is `garns-native-parser`; plan §4 line 153 names it `garns_python`. This naming difference is not recorded |
| Generator and safety tests (7) (55) | 3 + 4 test methods | Count consistent; not reproduced |
| Quadratic parse cost removed (57-61) | `reduce`; `linear.rs` passes; depth equivalence | Holds; see P3-7 |
| Prototype features (63-67) | `prototype.rs` | Holds within its stated limits |
| Data model (69-71) | `intern.rs`, `packs.rs`, member memo, `resolve()` | Holds. "Suffix hashes" are prefix hashes (`packs.rs` lines 9-10 and 19) |
| Eight Rust tests (71-76) | 2 + 6 pass | Holds |
| Stack ≤ 8 KB, time ≤ 20 µs, linear counters (85-87) | Reproduced | Hold. "8.00 per level at every depth; 4.00×" rounds the 1,024-level point, which is 8.01 per level and 3.99× |
| Handoff ≤ 20% (88) and "Decision: go" (94) | Probe code | See P2-1 and P3-1 |
| Decision 1: lazy handoff (98-100) | Plan lines 183-185 and §9.1 | The form is consistent; the evidence is covered by P2-1 |
| Decision 2: no new dependencies (101-104) | `Cargo.lock`; `intern.rs` | No new dependencies holds. "Lookup uses … a fixed-key hasher" is false for `resolver/src/cst.rs` lines 3 and 10, which use the default random-seeded `HashMap` (RandomState). It is used for lookups only, with no effect on output, but it conflicts with R5's literal "No randomness anywhere". One-line fix |
| Decision 3: thread sizing (105-107) | `prototype.rs` lines 719-720 and 729 | Holds. The "1.3 KB" upper figure has no source; the gate's table shows 1,040 B |
| Items open before later phases (111-114) | Plan §9.6 | Consistent |

**Plan bullets:**
- Phase 0: the fix is done (P3-5); inheritance is handled per the plan's wording; canonicalization was done differently and recorded, but its authority is incomplete (P3-4); the harness is done; the inventory is incomplete (P3-3); the baseline is at 2382018, and its recordings are rightly not committed, as ../AGENTS.md forbids committing generated output; the freeze is recorded, but its boundary is inconsistent with Phase 1 (P3-6).
- Phase 1: grammar, table, roles and the `Maker[]` error check out; the workspace, interners and depth-counted thread exist; one shape runs end to end; the measurements are taken (P3-1); the go/no-go fails (P2-1).

**Phase 0 log consistency.** The numbers agree:
- 180 = 77 + 89 + 14;
- 198 programs;
- 16 = 10 + 6;
- 783 unit tests;
- 52 corpus calls.

Two lines are inaccurate:
- Lines 18-19 say "as for alias chains". Alias chains past 32 steps give `E_ALIAS_LIMIT`; declared-type chains past 32 steps return unresolved, with no limit diagnostic.
- Lines 88-89 say hash IDs are "renumbered by first appearance". Inside the eight order-free logs, renumbering restarts for each entry (see §3).

**Repository rules.**
- No new external dependency.
- Rust's language rules already enforce braced control flow.
- `#[cfg(test)]` is used only on an enclosing `mod tests` (`packs.rs:143`).

**Prototype-only note (another axis).** The bindings' `summary()` scans every term for each creation (`native/parser/src/prototype.rs:41`). That is O(creations × terms), a latent R1 issue. It is harmless on the single-creation programs that were measured.

## 3. Risks and next action

**Limitations (not findings):**
- **Order-free comparison collapses some entries.** `_order_free` (`report_harness.py` lines 164-167) builds a fresh `Canonical()` for each entry, so hash IDs and UUIDs are renumbered from zero in every entry. Entries in the eight order-free logs that differ only in such IDs collapse into one. Whether any of those logs carries such IDs could not be checked, because Python cannot run here. Suggested remedies:
  - share one `Canonical` across a whole report, or
  - check each recording for `sha#` or `uuid#` inside order-free entries.
- **Graph walks are truncated at 50,000 views** (`VIEW_LIMIT`, lines 195 and 244-245). The log does not say whether any baseline walk was truncated. Beyond the limit, parity is unchecked.
- **Native parity can silently not run.** The parity test uses `skipUnless`. In auto mode the parser falls back to Lark on a fingerprint mismatch (`native_parser.py:64`; `parser.py:121-123`). So "matches Lark" and "0 differences after the native rebuild" cannot be told apart from a skipped or fallen-back run in the recorded evidence.
- **`resolutions` counts distinct `(file, symbol name)` pairs** (`resolver.py:436`), not distinct references as worded. The Rust resolver must reproduce exactly the set of names Python looks up.

**Out of scope, recorded for the operator.** All seven commits (6dd92bc … 8042c21) carry a `Co-Authored-By: Claude …` trailer. That contradicts the operator's standing commit-message rule. History cannot change without a rewrite, so the remedy is prospective: check the attribution setting in the environment that made these commits.

**Next action.** Revise the gate per P2-1: either re-measure per P3-1 or obtain the operator's re-plan decision. GO is pre-committed on that revision. P3-2 to P3-7 should be fixed in the same revision or recorded as tracked items before Gate A. P3-3 and P3-4 must be closed no later than Phase 7 / Gate C, because R3 depends on them.
