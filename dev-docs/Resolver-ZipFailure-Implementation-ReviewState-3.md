# Canonical zip-failure implementation — STATE-AXIS REVIEW

**Review object:** GARNS `367a4d9feb396d6dc265438c53aa938df3f20080..23c5bc19c33dc6d8a9c515c9c6c5a07fe153a802`; controlling DRAFT `dev-docs/Resolver-ZipFailure-Implementation.md`, status in progress.

**Baseline:** Workspace `/Volumes/projects/limbo/garns-wz-resolver-unification` at `3bef33aba5ca238d5c43220861be24d5c770879a`; GARNS at `23c5bc19c33dc6d8a9c515c9c6c5a07fe153a802`; reference-only Taut at `5b5280ec472e891b34b10029647c6cb0fb90a40a`. Sources read from the tracked checkout and committed diffs.

**Date:** 3 November 2026

**Axis:** State: mandatory-failure preservation, canonical publication, caller-relative disposition, recovery and resource safety. Independent, adversarial, read-only. The other axis runs in parallel; nothing here relies on it. Filed verbatim by the lane owner.

**Verdict: GO** — zero open P0–P3 findings on this axis. The bounded index correction preserves the original ownership and sibling closures. This is not aggregate implementation acceptance: required gate evidence remains incomplete and the prior broad run contains an unresolved timing failure.

---

## 0. Evidence base

This is a focused re-verdict by the same round-two State reviewer, with context retained.

Verified all three repository HEADs at review start and end. They matched the required tuple and remained unchanged. Root and Taut status were clean. GARNS contained only the two authorized untracked round-three prompt documents. No files were written, builds initiated or Git state mutated. No current-round peer report was read.

Read during this re-verdict:

- Complete `Resolver-ZipFailure-Implementation-PromptState-3.md`.
- Both filed round-two reports, legitimate prior-round evidence.
- `Resolver-ZipFailure-Implementation-RemPlan-2.md` and updated controlling implementation document.
- Complete native diff `3bc6fea9..23c5bc19`.
- `native/resolver/src/templates/index_uses.rs`, especially `index_failed_use:14–70`.
- Its caller in `retained_selection/source_uses/application.rs:90–145`.
- Existing `zip_failures/required.rs:1–163`.
- `zip_failures.rs:212–275` and unchanged expansion-sibling recovery at `source_uses/application.rs:895–965`.
- Added index regression in `native/resolver/tests/scheduler_review_regressions.rs:449–489`.
- `/tmp/zip-index-red.log`, `/tmp/zip-index-green.log`, `/tmp/zip-final-focused.log`, and continuing `/tmp/zip-rem-all2.log`.

The prior review’s readings of applicable instructions, accepted design and verdict, causal contract, qualified D-17/D-24/D-25, original counterexamples and full structured-carrier correction remain part of this evidence base. This re-verdict checks the bounded delta against those requirements rather than restarting the aggregate review.

Independently executed, from `/Volumes/projects/limbo/garns-wz-resolver-unification/garns`, using:

```text
native/target/debug/deps/scheduler_review_regressions-dd4e8cd659ba801e
```

| Exact test selection, with `--exact --test-threads=1` | Result |
| --- | --- |
| `alias_zip_witness_must_survive_different_caller_input_ownership` | 1 passed, 0 failed, 11 filtered out |
| `canonical_alias_retains_each_failed_mandatory_zip_operation` | 1 passed, 0 failed, 11 filtered out |
| `failed_zip_index_retains_independent_receiver_type_failure` | 1 passed, 0 failed, 11 filtered out |

The index red log records successful `TermId(27)` where a hard error was required before the correction. The green log and my independent execution show the corrected test passing.

At final inspection, the current-source focused log reported eight nested-resource tests and twenty probe-source tests passing, then remained in retained-pack-expression tests. The broader `/tmp/zip-rem-all2.log` continued against **prior GARNS `3bc6fea9`**, with its recorded declarations timing failure unresolved. Neither log was a completed all-pass result.

## Problem, requirement provenance, and scope

The operator explicitly authorized implementation after design review: “Okay, let’s proceed with the fix. Go.” The requested outcome is complete canonical zip constraints, typed transparent transport and caller-relative classification, while preserving shared producers, mandatory siblings, pending behavior and unchanged resource/growth/graph gates.

The original defect retained one contradictory pair from lengths `(1,1,2)`, allowing a caller-dependent participant to conceal another fixed contradiction. My original State finding concerned a further loss: canonical sibling recovery discarded another mandatory zip operation before caller ownership was known. Both are within the accepted causal requirements.

Prior-round Code P2-1 identified the same preservation responsibility at failed-index recovery: a canonical-soft receiver-type error was discarded while the structured index error survived. The fixed integer receiver therefore became an invalid successful fallback.

The supported indexing and requirement route reproduces this problem without a new scheduler capability. Adding the existing required-check helper at that recovery seam is a localized remedy. No new dependency, infrastructure, proof representation or evaluator route is necessary.

Authorized editable components remain GARNS resolver internals, synthetic tests, developer evidence and GWZ checkpoint metadata. Taut, parser, grammar, values semantics, dependencies, public APIs and wire/JSON remain reference-only. The delta respects this boundary. The separately recorded standalone supports-valued-alias limitation remains an optional follow-up, not a prerequisite.

## Prior-finding closure table

| Prior issue | Independent verification on this revision | Status |
| --- | --- | --- |
| State P2-1: canonical sibling recovery discards another mandatory zip operation | Confirmed the retention helper, canonical transport and caller conjunction are unchanged. Re-executed the mandatory-operation regression, including reverse expansion order, pending variants, both query orders, warm reuse and eligible contrasts. | **Closed; closure preserved** |
| Original stopped-object ownership defect | Re-executed the unchanged ownership regression. Its hard `E_PACK_LENGTH_MISMATCH`, repeat and intervening healthy-query assertions pass. | **Closure preserved** |
| Prior-round Code P2-1: failed-index receiver check discarded | Independently traced the corrected helper call and executed its fixed-integer, valid-list and dependent-receiver controls. This corroborates the correction; the Code reviewer retains their closure duty. | **Correction verified on State axis** |

## Changed-range and root classification

Only one production file changes from `3bc6fea9`: `index_uses.rs`.

`index_failed_use` now retains the canonical-soft receiver-type failure alongside the original structured failed index. Local naming distinguishes `receiver_error` from that original error. The existing immediate return for a receiver error already hard in the current context remains intact.

The other native change is the regression. Developer-document changes record evidence and remediation.

This is a bounded missing integration of the existing required-check carrier. No representation, scheduler protocol, mutation boundary, public interface or producer-key change occurs. I established no new architectural root and no condition requiring an architectural stop.

## 2. Invariant analysis

**Fixed receiver errors remain hard after projection.** In the original index fixture, `Carrier[1].Bad[Xs...]` forms a candidate-dependent zip failure in the index. The canonical receiver formal provisionally makes its Integer receiver-type failure soft. The added helper retains both checks. After projection, the receiver’s Type evidence is fixed, so required-check conjunction prevents rejection and `failure_for_caller` selects `E_CONSTANT_OPERAND_TYPE`. The independent regression verifies that actual diagnostic.

**Genuine rejection remains permitted.** The valid-list receiver introduces no receiver-type obligation. A genuinely candidate-dependent receiver retains eligible Type evidence. Both controls resolve to the expected fallback, in both healthy/failing query orders and warm repeats. The correction does not harden every failed index.

**Canonical identity and typed transport are unchanged.** The helper creates the already-reviewed shared runtime Required node. Existing abstraction converts each child into the appropriate canonical recipe, and projection reconstructs each caller’s view. No caller permission enters semantic producer identity; no unrelated fact arrays are merged.

**Original sibling closure remains intact.** The original source’s `As/Cs` failure and fixed `As/Bs` contradiction still enter `check_expansion_siblings`, which retains the later failure. At the consuming caller, both checks must permit rejection. The fixed contradiction prevents fallback. The independently rerun test passes all contained permutations and verifies warm producer reuse and scheduler-root cleanup.

**Recovery remains fail-closed.** The new helper neither waits nor publishes a completed semantic result. Already-hard receiver errors still return immediately. Classification/resource errors continue through existing hard error paths. The caller still restores its substitution boundary after `index_failed_use` returns.

**Resource and growth mechanisms are preserved.** The helper increments existing evidence-work accounting and references shared child failures. This adds one constant-size node at this seam rather than copying facts or re-evaluating syntax. Existing depth checks, projection caches, marker restoration and incomplete-failure publication rules are unchanged. This source analysis does not replace the remaining gate measurements.

**Repository rules remain satisfied by the changed production hunk.** Modified control-flow bodies are braced. No conditional compilation declaration is introduced or moved.

No additional concrete correctness, recovery or compatibility defect was established.

## 3. Risks and next action

The broad matrix applies to `3bc6fea9`, not this final source. It retains an observed `diagnostic_provenance_is_linear_in_files` timing failure, approximately `0.0036s → 0.0223s`, beyond the unchanged 6x bound. The final-source focused run was also incomplete at inspection. Neither may be described as an all-pass gate, and this review does not attribute the timing failure to host conditions or source behavior.

The next action is to file and merge the focused verdicts, complete the declared checks, and verify the failed timing gate under unchanged thresholds before recording implementation acceptance. No push, release, dependency change or broader implementation follows from this verdict.
