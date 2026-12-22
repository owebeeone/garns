# Composed — CODE-AXIS REVIEW 4

**Review object:** GARNS 446c3eff8247262ec8ffad707e60dd7e4efd7e29, GWZ 1ede75844a13b62ea6e902ada29de7015d582643, `composed.gyld.py` DRAFT.  
**Baseline:** GARNS 09ebbaf, GWZ 13234157, committed remediation diff from cfebe70.  
**Date:** 2026-12-23 AEDT  
**Axis:** Code. Independent, adversarial, read-only, peer-blind. Filed verbatim by lane owner.

**Verdict: GO** — no open Code findings.

## 0. Evidence base

Verified both HEADs before and after. Read `Composed-RemPlan-3.md`, `runtime.rs` 282–288, `runtime/composed.rs` 106–116, `test_pending_alias_guard` and installed `t4` (15 passing). Replayed isolated installed snapshots and graph imports.

## Problem, requirement provenance, and scope

Owner requires independent invalid expressions rejected despite open bindings. The local application-based cycle guard and existing budget preserve fixed constructor information. Changes remain within authorized Rust checking and synthetic tests. No external prerequisite or interface change.

## 1. Closure

| Finding | Result |
|---|---|
| P2-1 | Closed. Direct, aliased and repeated identity lists reject Integer in required and optional forms. |
| P2-2 | Closed. Unary and both mixed argument orders reject division by zero in check and analysis. |

## 2. Invariant analysis

Empty-list fallbacks and unknown payloads remain pending. Cyclic and growing aliases terminate incomplete twice at budget 16. Four valid arithmetic cases round-trip identically.

## 3. Risks and next action

Complete aggregate verification before broader acceptance. This verdict covers focused Code closure only.
