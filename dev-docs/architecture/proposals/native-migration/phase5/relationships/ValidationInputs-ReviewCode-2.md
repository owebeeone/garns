# ValidationInputs — CODE-AXIS REVIEW 2

**Review object:** DRAFT `validationinputs.gyld.py`, GARNS 1fd3e13ae338843c5f17f007992080ca7758b54f, GWZ 6c15f3c53ac17cc6afd05e2a27e48c5dbb421fd9.  
**Baseline:** 7cfba65 / 1744002, committed diffs. Tuple verified twice.  
**Date:** 2026-12-22  
**Axis:** Independent, peer-blind, read-only Code review.

**Verdict: NO-GO** — one local P2. I pre-commit to GO upon resolving P2-2 as specified.

## 0. Evidence base

Read prior reports, remediation plan, changed Rust and tests. Ran isolated installed probes.

## Problem, requirement provenance, and scope

Owner-authorized runtime validation requires distinguishing unresolved constructors from known non-lists. Local Rust and regression changes suffice. External components remain untouched.

## 1. Findings

### [P2-2] Dependent payload hides known record constructor

`analysis/calls.rs:436` defers any dependent non-builtin result. `check()` returns 0 for

```
world M[type T] {record R[type U] {v:U} signature S {function values():R[T]} requires context options:S intent I:Text requires $ in options.values()}
```

`R[Text]` yields E_TYPE. No substitution makes record R a list. Reject known record constructors immediately. Test both forms alongside unresolved T.

## 2. Invariant analysis

|Prior finding|Closure|
|---|---|
|State P2-1|Closed. T deferred, list[Text] passed, Text and list[Integer] failed both modes.|

## 3. Risks and next action

Recheck constructor discrimination before approval.
