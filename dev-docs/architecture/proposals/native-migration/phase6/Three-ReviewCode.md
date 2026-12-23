# Three — CODE-AXIS REVIEW

**Review object:** Interior checkpoint GWZ `323014828d15ac4cd426b3a8ba4189282cea5ac7`, garns `7be756c646cec1815127e3c4defc3daba1a22b98`
**Baseline:** GWZ `a9cb7294bb985d6fa8e9b68d5c994fcae4fc3f1e`, garns `e9083ca0720930c3ef1ee0868944d5bc02189c76`
**Date:** 2026-12-23
**Axis:** Code. Independent, adversarial, read-only.

**Verdict: NO-GO** — one P2. I pre-commit to GO on closure of P2-1.

## 0. Evidence base

Verified both tuples and GWZ pins twice. Read `git diff`, `phase6/validation.gyld.py`, `frontend/collections.py:286–312`, and `phase6_validation.rs:1–168`. Probed candidate wheel using `clean/bin/python -IB`, strict check and selected analysis.

## Problem, requirement provenance, and scope

Owner authorized three native corrections covering field optionality, repeated self-application and live restrictions. Resolver, synthetic tests and capture match scope. Python and dependencies remain reference-only. No infrastructure prerequisite.

## 1. Findings

### [P2-1] Fractional live limits bypass the bound diagnostic

`library/analysis/runtime/query.rs:24–40` rejects fractional tokens before dependency observation reaches `report.rs:71–77`. Both modes produce `E_NATIVE_REPORT_UNSUPPORTED` for the following body in the regression wrapper.

```garns
record R {id:Text} source S of R {key(id)}
question read() {select {from S as s show id=s.id bounded 1.5}}
```

Python `check_read` requires `E_COLLECTION_LIVE_BOUND`, as does the wheel for `S bounded 1.5`. Preserve this diagnostic across supported projection and `where` forms by classifying live limits before generic rejection. Test both modes, retaining positive and non-live controls.

## 2. Invariant analysis

Optional aliases and modifiers matched. Parenthesized direct cycles failed. Changed and guarded applications avoided cycle diagnostics. Singleton `first_of` failed correctly.

## 3. Risks and next action

Escalate P2-1. Separately, simple selections resolve shadowed parameter names globally (`library.rs:646`). Investigate binding independently. This predates the change.
