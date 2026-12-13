# Phase-two scheduler review verdict

Status: **NO-GO at GARNS `62b0f8271bfe62f756fa0bb1b61c5bc1ad8f1c35`, workspace `167754b832ad153a63157f6fa3f43decd9fb13da`, reference-only Taut `5b5280ec472e891b34b10029647c6cb0fb90a40a`. Both final reviewers report NO-GO and classify the remaining canonical zip-failure representation as architectural. Implementation is stopped under the review-loop cap. No acceptance, push or release is claimed.**

## Verdict merge and ledger

| Review round | GARNS revision | Code | State | Result |
| --- | --- | --- | --- | --- |
| 1 | `674441f` | NO-GO: contextual depth | NO-GO: sibling recovery and zip evidence | Three original P2 findings; first merged correction. |
| 2 | `5fe2d0a` | GO: depth closed | NO-GO: pending recovery incomplete; zip fixture closed | Pending route is the same sibling root. Combined gate also found three regressions from broad probe restriction. Second merged correction. |
| 3 | `426088e` | GO: depth retained | NO-GO: sibling closed; zip reopened through alias projection | Same zip root incompletely repaired. Third bounded, non-architectural completion attempted under skill exception. |
| 4 | `62b0f82` | NO-GO: architectural failure-proof deficiency | NO-GO: same architectural deficiency | Stop; redesign-or-accept decision belongs to operator. |

All eight reviewer reports are filed verbatim as `Resolver-Scheduler-Phase2-ReviewCode[...].md` and `-ReviewState[...].md`. Each revision used at most two peer-blind reviewers. Fresh pairs replaced previous reviewers where the shared call/proof boundary changed; every replacement inherited its axis's findings. Prompts are filed alongside the reports and were generated from the canonical skill template. Common requirement-provenance/scope checks were included in every prompt. Reviewers inspected sources and execution logs; they did not write files or run builds/tests.

Code P2-1 (contextual depth) and State P2-1 (mandatory sibling recovery, including pending binding) are independently closed. State P2-2 remains open; final Code P2-2 identifies the same representation deficiency. The final failing fixture was supplied to both reviewers, so this is independent root analysis, not a claim of blind discovery or three separately discovered architectural roots.

Known defects discovered after the original self-test checkpoint: three original P2 roots. Two are closed; one remains open. The first correction introduced three test regressions in two existing targets, repaired without weakening expectations. No release-escaped defect count is asserted; this lane has not been pushed or released.

## Remaining defect and evidence

The canonical zip failure retains a selected mismatching pair before caller ownership is known. For lengths As=1, Bs=1, Cs=2, a caller owning only As still has the fixed Bs/Cs contradiction. Retaining As/Cs alone incorrectly permits rejection. Choosing a different pair or unioning all causes cannot cover all ownership assignments: the required Boolean dependency is `(a OR c) AND (b OR c)`, while existing evidence is a union of token causes.

Reproducer: `native/resolver/tests/scheduler_review_regressions.rs::alias_zip_witness_must_survive_different_caller_input_ownership`. It expects hard E_PACK_LENGTH_MISMATCH but receives successful fallback. The cold assertion fails; that fixture's later warm/recovery assertions have not executed. The test is committed and remains enabled, deliberately red. It has not been regenerated, ignored or weakened.

Verification ledger:

- Original `674441f`: 503 native tests pass, one preexisting timing ignore; original rebuilt ABI3 wheel passes 21 graph/record tests and 19 subtests on each Python version. Historical evidence only.
- First correction `5fe2d0a`: combined gate fails three tests in two targets; `/tmp/garns-phase2-review-all-final.log` preserves that unsuccessful run.
- Second correction `426088e`: combined resolver gate exits zero with 509 passed and one existing ignore, 56 Cargo targets. Its subprocess prints one nested result, excluded from the 509 count. Log: `/tmp/garns-phase2-review-round2-all.log`. This matrix predates the new alias/ownership cases.
- Current implementation: 49 focused tests pass, including probe-source growth, lexical support, direct/nested alias controls, D-25, depth and sibling recovery; `/tmp/garns-phase2-review-round3-focused.log`. The subprocess result is counted once.
- Current ownership reproducer fails in a separate exact test invocation; `/tmp/garns-phase2-review-alias-ownership.log`. No current full passing matrix or rebuilt-wheel claim is made.

Reproduce the blocking test from `garns/`:

```sh
cargo test --manifest-path native/Cargo.toml -p garns_resolver --test scheduler_review_regressions alias_zip_witness_must_survive_different_caller_input_ownership -- --exact
```

## Stop boundary and proposed next decision

Process authority: `/Users/owebeeone/.claude/skills/review-loop/SKILL.md`, Step 5.6: “A third round confined to non-architectural corrections is permitted; any architectural root cause found in it triggers the cap.” Both final reports establish that condition and instruct the lane owner to stop. No further implementation patch is made.

Recommendation for an operator-authorized redesign object: retain enough caller-independent zip contradiction structure (or equivalent compact constraints) to decide hard-versus-permitted failure after projection. Investigating a compact collection of pack lengths with their input-relative shape proofs is a possible design, not an adopted implementation requirement or proven performance result. Preserve one canonical producer per meaningful alias instance; adding caller permissions to the key, rerunning bodies, making every aliased mismatch hard or silently accepting invalid input would violate existing requirements.

The redesign must be specified and reviewed before implementation, with the ownership table, direct/nested aliases, ordinary/indexed expansions, cold/warm order, shared-body counters, healthy recovery and original growth limits as closure criteria. This does not require replacing the scheduler or changing Taut, parser, grammar, dependencies or phase-three Python consumers. Those remain reference-only. Accepting the known behavior instead requires an explicit operator decision; it is not inferred from previous authority to fix phase two.

The final evidence-only checkpoint may advance repository HEADs beyond the reviewed tuple. It changes review/migration documents and GWZ metadata only; the `native/` tree remains byte-for-byte identical to the reviewed `62b0f82` tree. No source acceptance is implied by committing evidence.
