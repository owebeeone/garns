# EmptyObjects — STATE-AXIS REVIEW 2

**Review object:** DRAFT `phase5/relationships/emptyobjects.gyld.py`, GWZ `e3012f9ce0aa183065a4a83a55934ce5f3898605`, GARNS `99802307b6698fe73f58b14297c785020224432c`  
**Baseline:** GWZ `6391da8`, GARNS `41c6354`, focused committed diff since `5ab53e0`  
**Date:** 2026-12-22  
**Axis:** State, failure direction and binding isolation. Independent, adversarial, read-only. Parallel review unseen. Filed verbatim by the lane owner.

**Verdict: GO** — one local P2 closed. No remaining findings.

---

## 0. Evidence base

Verified both HEADs before and after. Read committed `EmptyObjects-RemPlan.md`, DRAFT, `uniondefaultsverdict.gyld.py`, `defaults.rs` 196–223 and `test_empty_objects.py` 63–80. Installed isolated Python replay passed all six tests. Receipts recorded 1,230 unit and 250 installed passes.

## Problem, requirement provenance, and scope

The owner requested stored empty object defaults following 458 candidate diagnostics. DRAFT Scope requires rejecting independently invalid shapes. Transparent constructor traversal fixes admission locally within the authorized native checker, tests and evidence. No infrastructure prerequisites or parser, SQL, dependency or expectation changes.

## 1. Prior-finding closure

| Finding | Original replay | Disposition |
|---|---|---|
| P2-1 | `module M[type T] {type K=list[T] record R {x:object[K,Text] default {}}}` | Closed. Normal, strict and repeated checks each returned 1 with `E_CONSTRAINT` at 1:69 and no field-default obligation. |

## 2. Invariant analysis

Aliased optional, object and union keys also failed consistently. `K=T` retained its obligation and exits 0/3/0. `K=Text` passed without obligations. Mixed Text/Integer bindings through chained aliases and an optional format failed check/analyze/recheck in both orders. Text alone passed. Recursive format and projected tests passed. No durable mutation introduced.

## 3. Risks and next action

Confirm concurrent Rust suite completion before recording focused acceptance. All 26 corpus assertions still fail. Phase 5 remains open.
