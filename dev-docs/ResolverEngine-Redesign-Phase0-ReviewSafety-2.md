# Resolver redesign Phase 0 exit — SAFETY-AXIS RE-VERDICT (round 2)

**Review object:** the Phase 0 deliverable after exit remediation 1. garns `c9255ad..85ef9c9` (`85ef9c915badf19d09e06470b91f2acb2270e2f7`), root `7f83a995a96ab560be0ac82610fcbeb25d989854`. The remediation patch is garns `85ef9c9`. `c8c85d7` only files the round-1 reports and RemPlan.
**Baseline:**
- **Tuple:** verified at start and end. garns `85ef9c9…`, root `7f83a99…`, `git status --short` empty both times.
- **Prior revision:** cc14917, the one I reviewed in round 1.
- **How sources were read:** in the lane, plus `git archive` of cc14917 and 85ef9c9 into my scratch directory.
- **Plan:** sha256 `cc294515924ade6a…`, unchanged.
- **My round-1 report:** as filed in `c8c85d7`, sha256 `1ceb1701…b696`, equal to what I returned.
**Date:** 2026-11-15
**Axis:** SAFETY (evidence): what this test net permits to go wrong, which is false confidence, lost obligations, wrong expectations, and gate conditions that can be met without their property. Independent, adversarial, read-only. Filed verbatim by the lane owner.

**Verdict: GO.** 0 P0, 0 P1, 0 P2, 0 P3 open. All five round-1 findings (P3-1..P3-5) are closed. All 19 ledger closures are recorded exactly as my §0.3 decided. No new finding. No architectural root cause.

---

## Prior-finding closure table

Each counterexample was re-run against 85ef9c9. The tripwire attacks were made in a scratch copy of the tree (`git archive 85ef9c9`, `CARGO_TARGET_DIR` in scratch), never in the lane.

| Round-1 finding | Disposition (RemPlan) | Re-run counterexample and result | Status |
|---|---|---|---|
| **P3-1** `shared_constructor` states `ok`, so `Text` passes | Fix: authored small-n case stating `Integer` under contract line 7, and record the lost outcome | `derivations/shared_constructor_small.json`: the same program at n = 4, `max_depth` 32768, A and B stated `Integer`, rule `contract line 7`, Independent.<br>Replayed in all three orders, cold and warm: every observation is builtin `Integer`.<br>`the_small_shared_constructor_case_rejects_the_candidate` shows a `Text` observation gives `Result(0)`.<br>The case is not among the 19 failing cases.<br>The generator doc comment and the record now call it a lost outcome. The generator itself still states `ok`, which is acceptable because the obligation now lives in the authoritative case. | **CLOSED** |
| **P3-2** Limit case provenance and the §2.8 contradiction | Record: Verdict erratum naming steps 1.3, 1.5, 4.18; `basis` marker; separate count | Verdict section "Erratum, 2026-11-15: plan §2.8, root depth charge". It states the wrong derivation and the c9255ad numbers, says the gap must be decided at step 1.3 (the `cost` entry must cite the case), 1.5 and 4.18, and that an engine following §2.8 literally fails `Edge`.<br>`cycles_limits.json` carries `"basis": "oracle (§0 default)"`.<br>Status line: "166 cases (165 independent evidence, 1 oracle-based under §0)".<br>`the_limit_case_is_marked_oracle_based` passes.<br>The case expectations are unchanged. Only `agreeing: ["recorded:cold"]` was added, consistent with my round-1 probe (Edge succeeds warm). | **CLOSED** |
| **P3-3** Order-dependent class drops passes the oracle agrees on; replay faults silently classed | Fix: per-case agreeing (order, pass) set checked by `check_case`; `E_REPLAY_*` faults stop classification unless disposed; record wording corrected | **Agreeing sets.** Re-ran `tools/od.py` over all 16 order-dependent cases with the rebuilt replay. Every committed `agreeing` set equals exactly the passes that agree. All 10 application cases and both `structured_edge` cases carry `recorded:warm`, and 6 application cases also carry `reverse:warm`. `contextual_depth…__0` is recorded cold only. `signature_sites…` 6 and 7 carry one-session cold and warm. The only recorded-warm disagreements are those three cases, and none of them claims recorded warm.<br>**Strict superset.** `check_case` now checks a superset of the round-1 passes. `Independent` is unchanged at all six pairs.<br>**Replay faults.** `classify_captured` on a fresh capture lists 155 `replay-fault` lines, all `E_REPLAY_ENVIRONMENT`, all in the 10 disposed sessions, and exits 0.<br>**Disposition attacks.** `a_replay_fault_needs_a_disposition` refuses an undisposed fault, refuses a wrong-code disposition, and refuses a reason-less line.<br>**Wording.** The record carries "Correction to step 0.3". | **CLOSED** |
| **P3-4** Vacuous oracle checks; prose-only freezes; syntactic rule check | Fix: `GARNS_REQUIRE_ORACLE=1`; non-empty and committed-count asserts; freeze hashes in ledger; probes tripwire; contract and DR range checks | **Require mode.** With `GARNS_REQUIRE_ORACLE=1` and no variables, all four oracle checks fail ("…: GARNS_REQUIRE_ORACLE=1, but … not set"). `GARNS_CASE_DIR` set to an empty directory fails both driver checks ("no cases under …").<br>**One-byte edits.** A comment byte in `oracle/src/templates/capture/render.rs` and an untracked file under `oracle/tests` each fail `frozen_trees_match_their_ledger_records`. A byte in `cases/src/order.rs` gives `fnv1a64:0f302c915df287b4` against the recorded `5157a14aa4561914` and fails. After restore the test passes.<br>**Probes tripwire.** Changing a `probes.json` expectation (`Pair[Text, Integet]`) and regenerating with `author_cases` fails `the_probe_spec_matches_the_probe_file`.<br>**Rule ids.** OW-01 with its case rule set to `DR-19` fails; so does `contract line 9999`.<br>**Residuals** below. | **CLOSED** (residuals recorded, not blocking) |
| **P3-5** Dropped decl-counter generators leave engine-caused work ungated | Record an owner item due at step 1.3 or 3.1 | Verdict "Open items added at the Phase 0 exit" names the three tests, the reason ("caused by the engine's request pattern"), that 5.2 and 5.3a do not restore them, and the due step (1.3 or 3.1). The record repeats it. | **CLOSED** |

**Residuals of P3-4.** These are bounded, mostly recorded by the lane owner, and are not findings:
- The probes tripwire checks queries and outcomes, not program text. Rewriting a probe program in `probes.json` passes the tripwire and the spec test (shown). It is caught against the oracle only when it flips a failing probe to passing. This is recorded in the record's open issues.
- `contract line N` accepts any of the contract's 322 lines, including its 45 blank lines (`contract line 2` passes). `owner ruling 2099-01-01` passes. The future-date case is recorded. Closure stays with a reviewer.
- The committed-count assert fires only when `GARNS_CASE_DIR` is the committed directory, so a subdirectory runs a subset. The documented exit command uses the full directory.
- `generators_reproduce_their_captured_sessions` still skips without `GARNS_GROWTH_CAPTURE`, even under require mode. This is recorded. I ran it with my fresh capture, and it passes.
- The freeze hash is FNV-1a, a tripwire against unrecorded change rather than tampering. Appending a new freeze record legitimately re-arms it, which is the intended P3-21 protocol.

## Ledger confirmation

- `ledger.json` at 85ef9c9 has 19 entries, OW-01..OW-19.
- Compared field by field with cc14917, each entry differs only in `state` (`proposed` → `closed`) and `closed_by` (`"ResolverEngine-Redesign-Phase0-ReviewSafety.md §0.3"`).
- Case, rule, evidence and class are unchanged, so each closure matches my §0.3 table row for row: the 16 probes under DR-13 and DR-7, OW-17 under D-25, OW-18 under DR-12, OW-19 under contract line 7.
- `findings` is empty.
- Full run: "ledger gate: 0 open or proposed".
- The 19 failing authoritative cases are exactly the 19 entries' cases (set comparison `True`).

## Changed-range analysis (cc14917..85ef9c9)

**Files changed outside the regenerated data:**
- `native/oracle/src/templates/capture/render.rs`. Permitted edit 2, renderer only: term environments now use the `Context` form, and the flattened `environment()` was removed.
- `native/cases/{RENDERING.md, src/{compare,json,lib,order}.rs, tests/*}`.
- `native/conformance/{src/*, tests/*, authoring/{cycles_limits,derivations}.json, ledger.json, cases/replay-dispositions.txt}`.
- The record, and two appended Verdict sections.
- `c8c85d7`: the two reviews and the RemPlan.

**Checks on that change set:**
- Each change maps to a RemPlan disposition: Code P2-1, Code P3-1, Code P3-2, and my P3-1..P3-5.
- Nothing changed under `native/resolver`, `syntax`, `parser`, `values`, `grammar`, `tests`, `frontend`, `ResolverEngine-Redesign-Phase0/`, or in `native/Cargo.toml` or either `Cargo.lock`. No other oracle file changed (`git diff --stat`, empty).
- The plan is unchanged.
- No AI trailer in either repository. No tag. No remote `resolver-redesign` ref.

**Regenerated captured corpus, 986 files (536 changed, 450 byte-identical).** Compared position by position between cc14917 and 85ef9c9:
- No change in `class`, `equivalent_to`, `dependent`, diagnostics (code, file, line, column, related), step kinds, query sites, receivers, documents, session parameters, provenance, `complete` or order class.
- 2,495 term renderings changed. After stripping every `environment=…` subterm, all 2,495 are equal to their old form, so the changes are environment-only.
- 45 step `EnvRef`s changed, through the terms embedded in them.
- 16 files gained `agreeing`.
- 0 kept cases render `Oversize`, so the larger renderings lost nothing to the size limit.
- **Collisions** (two byte-equal term renderings with unrelated identity): 5 at cc14917, all in `selected_application_matches_fixed_graph_json__0`; 0 at 85ef9c9. This is independent confirmation of Code P2-1.
- **Reproduction:** a fresh capture (563/0/1 with capture on and off, 1,273 files, 0 incomplete, 0 `.tmp`, 0 fault lines, tree clean), classified with the committed dispositions, is **byte-identical** to the committed `cases/captured` (`diff -r`).

**Authoritative cases, 165 → 166.**
- 162 are byte-identical.
- 3 changed in `agreeing` only (`completed_outcome_is_free`, `completed_suffix_deep_first__0`, `completed_suffix_shallow_first__1`), and every stated expectation is unchanged.
- 1 is new (`shared_constructor_small`).

**Whether any obligation was weakened:**
- None was lost or weakened.
- Order-dependent checking got stricter: a superset of passes.
- Comparisons and stated forms are unchanged.
- The bound and outcome functions in `growth.rs` changed only in the `Passes` type (recorded cold, as before).

**New architectural root cause:** none.

## 0. Evidence base

| Command | Result |
|---|---|
| `cargo build --offline --locked --bin garns_oracle_replay` [native/oracle] | rebuilt from 85ef9c9 |
| `cargo test --offline --locked` [native/oracle], capture off and then on | 563 passed, 0 failed, 1 ignored, both runs. 1,273 files, 0 incomplete, no `.tmp`, no fault lines. `git status` clean |
| `classify_captured <scratch>/capture <scratch>/classified growth-tests.txt replay-dispositions.txt` | exit 0. "independent 970, order-dependent 16, excluded 287, errors 0". 155 `E_REPLAY_ENVIRONMENT` fault lines. Output identical to the committed corpus |
| Full conformance: `GARNS_REQUIRE_ORACLE=1 GARNS_ORACLE_REPLAY=$R GARNS_CASE_DIR=$PWD/conformance/cases/captured GARNS_GROWTH_CAPTURE=<scratch>/capture cargo test --offline -p garns_cases -p garns_conformance -- --nocapture` | exit 0, no test skipped. cases 9 passed, corpus 1, rendering 3, authoritative 5, driver 7, growth 5, structure_lint 10, tripwires 2 |
| Tripwire and vacuity attacks in a scratch copy | as listed in the closure table |
| `tools/od.py` against the 16 order-dependent cases, and a direct replay of `shared_constructor_small` | as listed in the closure table |

Summary lines of the full run, quoted:
- `986 captured cases, 0 rendering collisions`
- `166 cases (165 independent evidence, 1 oracle-based under §0), 19 failed; rows 140/140 pass; probes 10/26 pass; ledger gate: 0 open or proposed`
- `sample of 113 cases, 0 classified differently`
- `986 cases (970 independent, 16 order-dependent), 0 failed`
- `102 generators, 204 cases, 6 tests dropped`
- `204 generated cases against the oracle, 0 failed`
- `structure lint: 30 files`
- `probe spec: 26 tests, 24 with check arrays`
- `native/oracle: fnv1a64:d341efa514146e22`
- `native/cases/src: fnv1a64:5157a14aa4561914`

The main-workspace suite (`garns_resolver`, `garns_values`, `garns_syntax`) was not re-run this round. Its inputs are unchanged since cc14917 (empty diff), and it gave 576/0/1 in round 1.

Phase 0 exit criteria, re-checked on 85ef9c9: all hold.
- Capture on and off agree, with 0 incomplete sessions and unchanged goldens.
- 986/986 cases reproduce in their classes, with order-dependent cases now on every agreeing pass.
- Rows 140/140.
- Probes 10/26, with the other 16 closed.
- The coverage table is unchanged and has no unexplained zero. Its stale "recorded order, cold" sentence is superseded by the record, as the record notes.
- The 113-case sample classifies identically. This is still a proxy: the real evidence is the full 986 check.
- The oracle edits are frozen and the freeze is now enforced by a tripwire.

## Problem, requirement provenance, and scope

- **Requested outcome:** the round-1 dispositions, within the accepted Phase 0 scope.
- **Authority:** RemPlan, built from the two round-1 reports. The renderer change is still permitted edit 2, made before the freeze, which the record now declares. No new external dependency.
- **Additions to the case model, judged:**
  - `OracleOrderDependent { agreeing }` and JSON `agreeing`. Necessary (P3-3) and stricter. Decoding requires `recorded:cold`.
  - `compare::replay_fault` and `undisposed`. Necessary, and they keep code comparison in the lint-exempt file.
  - The `freeze` ledger records. Necessary (P3-4).
  - The `basis` spec marker. Necessary (P3-2). It lives in the spec, not the case file: if the specs are removed at Phase 6, the marker goes with them. Low impact, because the case `cite` text carries the same note.
  - The `E` form becoming `Context`. Necessary (Code P2-1), and verified environment-only.
- **No silent contract change found.**
- **Out of scope:** Phases 1+, plan outcomes, DR outcomes.

## 1. Findings

None open. Round-1 P3-1..P3-5 are closed (closure table). No new finding.

## 2. Invariant analysis

- **Identity is now rendering-sound.** Equal renderings within a case imply related identity. This is checked by `equal_renderings_have_one_identity` over the committed corpus and was independently reproduced (5 collisions before, 0 after).
- **The order-class check is monotone.** Every check performed at cc14917 is still performed. The only additions are passes the oracle verifiably agrees on.
- **Replay faults are explicit.** A replay fault cannot be classified without a named disposition (case and code, with a reason). A disposition matching no fault is rejected.
- **Independent evidence is intact:**
  - rows unchanged;
  - probes unchanged and now tripwired on their queries and outcomes;
  - the 19 oracle-wrong cases unchanged;
  - the one oracle-based case counted apart;
  - one new independent case (`shared_constructor_small`) restoring the lost generator outcome.
- **Gates no longer pass vacuously** in require mode, and the documented exit command sets require mode. The residual skips and the program-text gap are listed in the closure table's residuals.

## 3. Risks and next action

- **Next action:** the lane owner may file this re-verdict and proceed to the Phase 0 exit verdict merge with the Code axis.
- **Carried risks (non-blocking, recorded):**
  - The `root depth charge` decision at steps 1.3, 1.5 and 4.18.
  - The `Db::metrics()` declaration-work owner item, due at step 1.3 or 3.1.
  - The new engine's adapter must resolve `Context` environments before the 10 application sessions can be checked beyond their agreeing passes.
  - The graph-level halves of the two graph-entry probes (step 5.4).
  - The probe program-text tripwire gap.
  - `coverage.md`'s superseded sentence.
  - The lint's recorded text limits.
