# Resolver-Scheduler-Phase2 — CODE-AXIS REVIEW

**Review object:** GARNS aggregate diff `6d820a6..426088e95a7b5f794337e834dbdcbfddf1d90fff`; second correction `5fe2d0a..426088e`; controlling DRAFT `garns/dev-docs/Resolver-Scheduler-Phase2.md`, acceptance pending.  
**Baseline:** Workspace root `355b4c86cdbe548f6870a277b9d3dc6dce9e76db`; GARNS `426088e95a7b5f794337e834dbdcbfddf1d90fff`; Taut `5b5280ec472e891b34b10029647c6cb0fb90a40a`. Sources read from checkout and committed diffs. All three HEADs verified at start and end.  
**Date:** 3 November 2026  
**Axis:** Code: architecture, interfaces, call graphs, ownership, visibility and compatibility. Independent, adversarial, read-only. The other axis runs in parallel; nothing here relies on it. Filed verbatim by the lane owner.

**Verdict: GO** — zero open Code findings. Original Code P2-1 remains closed. The owner’s corrected full verification gate is still incomplete; this verdict does not claim its completion.

---

## Prior-finding closure table

| ID | Disposition claimed | Verified on corrected tree | Status |
|---|---|---|---|
| Code P2-1 | Preserve contextual expansion depth across selection/source adapters, completed reuse and resource recovery; require explicit over-limit failures. | Independently retraced the original increasing-binding requirement through `value_task.rs:20–55`, `source_task.rs:157–202,258–284`, and `source_binding_task.rs:37–98`. The bridge carries `job.plan.depth`; new application jobs advance it. Inspected finite-chain, subprocess, warm-retry and healthy-query assertions at `scheduler_review_regressions.rs:5–204`, plus counterfactual and passing logs. | **Closed; retained** |

I am the fresh replacement Code reviewer. I inherited the original finding and independently verified its closure through source retraces and supplied execution evidence. I ran no tests.

## Changed-range analysis

Every production hunk in `5fe2d0a..426088e` was inspected.

- `application.rs:798–832` now receives every pending-binder failure at one recovery boundary. Prefix expansion, binder driver, finish and suffix formation errors all propagate there.
- `application/pending.rs:20–129` shares its completed expansion map with recovery. Prefix and suffix successes remain recorded; reading them no longer removes them. Unknown expansions remain symbolic.
- `application.rs:896–960` preserves hard failures immediately, checks mandatory siblings after soft failures, skips completed expansions and avoids forcing unresolved expansions concrete.
- General probe decoration is restored at `argument_task.rs:37–59` and `source_uses.rs:624–633`. The restrictive `probe_environment` helper is removed.
- `expansion_uses.rs:26–76,157–198` normalizes only the evidence used to classify length contradictions. Successful formation keeps its original aggregate shape evidence. The walk removes the nested probe token, retains other tokens and recipe markers, and restores nested permission when the witness contains the candidate token. Pairwise independent mismatch witnesses remain preferred.
- The added pending regression exercises all six sibling permutations, ordinary and expansion hard failures, dependent-only controls, symbolic and concrete outer bindings, warm retries and healthy-query recovery.

These changes implement the recorded dispositions. Review records and status documentation account for the remaining diff. No unrelated implementation expansion was found.

**NEW ARCHITECTURAL root causes: none established.** The pending correction completes the existing sibling-recovery boundary; it does not establish a third architectural root or authorize another architecture iteration.

## 0. Evidence base

Inspection only: no writes, builds or test executions.

Read:

- Root `AGENTS.md`, `AGENTS_GWZ.md`, `garns/AGENTS.md`, and the review-loop skill.
- Original and second Code reports, both remediation plans, review package and controlling phase-two DRAFT.
- Causal contract principle, decisive-evidence rules and D-28 amendment; Cells’ approved amendments and T-S21; decision records including D-16, D-17, D-25 and D-28; migration backlog’s current phase boundary.
- All current production correction hunks and the pending regression.
- Depth propagation and memo-before-budget paths cited in the closure table.
- Resource failure handling in `retained_candidate.rs:215–223`, `retained_support.rs:387–415`, and `retained_value_eval.rs:70–119`.
- Canonical alias identity, producer storage and caller projection in `source_alias.rs:20–258`.
- Visibility checks in `source_task.rs:879–1003`.
- Probe preparation, scalar rejection classification, and bounded evidence membership in `uses.rs:894–929`.
- Alias permission and D-25 controls in `scheduler_aliases.rs:145–182`.

Inspected execution evidence:

- `/tmp/garns-phase2-review-pending-baseline.log`: the pending counterexample fails at the prior correction by unexpectedly resolving successfully.
- `/tmp/garns-phase2-review-depth-counterfactual.log`: restoring the expression bridge’s depth reset makes the finite over-limit regression fail.
- `/tmp/garns-phase2-review-final-recovery.log`: eight resource/recovery tests and five prior regression tests pass on the earlier correction; the relevant depth logic remains unchanged.
- `/tmp/garns-phase2-review-all-final.log`: the earlier combined run fails three existing tests in support-edge and structural-path targets. It is not passing evidence.
- `/tmp/garns-phase2-review-round2-focused.log`: five support-edge, ten structural-path and six review-regression tests pass on the final correction. The nested subprocess result is not counted twice. This includes all three unchanged expectations that failed previously.
- `/tmp/garns-phase2-review-round2-frozen.json`: inspected the recorded source-digest manifest.
- `/tmp/garns-phase2-review-round2-all.log`: at final inspection, completed targets through `g6au_nested_supports` passed and `g6au_nested_supports_growth` had started. No complete matrix result or exit zero was available.

The root status was clean. GARNS status showed only the two current review prompt documents untracked; no implementation modifications were reported. All three HEADs matched the required tuple at review end.

## Problem, requirement provenance, and scope

The operator authorized moving all Rust resolver operations onto the existing scheduler, removing superseded evaluators/caches, repairing remaining contract violations, sharing aliases by meaningful binding, preserving caller visibility and retaining original growth/resource limits.

The observed problem was recursive execution and duplicate caches surrounding a scheduler used as a leaf. The aggregate remedy makes normal resolution enter the scheduler and separates shared semantic producers from caller-specific projection. The current correction addresses demonstrated pending sibling-recovery failures and regressions caused by the previous broad probe restriction.

Authorized components are GARNS native resolver/scheduler/graph code, necessary native integration, synthetic tests and migration evidence. Taut, parser, grammar and dependencies remain reference-only. Phase-three Python application/CLI migration and release remain deferred.

No dependency or infrastructure change is asserted as a prerequisite. The correction uses existing scheduler dependencies and localized binder/evidence boundaries. Restoring supported probe decoration and narrowing mismatch classification is a supported localized remedy; the previous approach’s failure does not imply that broader infrastructure is necessary.

No unauthorized component change, unsupported prerequisite or optional external shortcoming blocking this deliverable was established.

## 2. Invariant analysis

- **Contextual resource limits:** The original source-expression reset remains removed. New meaningful applications advance depth, while completed source/selection reuse precedes new contextual work.
- **Failure retirement:** Resource/internal failures remain hard and incomplete or nonreusable through the inspected scalar, support and candidate paths. Existing recovery logs and current bounded subprocess assertions support healthy subsequent queries and fresh limits on retries.
- **Pending recovery coverage:** All pending-binder `?` exits return through the enclosing recovery call. Completed expansion records survive consumption; unresolved shapes remain symbolic. The original pending fixture and permutations pass in supplied focused evidence.
- **Hard-over-soft precedence:** Recovery starts only for a permitted dependent failure and returns a later hard failure. Additional soft failures leave the original failure intact.
- **Success versus failure evidence:** Successful expansion shape retains probe decoration. Only contradiction witnesses undergo normalization, preventing unrelated lexical lengths from borrowing the nested probe’s permission while preserving genuinely candidate-dependent mismatches.
- **Lexical support compatibility:** Both probe entry paths again decorate supplied lexical environments generally. Previously failing support-edge and structural-path expectations remain unchanged and pass.
- **Canonical alias sharing and visibility:** Declaration/meaningful-environment producer keys exclude caller permissions. Consumers project evidence separately. Visibility checks occur before member production and distinguish direct private access from public structural surfaces.
- **D-25:** Transparent member aliases retain causes; candidate permission remains tied to the appropriate inputs. The inspected enclosing-binding regression preserves outer rejection without allowing an inner unrelated formal to supply permission.
- **One scheduler route:** Normal resolution delegates to `resolve_scheduled`; the correction adds recovery dependencies within that runtime.
- **Source boundaries:** Changed control-flow bodies are braced. No new conditional attribute on an individual unbraced declaration was found. I did not rerun the reported syntax-aware check.

## 3. Risks and next action

The complete corrected-tree matrix remains unfinished at review cutoff. Earlier wheel evidence applies to the original checkpoint, not this correction. These are verification limits, not newly demonstrated Code defects.

The next action is for the lane owner to require exit zero from the frozen corrected-tree combined gate, inspect its results, and merge the two independent verdicts on this unchanged tuple.
