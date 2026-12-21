# Direct indexing — CODE-AXIS REVIEW

**Review object:** GWZ `edc44bd99924dd34d1b9741b0246489f2576b2ac`, GARNS `6f083f4e0e776475d8b807fcdc6dde02e8c98015`, DRAFT `dev-docs/architecture/proposals/native-migration/phase5/relationships/indexing.gyld.py`, 2026-12-21.  
**Baseline:** GWZ `350298629bb57674329840016587245466a667a5`, GARNS `b61b6eeed2d85eaef6fcfca58b698ef1f052feff`. Committed blobs via `git show` and `git diff`.  
**Date:** 2026-12-21 AEDT  
**Axis:** Architecture, call paths, compatibility and coverage. Independent, adversarial, read-only. The other axis runs in parallel. Nothing here relies on it. Filed verbatim by the lane owner.

**Verdict: GO** — zero findings.

---

## 0. Evidence base

`git rev-parse` confirmed both HEADs before and after inspection. Read workspace rules, architecture index, review-loop, both diffs, `indexing`, `alternatives`, `probe` and `wrapverdict` Gyld records. Traced `native/kernel/src/dependence.rs` 75–273, 337–482, 649–693, `dependence/runs.rs` 146–262, `dependence/composition.rs` 258–296, `recipe_sets.rs` 18–106 and engine `projection/affine.rs` 21–55, 115–171. No builds or tests run under inspection-only mandate.

## Problem, requirement provenance, and scope

The owner authorized production direct indexing, benchmarks, regressions and independent reviews. Single-child forks accounted for 674407/704066 and 774290/786934 measured nodes. The isolated direct probe preserved work receipts while reducing median resolution times. Batching failed nine growth checks and remains deferred. The localized implementation changes only kernel storage, its test, decision evidence and managed workspace metadata. No additional prerequisites or dependency changes.

## 2. Invariant analysis

Wrapping and recursive union enter `intern` directly. Projection, shape filtering, composition and removal use `fork`, which collapses empty pairs. Pattern order excludes zero before subtraction. The child ID and occupied side fully reconstruct the old unary key. Reallocation cannot invalidate stored integer indices. Every miss appends aligned metadata and parent slots before publishing the ID. Hits retain visit accounting. Leaves and binary forks retain hash equality. Metrics and cursors read node storage independently of map cardinality. The enclosed test exercises both orientations, growth and reinterning every node. Public contracts remain unchanged.

## 3. Risks and next action

Eight extra bytes per capacity slot could penalize branch-heavy workloads. File candidate-specific benchmark and regression results, including that control, before recording acceptance. This verdict covers direct indexing only.
