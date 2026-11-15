# Resolver redesign Phase 0 exit — CODE-AXIS RE-VERDICT (round 2)

**Review object:** Phase 0 deliverable after exit remediation 1, garns c9255ad..85ef9c9 (change since round 1: cc14917..85ef9c9), root 7f83a99.
**Baseline:** lane `/Volumes/projects/limbo/garns-wz-resolver-redesign`. garns HEAD `85ef9c915badf19d09e06470b91f2acb2270e2f7`, root HEAD `7f83a995a96ab560be0ac82610fcbeb25d989854`. I read the code with `git diff cc14917 85ef9c9` and from the working tree. The cc14917 case corpus was extracted with `git archive` into the reviewer scratch directory for the structural comparison. Scratch output is under `.../scratchpad/review-p0-code/r2/`.
**Date:** 2026-11-15
**Axis:** CODE: architecture, interfaces, call graphs and how compatibility actually works in the Phase 0 harness. Independent, adversarial, read-only. Filed verbatim by the lane owner.

**Tuple check.** Both HEADs were the same at the start and the end. At the end, `git -C <lane>/garns status --short` showed one untracked file, `dev-docs/ResolverEngine-Redesign-Phase0-ReviewSafety-2.md`, which was absent at the start. I did not open it, because review is peer-blind. It is outside `native/`, so nothing I built, hashed or ran reads it. I take it to be the lane owner filing the parallel review, and I judge it immaterial to this object. My verdict is conditional on the lane owner confirming that this is so.

**Verdict: GO** — 0 P0, 0 P1, 0 P2, 1 P3 (new, not architectural, existing since step 0.5). All three round-1 findings are closed. This honours the round-1 pre-commit to GO on a revision that resolves P2-1.

---

## Prior-finding closure table

| Round-1 id | Disposition (RemPlan) | Original counterexample re-run on 85ef9c9 | Status |
|---|---|---|---|
| **P2-1**: renderings dropped an environment's owner and instance | Fix, option (a) | **Case** `application_graph/selected_application_matches_fixed_graph_json__0`, positions 9 and 10 (class 8) against 13 and 14 (class 10). Renderings are now unequal (1610 against 1611 bytes; `9==13 False`). Positions 11 (class 9) and 15 (class 11) are also apart.<br>**`scripts/corpus.py`** on the regenerated corpus: `render collisions: 0`. At cc14917 it found 2 collision groups (5 pairs).<br>**New `cases/tests/corpus.rs`**: `986 captured cases, 0 rendering collisions`. It asserts a non-empty load.<br>**Renderer** (`render.rs`): every term-embedded environment (`Bound`, `Family`, `FamilyView`, the three sited pending forms, `Instance.environment`) now uses `context()`. That form renders owner, instance, the layer's own bindings and parent, which are exactly the interning key of `Environment` (`model.rs:180-185`). | **Closed** |
| **P3-1**: lint comparison rule evaded by `assert_eq!`, `.eq`, a named const and a multi-line `matches!`; also `unreachable!` spacing and braces, `.addr()`, atomics | Fix | `lintprobe` re-run with the new `lint_file` copied verbatim:<br>• `assert_eq!(d.code, "E_…")`, `d.code.eq("E_X")`, a multi-line `matches!`, `"E_X" == d.code`, `assert!(… == …)` and `assert_eq!{…}` each fire both rules;<br>• the const or let-bound name fires the literal rule;<br>• `unreachable! (`, `unreachable!{}`, `.addr()` and `static AtomicUsize` all fire;<br>• `cases/src/compare.rs` stays exempt.<br>The tree passes: `structure lint: 30 files`. | **Closed.** Residual forms are under new P3-1 below and in the record's "Known lint limits". |
| **P3-2**: oracle checks passed vacuously on an empty case directory | Fix | With `GARNS_CASE_DIR` set to an empty directory, both driver tests **fail** with `no cases under …`. Under `GARNS_REQUIRE_ORACLE=1` with no variables, all four oracle checks **fail** (`…: GARNS_REQUIRE_ORACLE=1, but GARNS_ORACLE_REPLAY and GARNS_CASE_DIR are not set`). Without `GARNS_REQUIRE_ORACLE`, they skip with a notice. Pointed at the committed directory, the driver asserts (986, 970, 16). Authoritative asserts 166 cases and growth asserts 204. | **Closed** |
| §3 risk: replay faults classed as oracle order dependence (non-blocking in round 1) | Fix (Safety P3-3) | See "Changed-range analysis", classification. | Resolved |

## Changed-range analysis (cc14917..85ef9c9)

**Inventory.** 571 files changed:
- 536 captured case files, plus 3 changed and 1 new authoritative case files;
- `replay-dispositions.txt`, `ledger.json`, and two spec files;
- `native/cases/{RENDERING.md, src/{compare,json,lib,order}.rs, tests/{cases,corpus,rendering}.rs}`;
- `native/conformance/{src/{authoring,classify,growth,growth/sources,ledger,lib,oracle}.rs, src/bin/classify_captured.rs, tests/{authoritative,driver,growth,structure_lint,tripwires}.rs}`;
- one oracle file, `src/templates/capture/render.rs`;
- dev-docs: the Record, the RemPlan, the two filed round-1 reviews, and the Verdict (two added sections).

`git diff --stat cc14917 85ef9c9 -- native/resolver native/syntax native/parser native/values garns tests native/Cargo.toml native/Cargo.lock native/oracle/Cargo.toml native/oracle/Cargo.lock` is **empty**. Every change maps to a RemPlan disposition. I found nothing outside them. **No new architectural root cause.**

**Renderer change and oracle behaviour.**
- The only oracle edit is in `render.rs` (permitted edit 2, +8 −23). It swaps `environment()` for the existing `context()` at seven call sites and deletes `environment()` along with its `HashSet` import. It adds no interning and moves no counters.
- **Capture on:** 563 passed, 0 failed, 1 ignored. 1,273 files, 0 incomplete, 0 `.tmp`, 0 `garns capture:` lines. The garns tree is unchanged afterwards, so the goldens and `tests/data` are unchanged.
- **Capture off:** 563 passed, 0 failed, 1 ignored.
- **Main workspace:** 576 passed, 0 failed, 1 ignored.

**Regenerated captured cases change only in renderings and `agreeing`.**
- **Reproducibility:** `classify_captured` on my own fresh capture, with the committed dispositions file, gives `independent 970, order-dependent 16, excluded 287, errors 0`. `diff -r` against the committed `cases/captured` is **empty** (0 bytes).
- **`scripts/structdiff.py`** compared cc14917 with 85ef9c9 over 986 files.
  - It blanks term texts and EnvRef texts and drops `agreeing`. After that: **0 structural differences**. Classes, `equivalent_to`, `dependent`, diagnostics (code, file, line, column, related, message), queries, receivers, `SetParam` steps, documents, session parameters, provenance and order class names are all identical.
  - The only new key is `agreeing`.
  - 2,495 term renderings changed and 45 EnvRefs changed. **Every changed term contained the old `Env(` form**, and none still does.
- **`agreeing` sets match the record:**
  - application graph: 4 cases `recorded:{cold,warm}`, 6 cases add `reverse:warm`;
  - `structured_edge…` sessions 0 and 1: `recorded:{cold,warm}`;
  - `contextual_depth…` session 1: `recorded:{cold,warm}` plus `reverse:warm`; session 0: `recorded:cold` only;
  - `signature_sites…` sessions 6 and 7: `recorded:cold` plus `one_session_per_query:{cold,warm}`.

**Authoritative expectations are unchanged.**
- `author_cases` into scratch, then `diff -r` against the committed set: **identical**.
- Against cc14917, structdiff shows 165 common files with 0 structural differences, 0 term changes, and 3 files gaining `agreeing` only.
- The one new case, `derivations/shared_constructor_small`, is the Safety P3-1 disposition, stated `Integer`/`Integer` under contract line 7. It passes against the oracle: the 19 failing cases are exactly OW-01..19.

**Classification soundness: can a replay fault become agreement?** I found no way.
- `classify_case` refuses any case whose recorded-order cold run does not reproduce.
- It refuses any `E_REPLAY_*` observation unless a disposition names the case and that code. The binary also errors on a disposition that matches no fault.
- A fault observation can never equal an expected observation, because no capture, authoring spec or case file contains `E_REPLAY` (grep over `authoring`, `cases/authoritative` and `cases/captured`: none). The faulted pass therefore disagrees and stays out of `agreeing`.
- `Passes::ALL` is required for `Independent`, so a disposed case can never be classified `Independent`.
- `json::passes_from_json` rejects an `agreeing` set without `recorded:cold`.
- `check_case` checks every agreeing pass and always recorded cold. It is strictly stronger than round 1.
- My capture produced 155 replay faults, all `E_REPLAY_ENVIRONMENT`, all in the 10 disposed sessions.

**`GARNS_REQUIRE_ORACLE` and vacuity.**
- `oracle_inputs` skips only when a variable is missing, and panics under `=1`. An empty value is a failed spawn, not a skip.
- A subdirectory of the corpus passes without the count assertion. That is by design: the load is non-empty and every loaded case is checked.
- `generators_reproduce_their_captured_sessions` still skips without `GARNS_GROWTH_CAPTURE`. This is recorded, and it is not an oracle check.

**Freeze tripwire.**
- `tests/tripwires.rs` recomputes FNV-1a 64 over `native/oracle` (excluding the root `target/` and `.DS_Store`) and over `native/cases/src`. The values `fnv1a64:d341efa514146e22` and `fnv1a64:5157a14aa4561914` equal the latest ledger records.
- It hashes the working tree, so an untracked file under `native/oracle` would also trip it. That is safe: it errs toward failing.
- Observation, not a finding: `native/cases/Cargo.toml` is outside the hashed scope, as the disposition defines it. A feature-only change to garns_cases' serde_json dependency would reach the oracle build without tripping the hash. A dependency addition would still change `native/oracle/Cargo.lock`, which is hashed and `--locked`.

**Probes tripwire and rule check.** I read both and found them sound for what they claim. The limits are recorded: queries and outcomes are compared, not program text, and future owner-ruling dates are accepted. These belong mainly to the Safety axis.

## 0. Evidence base

**Full conformance command**, from `native/`, with `GARNS_REQUIRE_ORACLE=1 GARNS_ORACLE_REPLAY=$PWD/oracle/target/debug/garns_oracle_replay GARNS_CASE_DIR=$PWD/conformance/cases/captured GARNS_GROWTH_CAPTURE=<my r2 capture>`, `cargo test --offline -p garns_cases -p garns_conformance -- --nocapture`. Exit 0, nothing skipped. Summary lines:
- `986 captured cases, 0 rendering collisions`
- `166 cases (165 independent evidence, 1 oracle-based under §0), 19 failed; rows 140/140 pass; probes 10/26 pass; ledger gate: 0 open or proposed`
- `sample of 113 cases, 0 classified differently`
- `986 cases (970 independent, 16 order-dependent), 0 failed`
- `102 generators, 204 cases, 6 tests dropped`
- `204 generated cases against the oracle, 0 failed` (generator fidelity against my own capture: passed)
- `structure lint: 30 files`; size: `cases 1439 800 +79%` (conformance 3,124 against 2,000; both inside the stop rule, reported only)
- `probe spec: 26 tests, 24 with check arrays`
- `native/oracle: fnv1a64:d341efa514146e22`
- `native/cases/src: fnv1a64:5157a14aa4561914`

Test binaries: cases 9, corpus 1, rendering 3; authoritative 5, driver 7, growth 5, structure_lint 10, tripwires 2. All `ok`.

**Other runs:** the capture-on, capture-off, main-workspace, `classify_captured`, `author_cases`, empty-directory and `GARNS_REQUIRE_ORACLE` runs, with the results given above.

## Problem, requirement provenance, and scope

- **Requested outcome:** resolve the round-1 findings of both axes before the oracle's permitted edits freeze (RemPlan "Process"), within the Phase 0 scope. The renderer is permitted edit 2, so P2-1's fix is authorised. The freeze now takes effect at the remediation record and is enforced by the tripwire.
- **Necessity:** each change traces to a disposition row:
  - Code P2-1, P3-1 and P3-2;
  - Safety P3-1 to P3-5;
  - the OW-01..19 closures.

  None widens scope. The reference-only paths and the locks are unchanged. There is no new dependency (still std plus serde_json). No AI trailer was observed on commit 85ef9c9.
- **Additions to the case model, judged:**
  - `OracleOrderDependent { agreeing }` with the JSON `agreeing` field: a contract change, but a necessary one. It is the Safety P3-3 remedy, it is strictly stronger, and it is recorded under the P3-21 protocol.
  - `compare::{replay_fault, undisposed}`: harmless. They sit in the lint-exempt file.
  - `basis` marker: spec-only and harmless.
- **One residual documentation inconsistency:** `coverage.md` still says order-dependent cases are checked "in recorded order, cold". The record explicitly supersedes it and keeps it out of this remediation's scope. That is acceptable, and I do not file it.

## 1. Findings

### P3-1 (new, not architectural; existing since step 0.5) — a `match` on a code or message expression with `E_` arms is not a comparison to the lint

- **Location:** `native/conformance/tests/structure_lint.rs`, the comparison rules (`compared`, `literal_rule`, `code_rules`). The step 0.5 record's choice says "Match arms on `E_` strings are allowed".
- **Violated invariant:** §3.10 "No code or message comparison". Its detection names `matches!`, and a `match` scrutinising `.code` with `E_…` arms is the same pattern-match comparison without the macro.
- **Reproduction:** the r2 `lintprobe`, which is the new `lint_file` copied verbatim:
  - `match d.code.as_str() { "E_X" => true, _ => false }` gives `[]`;
  - also `[]`: `["E_X"].contains(&d.code.as_str())` and `std::cmp::PartialEq::eq(&d.code, "E_X")`;
  - also `[]`: `d.code.starts_with("E_X")`, which is recorded as a known limit.
- **Impact:** engine code that dispatches on diagnostic codes, the code-steered behaviour the rule exists to prevent, passes the lint in its most natural Rust form. The rule is bounded and the evasion has to be deliberate, so this does not block.
- **Required correction:** on blanked text, flag a `match` whose scrutinee expression, up to its `{`, contains a `.code` or `.message` operand. Optionally flag a slice `.contains(` whose argument is a `.code`/`.message` operand. Otherwise add the `match`, `[..].contains` and fully qualified `PartialEq::eq` forms to the record's "Known lint limits". Code that maps codes to messages for emission, which does not scrutinise a field, is unaffected.
- **Closure test:** negative cases in `comparisons_through_macros_methods_names_and_spans_fire` for `match x.code.as_str() { "E_…" => … }`, plus a positive case showing that a `match` on a non-code value with `E_` arms is still allowed if that is the intent.

## 2. Invariant analysis

- **Rendering injectivity on environments.** Every interning field of `Environment` is now rendered, layer by layer. The capture-time check (`find_environment` must find the original) held for all 1,273 sessions, with 0 incomplete. The 45 changed EnvRefs are exactly those whose `Instance` embedded the old `E`.
  - Residual: rendering still treats two `Oversize` results as equal. There are 0 among kept cases; per the record, 12 excluded growth sessions render it. There is no consequence for any compared case.
- **Oracle fidelity.** Hook purity, `Drop` behaviour and inertness with capture off are unchanged since round 1. The renderer still only reads, and the capture-on and capture-off counts are identical. The freeze is now executable: `frozen_trees_match_their_ledger_records`.
- **Order classes.** `agreement` is computed per (order, pass) with the same `compare`, and `classify` is `Independent` exactly when all six agree. The fixed-sample check now compares the full class, including `agreeing`: `0 classified differently`.
  - Residual: dispositions are per case and code, not per pass. If a future reclassification of a disposed case faulted in another pass too, that pass would silently leave `agreeing`, visible only as a case-file diff. The oracle is frozen, so its faults are deterministic.
- **Runner.** No path turns an engine error, crash or replay fault into a pass. An empty load fails, and missing inputs fail under `GARNS_REQUIRE_ORACLE=1`.
- **Code quality.** Files stay at or under 800 lines and functions under 120 (the lint passes on itself and the tree). No `cfg` attributes were added and no panic paths outside tests. Crate sizes are 1,439 and 3,124 lines, within the §3.9 stop rule and reported only.

## 3. Risks and next action

- **Next action:** take P3-1 into a later lint change, or record it as a known limit. It does not block the Phase 0 exit.
- **Lane owner:** please confirm that the untracked `dev-docs/ResolverEngine-Redesign-Phase0-ReviewSafety-2.md` is the parallel review being filed.
- **Carried and still open:**
  - The raw alias-wrapped result against a possible "representation only" normalisation, due by step 1.5.
  - Pack metrics beyond `node_visits` at the Phase 3 gate.
  - The new engine's adapter must resolve `Context` environments before the 10 application sessions can be checked beyond their agreeing passes.
  - `native/cases/Cargo.toml` is outside the freeze tripwire's hash. Consider adding it when the tripwire is next touched.
