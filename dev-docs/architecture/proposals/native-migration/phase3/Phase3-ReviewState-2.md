# GARNS Phase 3 correction — STATE-AXIS REVIEW

**Review object:** 3ff2fd3..f4e247951058e9a888b800a49e57bd66d7f42aa6, draft phase3/result.gyld.py  
**Baseline:** GWZ ba4ee7e2b7d0d91d09cbb39703a029086c1079dc and GARNS f4e247951058e9a888b800a49e57bd66d7f42aa6 unchanged before/after.  
**Date:** 2026-12-19  
**Axis:** State. Independent, adversarial, read-only, peer-blind.

**Verdict: NO-GO** — two P2 findings.

## 0. Evidence base

Read Phase3-RemPlan.md and native, test and result diffs. Library and reopen suites passed (14+1). Replayed in-memory snapshots with `check(True)`.

| Original | Reproduction result |
|---|---|
| P2-1 | Closed. D.Bad retained, exit 3 |
| P2-2 | Closed. Bound field E_MEMBER, exit 1 |
| P2-3 | Closed. Two E_NAME errors |
| P2-4 | Closed for direct chain. Authorized exit 0, outsider denied both orders |

## Problem, requirement provenance, and scope

Owner’s whole-library check requires correct concrete creation, inheritance and visibility under Library and CompleteVsPassed. Local corrections fit scope. No external prerequisites.

## 1. Findings

### [P2-5] Concrete owners skip their obligations

library.rs 897–919 queues only members. Append `module X {} create B[X] as a` to P2-1. Missing X.Bad passes pending. Likewise `module X {} create X as a create X as b module M[component A:X.Surface, component B:X.Surface] {require module A == B} create M[a,b] as bad` passes pending. Check owner bases and requirements under bound environments. Assert E_MEMBER and E_INSTANCE_IDENTITY respectively, exit 1.

### [P2-6] Protected ancestry stops at aliases

reference/members.rs 59–103 walks syntactic names. `module A {protected type T=Text} alias Base=A module B inherits Base {public type X=T}` fails E_VISIBILITY. Follow resolved base identities. Test direct and aliased bases with authorized and external callers.

## 2. Invariant analysis

FIFO acknowledgements and direct caller isolation passed. Concrete failures can still masquerade as unresolved work.

## 3. Risks and next action

Correct both paths before advancing.
