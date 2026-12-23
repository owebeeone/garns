# Three — STATE-AXIS REVIEW

**Review object:** GWZ `323014828d15ac4cd426b3a8ba4189282cea5ac7`, garns `7be756c646cec1815127e3c4defc3daba1a22b98`, interior candidate.
**Baseline:** GWZ `a9cb7294bb985d6fa8e9b68d5c994fcae4fc3f1e`, garns `e9083ca0720930c3ef1ee0868944d5bc02189c76`.
**Date:** 2026-12-23
**Axis:** Fail-closed resolution. Independent, adversarial, read-only. No reliance on parallel review. Filed verbatim by lane owner.

**Verdict: NO-GO** — two P2 findings. I pre-commit to GO on a revision resolving both as specified.

## 0. Evidence base

Verified immutable tuples and pins twice. Read `git diff`, Phase 6 `validation.gyld.py`, Python `declared_type_cycle` and `collections.py:284–312`. Probed candidate wheel using `clean/bin/python -IB`, `check(True)` and `analyze("a")` with `phase6_validation.rs:9–18` wrapper.

## Problem, requirement provenance, and scope

Owner authorized optionality, unchanged self-application and live restrictions. Local native resolver and regression changes suffice. Grammar, Python and dependencies remain reference-only.

## 1. Findings

### [P2-1] Unchanged pack forwarding escapes detection

`library/aliases.rs:190–198` requires one known segment. `type T[...U]=T[U...]` repeats every formal unchanged yet returns strict 3 and selected 0 without diagnostics. Adding `record R {v:T[Text]}` exposes the cycle. Recognize identity pack forwarding, including `T[type X,...U]=T[X,U...]`. Assert `E_ALIAS_CYCLE` in both modes while preserving changed and guarded controls.

### [P2-2] Clause filtering masks invalid live bounds

`analysis/runtime/query.rs:23–40` returns before dependency validation. With `record R {id:Text} source S of R {key(id)} question read() {select {S as s bounded 1.5}}`, both modes report `E_NATIVE_REPORT_UNSUPPORTED`. Removing `as s` produces `E_COLLECTION_LIVE_BOUND`. Validate concrete live bounds before filtering. Assert the latter code for both forms and `from S as s show id=s.id bounded 1.5`.

## 2. Invariant analysis

All 25 modifier/alias combinations behaved correctly. Swapped, growing and guarded applications remained pending. No durable writes changed.

## 3. Risks and next action

Recheck both reproductions after localized remediation. No retirement decision.
