# Composed — STATE-AXIS REVIEW 2

**Review object:** DRAFT `garns/dev-docs/architecture/proposals/native-migration/phase5/relationships/composed.gyld.py`, GARNS `d0967e8146d5359d5789d78a5f2f3ff3a567c4a7`, GWZ `8ec15e31368a18abc9fbac839760617326738259`.  
**Baseline:** GARNS `09ebbaf`, GWZ `13234157`. Focused committed diff from `640c851`.  
**Date:** 2026-12-23 AEDT  
**Axis:** State. Independent, adversarial, read-only. Peer-blind. Filed verbatim by lane owner.

**Verdict: NO-GO** — one local P2 remains.

## 0. Evidence base

Verified both SHAs before and after. Read `Composed-RemPlan.md`, changed Rust and tests, `runtime.rs` 1520–1608 and `t2` (13 passed). Ran installed isolated snapshot probes.

## Problem, requirement provenance, and scope

Owner requires deferring genuinely unbound checks while rejecting independent errors. Local Rust typing and regression tests suffice. No dependency or infrastructure change required.

## 1. Findings

| Prior finding | Closure |
|---|---|
| P2-1 | Partial. Both arm orders and direct sibling annotation now defer. Arithmetic sibling still fails. |

### [P2-1] Unresolved sibling prematurely becomes Integer in sums

`runtime.rs` 1531–1541, 1584–1597 chooses `NumericChoice` before concrete Float64 then returns Integer. Check `world W {record R[type T] {x:T z:Float64 derived d=present(x)?x:1 derived c:Float64=d+z} record C {v:R[Float64]}} create W as w build mainBuild {world w}`. Library returns `E_TYPE` while selection passes complete. `z+d` passes both. Resolve numeric choices against concrete operands symmetrically. Regress both sum and arm orders, unbound and specialized.

## 2. Invariant analysis

Text specialization and missing names still fail. Generic graph publication explicitly rejects unsupported headers.

## 3. Risks and next action

Correct local sum typing and repeat focused verification.
