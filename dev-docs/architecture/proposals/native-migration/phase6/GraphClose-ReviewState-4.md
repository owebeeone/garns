# GraphClose — STATE-AXIS REVIEW 4

**Review object:** Candidate GWZ `d109b896ab10d2823cad6c44ed33a51526ab11e3`, garns `2cf3636643cf4724474b9267267ed6995c766889`  
**Baseline:** GWZ `d68697d9c1dddf6ce11fb48fb7ddfcd0b1e39553`, garns `dc75bdbe854a501931911f8d970fd6d6e84ba32c`, via git show/diff.  
**Date:** 2026-12-24  
**Axis:** State integrity. Independent, adversarial, read-only. Parallel review unseen. Filed verbatim by lane owner.

**Verdict: NO-GO** — one localized ownership defect remains. No new architectural root.

---

## 0. Evidence base

Verified tuples and pin twice. Read GraphClose-RemPlan-3, graphpositions and importer delta. Logs show 13 focused passes and 13 complete graphs. Replayed with `graphs-f/clean/bin/python -IB`.

## Problem, requirement provenance, and scope

Owner-directed graph repair requires rejecting provider redirection. Existing graph ownership records suffice for local validation. No external prerequisites.

## 1. Findings

| P2-1 replay | Result |
|---|---|
| Direct sibling binding/body swap | Rejected |
| Binding omissions with outer namesake | Rejected |
| Nested type capture | Round-tripped |
| Permuted formals and redirected links | Rejected |

### [P2-1] Captured component bindings escape owning-creation validation

`import.rs:2938–2985` excludes captures from positional comparison but accepts their immediate copies without checking the enclosing creation.

Replace direct fixture Reads with `module Outer[component D:Data] {public module Reads {query find(){from D.Rows as r show r}} public create Reads as inner}`. Create `Outer[first] as read` and `Outer[second] as other`. Swap `bindings` between corresponding `app.{read,other}.inner.Reads` and `inner.find` nodes, plus both query bodies. Leave Outer unchanged. Import accepts and re-exports identical JSON, reversing providers.

## 2. Invariant analysis

Immediate agreement cannot establish captured formal ownership. Verify against its declaring ancestor’s actual argument.

## 3. Risks and next action

Preserve the untouched round trip and reject this coordinated mutation in regression coverage.
