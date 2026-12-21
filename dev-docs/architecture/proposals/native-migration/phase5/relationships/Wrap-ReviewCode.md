# Wrap — CODE-AXIS REVIEW

**Review object:** GARNS `834852e1965b56486ccb7b8f55f52223285c7e24`, committed candidate and DRAFT `dev-docs/architecture/proposals/native-migration/phase5/relationships/wrap.gyld.py`  
**Baseline:** GARNS `09e97e513ee520a5d47a2864f44c61f3b70951fb`, GWZ `8353279b76286017a4c5d2ee26b457632fcc2235`. Inspected via `git diff` and `git show HEAD:`. Both HEADs verified unchanged at start and end.  
**Date:** 2026-12-21  
**Axis:** Code, interfaces, call paths and compatibility. Independent, adversarial, read-only. The other axis runs in parallel. Nothing here relies on it. Filed verbatim by the lane owner.

**Verdict: GO** — zero findings.

---

## 0. Evidence base

Read workspace and member instructions, architecture index, `profile.gyld.py` and `wrap.gyld.py` throughout, `native/kernel/src/dependence.rs` lines 21–245 and projection logic, `dependence/runs.rs` lines 1–220, `tests/recipe_sets.rs` lines 51–78 and `samples.tsv`. Searched kernel callers. Prebuilt `recipe-test` passed both tests.

## Problem, requirement provenance, and scope

Owner authorized caching completed dependency paths following profiling. Peel and projected repeated 11,201 and 8,192 wraps respectively. Existing node interning still probes 67 forks each time. Private per-store memoization addresses that directly. Changes stay within kernel, tests and rationale. External dependencies remain reference-only. No prerequisites or redesign needed.

## 2. Invariant analysis

The sole `wrap` caller normalizes and validates runs first. Empty runs bypass it. Canonical immutable leaf identity covers root, path, facet and range, distinguishing adjacent elements sharing a prefix. Only completed roots enter the owning `Sets` cache. Union and split leaves retain their depth. No public or wire changes. Unique visits increased exactly 8,192 for 8,192 probes. Warm visits fell from 557,056 to 17,456.

## 3. Risks and next action

Unique median increased from 40,629 to 41,477 µs with extra map storage. Both size-256 workloads improved. Confirm pending growth and order controls before focused acceptance. This verdict grants no phase approval.
