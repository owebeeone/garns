# GARNS Phase 5 Switch — CODE-AXIS REVIEW

**Review object:** `dev-docs/architecture/proposals/native-migration/phase5/result.gyld.py`, DRAFT, round 4  
**Baseline:** GWZ `107e743b3bac727693449951f3b4d2490717145a`, GARNS `fc73ccb6b3962bafe1400138cd132e6daae86570..a162bb2d0859a3a2ad858630f8f2a508193950e5`. Verified before and after.  
**Date:** 20 December 2026  
**Axis:** Code. Independent, adversarial, peer-blind, read-only.

**Verdict: NO-GO** — one recurring architectural P2.

## 0. Evidence base

Read Phase5-RemPlan-3 and committed native/test changes since `fdc9b3d`. Initial switch_review discovery reported 16 errors. Two subsequent runs passed all nine tests. Independently exercised parameter cases through both snapshot routes. Repeated four consumer suites.

## Problem, requirement provenance, and scope

Owner requires Rust-only production routes with preserved consumer semantics. NativeFacts and Switch require actual checked graph facts. Local parameter validation uses existing Rust services. No external changes required.

## 1. Findings

### [P2-5] Structural publication incomplete

`native/parser/src/resolved_graph.rs:141–149,175–184` still exposes empty requirements and scopes and absent base types. concepts_graph, target_naming, template_acceptance and postgresql_probe retain 17, 3, 2 and 9 errors respectively. Reproduced unsupported selected members, naming attachments and list aliases. Publish checked facts through live and imported views and pass these suites.

## 2. Invariant analysis

| Prior ID | Closure |
|---|---|
| P2-5 | Open, existing architectural root |
| P2-6 | Closed locally. Both routes reject nested missing and mistyped defaults with `E_NAME` and `E_CONSTANT_OPERAND_TYPE`, accept `"ok"` and reject unsupported deletion modifiers. |

## 3. Risks and next action

No new architectural root. Stop local remediation under the review cap. Hold Switch and Phase 6 for owner disposition of structural publication.
