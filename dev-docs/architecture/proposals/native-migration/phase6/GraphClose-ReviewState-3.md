# GraphClose — STATE-AXIS REVIEW 3

**Review object:** Candidate GWZ `b2dc257b7a8939f3bfb786706a86a98ae5377078`, garns `aca3b9706599cf7621a3d3ec143fb583e182a494`  
**Baseline:** GWZ `d68697d9c1dddf6ce11fb48fb7ddfcd0b1e39553`, garns `dc75bdbe854a501931911f8d970fd6d6e84ba32c`, via git show/diff.  
**Date:** 2026-12-24  
**Axis:** State integrity. Independent, adversarial, read-only. Parallel review unseen. Filed verbatim by lane owner.

**Verdict: NO-GO** — one localized P2. No new architectural root.

---

## 0. Evidence base

Verified tuples and pin twice. Read GraphClose-RemPlan-2, graphbinding and importer delta. Twelve focused passes. Replayed using `graphs-e/clean/bin/python -IB`.

## Problem, requirement provenance, and scope

Owner requires graph round trips preserving redirection rejection. Local importer correction remains appropriate. No engine, API, application or dependency expansion required.

## 1. Findings

| P2-1 counterexample | Replay |
|---|---|
| Sibling body/binding swap | Rejected |
| Omitted query binding, outer namesake, including simultaneous creation omission | Rejected |

### [P2-1] Binding position mistaken for formal argument position

`import.rs:2942–2965` indexes arguments using serialized binding positions. `build/application.rs:1077–1109` publishes application arguments separately from source-sorted bindings including enclosing environments.

**Positive repro:** Wrap the direct fixture’s Reads declaration inside `module Outer[type T] {public module Reads[component D:Data] {query find(){from D.Rows as r show r}} public create Reads[provider] as inner public create Data as provider}`. Instantiate `Outer[Text]`. Untouched import rejects. Bindings are `[T,D]`, arguments `[provider]`.

**Negative repro:** Use `Reads[component D:Data,component A:Data]` with `Reads[first,second]`. Redirect Rows and Data links to second and exchange the two binding records’ formal references. Unchanged positional arguments now silently supply the wrong provider. Re-export preserves the mutation.

## 2. Invariant analysis

Both failures share incorrect formal-to-position mapping. Derive declaration-local formal order from retained ownership and origins, excluding enclosing bindings.

## 3. Risks and next action

Add both regressions, retain prior rejection controls and repeat review.
