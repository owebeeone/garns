# Gaps — CODE-AXIS REVIEW

**Review object:** Phase 6 candidate o, GWZ `834a7da96b762cd95f43312942975796288b4c3e`, garns `5aa99d72c2eb331b1f8c9947fd009a3ca62ca953`  
**Baseline:** GWZ `d4e1f99c2927e924cef73ea6a9c595111f128992`, garns `51eba30e2dc100744ac4eaf0992ad33462031161`  
**Date:** 2026-12-24 AEDT  
**Axis:** Code and compatibility. Independent, adversarial, read-only. The other axis runs in parallel. Filed verbatim by the lane owner.

**Verdict: NO-GO** — two P2 regressions block acceptance.

---

## 0. Evidence base

Verified both immutable tuples and GWZ pin at entry and exit. Read workspace instructions, review-loop, architecture index, `policyverdict.gyld.py`, `gaps.gyld.py`, full `git diff`, and `git show` of resolver publication, proof and import paths. Ran candidate `clean/bin/python -IB` probes using `selected_gaps.rs` controls. Both repros pass `check(True)` and `analyze("a")`, then fail `from_graph_json(checked_graph("a").to_json())`.

## Problem, requirement provenance, and scope

The owner requested selected generic identity support and correction of redirected row and qualified selection references. `SelectedGaps` requires valid round trips. Native resolver, tests, Gyld and pin changes respect scope. Local importer corrections suffice. Python, parser, grammar, SQL, applications and dependencies remain reference-only.

## 1. Findings

### [P2-1] Detached sources and views missing from lookup

`import.rs:1310–1314,2664–2669` checks qualified selections against an inventory excluding detached sources and views. In `selected_gaps.rs:49`, move both creations before `world W`, dropping `public` from each creation. Import rejects `app.V` as redirected. A detached `app.S` also fails. Index detached relations with their correct ownership. Require identical round trips for both and reject sibling redirects.

### [P2-2] Import assumes every resource argument determines the identity base

`import.rs:1420–1428` rejects legitimate fixed bases. In `selected_gaps.rs:73`, change `identity[T]` to `identity[Items]`, add `public resource Other of Row {identity(id) supplied}`, apply `Ref[Other]`, and add queries selecting `a.Other` and `b.Other`. Import reports “identity wrapper disagrees with its resource.” Restrict equality enforcement to proven parameter-dependent bases. Round-trip this case and retain the sibling-base rejection.

## 2. Invariant analysis

Original row, selection and identity-base redirects failed as intended. Explicit row aliases and inherited views round-tripped. Record and keyless bindings failed checking.

## 3. Risks and next action

The same identity guard accepts a removed or `Text` base. Assess available declaration evidence during P2-2 remediation. Recheck both regressions before acceptance.
