# Indexing — STATE-AXIS REVIEW

**Review object:** GWZ `edc44bd99924dd34d1b9741b0246489f2576b2ac`, GARNS `6f083f4e0e776475d8b807fcdc6dde02e8c98015`, DRAFT `garns/dev-docs/architecture/proposals/native-migration/phase5/relationships/indexing.gyld.py`, 2026-12-21.  
**Baseline:** GWZ `350298629bb57674329840016587245466a667a5`, GARNS `b61b6eeed2d85eaef6fcfca58b698ef1f052feff`. Read committed blobs with `git show` and `git diff`.  
**Date:** 2026-12-21 AEDT  
**Axis:** Store lifetime, canonical identity, growth and publication ordering. Independent, adversarial, read-only. The other axis runs in parallel. Nothing here relies on it. Filed verbatim by the lane owner.

**Verdict: GO** — zero findings.

---

## 0. Evidence base

`git rev-parse` confirmed both HEADs at start and end. Inspected both diffs, workspace instructions, architecture index, review-loop skill, IndexScope, `probe.gyld.py` and `wrapverdict.gyld.py`. Traced `native/kernel/src/dependence.rs` lines 1–693, `recipe_sets.rs` 1–114 and run interning in `dependence/runs.rs` 143–262. No builds or tests run under the inspection mandate.

## Problem, requirement provenance, and scope

The owner authorized production direct indexing, benchmarks, regression checks and independent reviews. The isolated probe measured peel at 256 falling from 92.471 to 50.237 ms with unchanged work receipts. Local replacement of unary hash lookups addresses that cost. Batching changed growth and falls outside authorization. Changes stay within the kernel store, enclosed regression module, decision record and managed GWZ metadata. External dependencies remain reference-only. No additional prerequisite or scope expansion identified.

## 2. Invariant analysis

Empty forks return zero before interning. The match excludes zero from subtraction. Opposite orientations use distinct slots. Each miss appends metadata, node and both vacant slots before publishing a checked parent ID. Reallocation preserves integer indices. Hits charge one visit without appending. Leaves and binary forks still use exact hash keys. Allocation metrics count nodes and runs independently of index capacity.

Removal rebuilds paths without recycling IDs. Cursors retain handles across growth. Exclusive mutable access prevents competing publication. No durable state survives interruption. The regression checks both orientations, growth, parallel lengths and every allocated ID on reinterning. Conditional compilation encloses the test module.

## 3. Risks and next action

Branch-heavy stores may pay eight bytes per capacity slot with few displaced hash entries. File candidate measurements including that control and the planned regression, work, order and output comparisons before acceptance.
