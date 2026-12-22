# Composed — CODE-AXIS REVIEW

**Review object:** GARNS 640c85101dc1ecffbfffe5a60ed94d08921ed743, GWZ f8ec7b219d57bdc4173a454916667894db9ca01a, `phase5/relationships/composed.gyld.py` DRAFT.
**Baseline:** GARNS 09ebbaf, GWZ 13234157, committed `git show` and `git diff`.
**Date:** 2026-12-23 AEDT
**Axis:** Code. Independent, adversarial, read-only. The other axis runs in parallel. Filed verbatim by the lane owner.

**Verdict: NO-GO** — one local P2. I pre-commit to GO on a revision resolving P2-1 as specified.

## 0. Evidence base

Verified both HEADs before and after. Read workspace rules, architecture index, committed README, DRAFT, `tests/test_composed.py` 1–119, `runtime/composed.rs` 1–497, remaining Rust diff and OMS source lines cited in DRAFT. Compared `edxdefaults/final` and `three/final` by application, mode, file, code and message. Counts fell 136 to 106 with zero additions. Ran isolated installed snapshot and graph probes.

## Problem, requirement provenance, and scope

Owner authorized correcting 30 diagnostics while rejecting independent invalid expressions. Rust checker, retained facts, synthetic tests, translations and coverage changes fit that authority. Upstream and dependencies remain reference-only. No infrastructure prerequisite emerged.

## 1. Findings

### [P2-1] Dependent element erases known list shape

`analysis/runtime.rs` 210–212, 298 and `runtime/composed.rs` 92–95, 116–118. Installed `check()` on `world W {record R[type T] {x:optional[list[T]] derived d=present(x)?x:1}}` returns passed, incomplete, exit 0. No T makes the narrowed list compatible with Integer. Replacing T inside list with Text yields `E_TYPE`. Preserve known outer constructors through narrowing and conditional compatibility. Regress both required and optional list cases, retaining pending `optional[T]` and compatible empty-list fallback.

## 2. Invariant analysis

Lossy integers failed. Exact large powers passed. Six composed provider expressions round-tripped identically. Alias narrowing stayed branch-local. No CLI surface changed.

## 3. Risks and next action

Correct P2-1 locally and replay the corpus and focused controls.
