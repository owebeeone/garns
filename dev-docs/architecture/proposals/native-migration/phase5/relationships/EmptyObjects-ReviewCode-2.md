# EmptyObjects — CODE-AXIS REVIEW 2

**Review object:** `phase5/relationships/emptyobjects.gyld.py` DRAFT, GARNS `99802307b6698fe73f58b14297c785020224432c`, GWZ `e3012f9ce0aa183065a4a83a55934ce5f3898605`.  
**Baseline:** GARNS `41c6354`, GWZ `6391da8`. Focused committed diffs since `5ab53e0` and `fe6f2c8`.  
**Date:** 2026-12-22  
**Axis:** Code and compatibility. Independent, adversarial, read-only, peer-blind. Filed verbatim by the lane owner.

**Verdict: GO** — one local P2 closed, zero open findings.

## 0. Evidence base

Verified both HEADs before and after. Reviewed `EmptyObjects-RemPlan.md`, `analysis/defaults.rs` 196–223 and `test_empty_objects.py` 63–80 against the prior review. Ran all six focused tests via `runpy` and synthetic installed-release probes. Logs confirmed 1,230 unit and 250 installed tests passed.

## Problem, requirement provenance, and scope

Owner requested stored empty object support. The DRAFT requires immediate rejection of independently invalid shapes. The local transparent-target traversal restores that invariant within native admission. Tests, evidence and managed locks remain scoped. No new prerequisites or parser, dependency, SQL or expectation changes.

## 1. Prior-finding closure

| ID | Replay | Disposition |
|---|---|---|
| P2-1 | `module M[type T] {type K=list[T] record R{x:object[K,Text] default {}}}` | Closed. Normal, strict and repeated checks each exited 1 with one `E_CONSTRAINT` and no field-default obligation. |

## 2. Invariant analysis

Inline, single and chained list, optional and object keys failed consistently. `K=T` retained 0/3/0 exits. Chained Text succeeded and Integer failed. Reversing format bindings preserved one diagnostic. Recursive formats terminated, and projected, plain, optional and union tests passed. Transparent traversal follows earlier interned targets.

## 3. Risks and next action

Confirm concurrent Rust suite completion before recording acceptance. The reader log retains 26 application failures. Phase 5 remains open.
