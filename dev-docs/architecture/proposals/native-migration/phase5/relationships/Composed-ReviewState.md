# Composed — STATE-AXIS REVIEW

**Review object:** `garns/dev-docs/architecture/proposals/native-migration/phase5/relationships/composed.gyld.py`, DRAFT and implementation at `640c85101dc1ecffbfffe5a60ed94d08921ed743`, GWZ `f8ec7b219d57bdc4173a454916667894db9ca01a`.  
**Baseline:** GARNS `09ebbaf`, GWZ `13234157`. Committed `git show` and `git diff`.  
**Date:** 2026-12-23 AEDT  
**Axis:** State, selection, recovery and publication. Independent, adversarial, read-only. The other axis runs in parallel. Filed verbatim by the lane owner.

**Verdict: NO-GO** — one local P2. I pre-commit to GO on a revision that resolves P2-1 as specified.

---

## 0. Evidence base

Verified both SHAs at start and end. Read workspace rules, architecture index, draft, `tests/test_composed.py` 1–119, `runtime/composed.rs` 1–497, `runtime.rs` 55–190, `calls.rs` 1–115, selection and publication diffs. Ran isolated installed snapshot probes.

## Problem, requirement provenance, and scope

Owner authorized correcting 30 diagnostics through Rust checker and retained facts, synthetic tests, OMS translation, coverage and Gyld. Changes stay within those boundaries. Parser, dependencies, Python production, SQL and upstream remain reference-only. No infrastructure prerequisite.

## 1. Findings

### [P2-1] Pending conditional prematurely commits to Integer

`runtime/composed.rs` 114–118 chooses the known arm when its partner is pending. `runtime.rs` 143–160 rejects the annotation before recording an obligation. Checking `world W {record R[type T] {x:T derived d:Float64=present(x)?x:1}}` returns `E_TYPE`, zero obligations. Reversing arms also fails. Concrete `x:Float64` passes. Inferred `d` followed by `derived c:Float64=d` reproduces through sibling reuse.

The owner requires deferral of genuinely unbound checks. Preserve uncertainty when specialization could change the join. Regress both orders and sibling propagation as passed/incomplete, then verify Float64 succeeds, incompatible specialization fails and independent missing names still fail.

## 2. Invariant analysis

Self and mutual host cycles failed closed. Wrong host annotations failed in both declaration orders. Nested mixed-result calls round-tripped identical JSON.

## 3. Risks and next action

No durable write protocol changed. Correct the local join and rerun focused review.
