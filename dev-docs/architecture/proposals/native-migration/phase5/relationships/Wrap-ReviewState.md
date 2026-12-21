# Completed dependency paths — STATE-AXIS REVIEW

**Review object:** GARNS 834852e1965b56486ccb7b8f55f52223285c7e24, committed candidate and draft `dev-docs/architecture/proposals/native-migration/phase5/relationships/wrap.gyld.py`  
**Baseline:** GWZ 8353279b76286017a4c5d2ee26b457632fcc2235, GARNS 09e97e513ee520a5d47a2864f44c61f3b70951fb. Read committed diff and workspace sources. Both HEADs verified unchanged before and after review.  
**Date:** 2026-12-21  
**Axis:** State identity, publication, lifetime and recovery. Independent, adversarial, read-only. The other axis runs in parallel. Nothing here relies on it. Filed verbatim by the lane owner.

**Verdict: GO** — zero findings.

---

## 0. Evidence base

Read GWZ and both AGENTS instructions, architecture index, `wrap` Scope and `profile` Scope/Stacks/Counts, `native/kernel/src/dependence.rs` 66–249, `dependence/runs.rs` 61–188, projection and deduction callers, and `samples.tsv`. Prebuilt `recipe-test` passed both tests.

## Problem, requirement provenance, and scope

The owner authorized local caching after profiling identified 11,201 and 8,192 repeated wraps. Existing fork interning preserves identity but repeats 67 lookups. Memoizing completed roots addresses that work within kernel construction, tests and evidence. No prerequisite expansion, scheduler redesign, external dependency change or public contract change is necessary.

## 2. Invariant analysis

The sole caller validates and normalizes runs before wrapping. Empty runs bypass publication. Append-only leaf identity includes root, path, facet and run ID, distinguishing different spans sharing a prefix. Exclusive mutable access prevents concurrent partial reads. Publication follows all forks. Interruption before insertion leaves no cached partial root. Restart discards the store. Warm control visits match 16 × 69 plus 8,176 × 2.

## 3. Risks and next action

Distinct leaves retain one entry each. Unique-case median rose from 40,629 to 41,477 µs while both size-256 workloads improved. Complete the separate growth and query-order controls before recording focused acceptance. This verdict grants no phase approval.
