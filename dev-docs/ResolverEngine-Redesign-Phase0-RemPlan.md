# Resolver redesign Phase 0 exit: remediation plan, round 1

**Object:** the Phase 0 deliverable, garns `c9255ad..cc14917`, root `8b03a12`.

**Round-1 verdicts**

| Review | Verdict | Findings |
|---|---|---|
| `ResolverEngine-Redesign-Phase0-ReviewCode.md` | NO-GO | 1 P2, 2 P3. Pre-commits to GO on a revision that resolves P2-1. |
| `ResolverEngine-Redesign-Phase0-ReviewSafety.md` | GO | 5 P3. Closes all 19 oracle-wrong entries (its §0.3). |

**Blind convergence.** Both axes found these two defects independently:
- The oracle checks pass vacuously: Code P3-2 and Safety P3-4.
- Replay faults are classed as oracle order dependence: Code §3 residual and Safety P3-3.

**Process**
- The fixes are one patch, made by one implementer, before the oracle's permitted edits freeze. The renderer is permitted edit 2, so P2-1 is still in scope.
- The re-verdict goes to the same two reviewers, with their context intact. No finding was labelled architectural.

## Dispositions

| Id | Disposition | Closure test |
|---|---|---|
| Code P2-1 | **Fix, option (a).** Term-embedded environments render their owner and instance, as the EnvRef `Context` form does, so that a rendering separates every environment the oracle separates. Steps: update `RENDERING.md` and the reference renderings; recapture; rerun `classify_captured` and regenerate `cases/captured`; rerun `author_cases` and every oracle check. | A new `garns_cases` integration test over `cases/captured`: within a case, two `Term` positions with byte-equal results have the same class or are related by `equivalent_to`. It fails on the reviewer's case at `cc14917` and passes after. A reference-rendering test has two `Bound` terms that differ only in owner or instance and render differently. |
| Code P3-1 | **Fix.** The lint's comparison rule also catches `E_` literals and `.code`/`.message` operands in `assert_eq!`/`assert_ne!`/`debug_assert_eq!`/`debug_assert_ne!` arguments, as the receiver or argument of `.eq(`/`.ne(`, and anywhere inside a multi-line `matches!(…)` span. The `unreachable!` rule also catches `unreachable! (` and `unreachable!{`. The pointer-key rule also catches `.addr()` on pointer casts. The `compare.rs` exemption holds. | Negative cases for each evading form found in review; all fire. The tree stays clean. |
| Code P3-2, Safety P3-4 (vacuous checks) | **Fix.** <br>• Under `GARNS_REQUIRE_ORACLE=1`, every oracle-dependent test fails instead of skipping, and every documented exit command sets it.<br>• `oracle_cases_reproduce` and the sample test assert a non-empty load, and assert the committed corpus counts when pointed at the committed directory. | Pointed at an empty directory, the tests fail. Without the variables and with `GARNS_REQUIRE_ORACLE=1`, they fail. |
| Safety P3-4 (prose freezes) | **Fix.** <br>• **Freeze tripwire.** A content hash of `native/oracle` (excluding `target/`) and of `native/cases/src`, recorded in `ledger.json`. A test recomputes both and compares. A changed hash fails until a ledger line records the change with a new hash, which is the P3-21 protocol made executable.<br>• **Probes tripwire.** A test checks `authoring/probes.json` against the `check(...)` arrays of `dev-docs/codebase-review-2026-11-14/evidence/gap_probable_defects.rs`.<br>• **Rule check.** `ledger::decided` checks contract line numbers against the contract file's length, and DR ids against DR-1..DR-13. | Each tripwire fails on a one-byte edit of what it guards (shown by a temporary edit, then reverted). |
| Safety P3-3 (and the Code §3 residual) | **Fix.** <br>• At classification, each case stores which (order, pass) pairs agreed. `check_case` requires all of them, so the 12 order-dependent cases also check recorded warm, plus any other agreeing pass.<br>• `classify_captured` lists every `E_REPLAY_*` observation, and it stops unless the case is named in a dispositions file that gives the reason.<br>• The record's sentence "no order-dependent case is a capture or replay fault" is corrected. | After regeneration, the 10 application cases carry recorded-warm agreement and are checked on it. A synthetic replay fault in reverse makes `classify_captured` stop. |
| Safety P3-1 | **Fix.** Add an authored case of the `probe_sources/shared_constructor` program at a small n, stating `Integer` under contract line 7. Record the generator's loss as a lost outcome, not only a lost identity. | A test fails if the authored case's observation is `Text`. The case passes against the oracle. |
| Safety P3-2 | **Record.** <br>• A dated erratum against plan §2.8 (cost table and constructed derivation) goes into `ResolverEngine-Redesign-DesignAndPlan-Verdict.md`. The plan text stays unchanged, as the accepted object.<br>• The erratum names the rule-index gap "root depth charge" for steps 1.3, 1.5 and 4.18.<br>• The case spec gets a `basis: oracle (§0 default)` marker. Status reports count such cases apart from independent evidence. | The erratum exists. The marker is present. The status report shows the case as oracle-based. |
| Safety P3-5 | **Record.** An owner item: whether `Db::metrics()` exposes the declaration work that queries cause. It names the three dropped tests and is due at step 1.3 or 3.1. | The item is in the record and in the Verdict's open-items table. |
| Ledger OW-01..OW-19 | **Apply.** Set `state: closed` and `closed_by` to the Safety review (§0.3) on each entry. | The ledger's gate check reports no open or proposed entry. |
