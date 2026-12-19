# Protected ancestry correction — CODE-AXIS REVIEW

**Review object:** GARNS 236ac6a2c6c596d404fa13f36530c26bcf2fa7d5, phase3/bindings/result.gyld.py candidate  
**Baseline:** GARNS 04cbe3e611e2777a98314928a333e774b84692e8. GWZ cc1c6a069caf53729daded3ee9e16be75f9cc558 and candidate verified before and after.  
**Date:** 2026-12-19  
**Axis:** Code. Independent, adversarial, peer-blind, read-only.

**Verdict: GO** — no blocking findings for the focused correction.

## 0. Evidence base

Read workspace instructions, architecture index, application requirements, purpose outcomes, Library, prior verdict and Phase3-ReviewCode-4.md. Inspected committed diff, `reference.rs` member constructors, `reference/union.rs` forwarding and `reference/members.rs:59–336`. Prebuilt extension passed all 21 library tests. Ran synthetic strict and ordinary probes. Inspected scheduler test without rebuilding.

## Problem, requirement provenance, and scope

Owner authorized correcting protected ancestry after bound requests failed under an empty environment. Privacy and Library require requester isolation and authorized access. A required field on the existing Rust query handles both evaluation and memoization. Receiver identity alone cannot distinguish callers. Changes stay within checker, tests and evidence. Drivers and dependencies remain reference-only. No new prerequisites.

## 2. Invariant analysis

| Prior finding | Closure |
|---|---|
| Phase3-ReviewCode-4 P2-1 | Closed. Original strict reproduction exits 0 with applied Text. |

Both constructors supply requester bindings. Inherited and union forwarding preserve them. Selected intermediate frames propagate through ancestry. Aliased transitive and nested qualified probes resolved applied Text. Fixed `A[Text].P` resolved for applied `B[Text]` and failed for `B[Integer]`. External denial passed both orders.

## 3. Risks and next action

Open `Outer[U].Mid` inheritance produced E_BASE even with public P. Investigate pending-base handling separately alongside the recorded alias limitation. This does not establish an access regression. Merge review evidence before deciding Library advancement.
