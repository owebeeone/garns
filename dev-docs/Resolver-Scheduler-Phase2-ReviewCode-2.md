# Resolver-Scheduler-Phase2 — CODE-AXIS REVIEW

**Review object:** GARNS aggregate diff `6d820a6..5fe2d0af111238d28f14f844ab528ad5727824ff`, correction `674441f..5fe2d0a`; controlling DRAFT `garns/dev-docs/Resolver-Scheduler-Phase2.md`, remediation verification and independent closure pending.  
**Baseline:** Workspace root `c295c79fe9def2068a4d61f34c5e808c3d643144`; GARNS `5fe2d0af111238d28f14f844ab528ad5727824ff`; Taut `5b5280ec472e891b34b10029647c6cb0fb90a40a`. Sources read from the checkout and committed diffs. All three HEADs matched at start and end; root status was clean.  
**Date:** 3 November 2026  
**Axis:** Code: architecture, interfaces, call graphs, ownership, visibility and compatibility. Independent, adversarial, read-only. The other axis runs in parallel; nothing here relies on it. Filed verbatim by the lane owner.

**Verdict: GO** — zero open findings. Original Code P2-1 is closed. This verdict does not represent completion of the owner’s still-running combined test gate.

---

## Prior-finding closure table

| ID | Disposition claimed | Verified on corrected tree | Status |
|---|---|---|---|
| Code P2-1 | Preserve contextual depth across selection/source adapters; retain completed-result reuse and resource recovery; strengthen over-limit assertions. | Retraced the original increasing-binding requirement through `value_task.rs:31–55`, `source_task.rs:157–202`, and `source_binding_task.rs:37–98`. The expression bridge now passes `job.plan.depth`; the application creates its selection job at the resulting depth plus one. The finite forty-step regression distinguishes limits 64 and 4096, both query orders and warm repeats. The subprocess regression covers the original unbounded shape, default propagation, bounded task work, fresh limits on retries and healthy queries. Counterfactual and passing logs corroborate this trace. | **Closed** |

I am the replacement Code reviewer and independently inherited and checked the original Code finding.

## Changed-range analysis

The correction changes thirteen production Rust files, two test files and review/migration documentation. Its implementation changes remain within the merged remediation dispositions:

- Selection expression, argument, signature/slot, default and replay adapters preserve the selecting job’s depth. Source-owned requests still derive their depth from the parent producer.
- Newly reached source-budget failures increment contextual-limit accounting. Support preparation, value conversion and candidate failure storage mark resource/internal failures incomplete or nonreusable.
- Expansion recovery now validates other concrete expansion patterns through scheduler dependencies. It excludes the failed expansion and completed successful expansions using the existing map.
- Zip-length failures retain a decisive pairwise mismatch witness, preferring a contradiction independent of the current candidate token.
- Probe decoration limits candidate permission to the relevant formals while preserving unrelated lexical bindings and their evidence.

These are localized changes to the established scheduler, binder and projection architecture. No dependency, parser, grammar, Taut or Python application implementation change was introduced.

**NEW ARCHITECTURAL root causes: none established.**

## 0. Evidence base

Inspection only. No files were written, builds started or tests executed by this reviewer.

Read authority and controlling material:

- Root `AGENTS.md`, `AGENTS_GWZ.md`, `garns/AGENTS.md`, and the review-loop skill.
- Original Code report and `Resolver-Scheduler-Phase2-RemPlan-1.md`.
- `Resolver-Scheduler-Phase2.md`, including scope, sharing, resource accounting, contract repairs and verification.
- Causal contract principle and D-28 amendment; Cells amendment and T-S21; decision records D-25 and D-28 through D-33; migration backlog’s current completion and graph-first boundary.

Inspected both diff statistics and every production-code hunk in `674441f..5fe2d0a`, plus:

- `retained_selection/value_task.rs:1–200`, `argument_task.rs:1–165`, and relevant `tasks.rs` adapters and candidate scheduling.
- `source_task.rs:157–330`, `390–428`, and member identity/visibility at `878–1002`.
- `source_binding_task.rs:1–102`; `source_alias.rs`, including canonical keys, producer storage, caller projection and lazy environment rebasing.
- `source_uses/application.rs:680–970`; `expansion_uses.rs`; `guard_projection.rs:31–108` and permission filtering around `199–219`.
- Contextual failure propagation in `retained_candidate.rs`, `retained_support.rs`, `retained_value_eval.rs`, and selection publication/reuse in `retained_selection.rs`.
- `scheduler_review_regressions.rs:1–204`, strengthened formal-member depth assertions, and alias sharing, visibility and D-25 tests in `scheduler_aliases.rs`.

Read supplied execution evidence:

- Baseline log: three review counterexamples fail.
- Depth counterfactual log: the final forty-step test fails when only the expression/source depth argument is restored to zero.
- Final focused log: five regression tests pass, including the deadline-limited subprocess.
- Final recovery log: eight existing nested-support resource tests and five regression tests pass.
- Focused2 log: thirteen concept-resource tests, six formal-member tests and five regression tests pass.
- Original isolated Rust log and Python 3.11/3.14 logs: original-checkpoint suite results and, on each Python version, 21 tests plus 19 subtests pass.

The latest inspected combined log had passed through the thirteen concept-resource tests and begun the next target. It was incomplete. No complete corrected-tree matrix is claimed. No Python wheel was rebuilt for this correction; earlier wheel evidence applies to the original checkpoint.

## Problem, requirement provenance, and scope

The operator requested one Rust resolver driven by the existing scheduler, removal of superseded evaluators/caches, repair of contract violations, meaningful-binding alias sharing, caller-specific visibility and preservation of original resource limits.

The observed problem was recursive resolver execution and duplicate caches around the scheduler. The aggregate implementation routes normal resolution through the scheduler and retains semantic producers with caller-specific evidence projection. The correction addresses demonstrated failures in contextual depth, mandatory expansion siblings and mismatch causality.

Editable components are GARNS native resolver/scheduler/graph code, necessary native integration, synthetic tests and migration evidence. Taut, parser, grammar and dependencies remain reference-only. Phase-three Python application/CLI migration and release are deferred.

No infrastructure or dependency change is asserted as a prerequisite. The existing scheduler is the supported route; the correction uses localized adapters and existing producer dependencies rather than replacing it. No unauthorized component expansion or unsupported prerequisite was found. No optional external shortcoming was promoted into a delivery blocker.

## 2. Invariant analysis

- **Cumulative resource limits:** The original reset is removed. Selection adapters carry contextual depth; source producers charge nested syntax and alias work; new applications advance selection depth. The original infinite increasing-binding shape now has a bounded hard-failure regression.
- **Completed reuse before charging:** `source_task::run` checks completed source results before its budget. Selection lookup likewise precedes new job creation. The correction does not add a contextual charge to completed joins.
- **Resource failure retirement:** Resource/internal failures remain hard and do not become reusable semantic answers through the changed support, scalar or default/replay paths. Existing deep-failure/shallow-suffix recovery and new repeated-failure tests support this.
- **Mandatory expansion siblings:** Recovery can discover a hard failure in another concrete expansion after a soft failure. It retains the original failure when later failures are soft, preserves pending expansions, and skips successful completed expansions.
- **Decisive mismatch evidence:** The linear scan separates successful aggregate shape evidence from the pair proving unequal lengths. An unrelated candidate pack cannot soften a fixed contradiction merely by contributing its token.
- **Caller permission and D-25:** Probe decoration preserves lexical bindings without globally granting the nested token. Input-relative recipe markers survive projection. The inspected outer-probe/member-alias test preserves transparent alias behavior.
- **Alias identity and visibility:** Alias keys retain declaration plus meaningful environment, with definition-site canonicalization. Caller evidence is projected separately. Member visibility is checked before joining the producer, including private versus public-surface behavior.
- **One production execution:** Normal `Session::resolve` enters `resolve_scheduled`. The correction adds scheduler edges rather than a synchronous recursive evaluator escape.
- **Scope and source boundaries:** Changed control-flow bodies are braced. No newly attached conditional compilation attribute on an individual declaration was found. The reported syntax-aware checks were not rerun by this reviewer.

## 3. Risks and next action

The corrected full-suite run was incomplete at review cutoff, and Python compatibility evidence predates this correction. These are evidence limits, not newly demonstrated defects.

The next action is for the lane owner to finish and inspect the combined verification gate, then merge the independent verdicts on this unchanged tuple.
