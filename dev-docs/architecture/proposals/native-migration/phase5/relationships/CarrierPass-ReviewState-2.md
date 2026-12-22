# CarrierPass — State-AXIS REVIEW 2

**Review object:** DRAFT `phase5/relationships/carrierpass.gyld.py`, GARNS f6c206f1f79f1955cfc43b97bd0afdfedbdfd107, GWZ 421001a3a9dfd2c793065b578bf1e693ca953f7d  
**Baseline:** GARNS 79d33de, GWZ bbcda7c, remediation since a5013e6 via committed diffs  
**Date:** 2026-12-22  
**Axis:** Fail-closed resolution and repeated state. Independent, adversarial, read-only, peer-blind. Filed verbatim by lane owner.

**Verdict: GO** — both local P2 findings closed. No new findings.

## 0. Evidence base

Verified tuple twice. Read CarrierPass-RemPlan, carrierpass, carrierrulesverdict, carrier.rs changes and tests/test_carrier_rules.py 81–107. Focused log passed ten tests. Independently probed installed release through check and repeated analyze.

## Problem, requirement provenance, and scope

Owner authorized constrained-type parity. Incorrect generic rejection and missed intent violations required local Rust traversal corrections. Tests, records and managed metadata remain authorized. Parser, dependencies, applications, SQL and Python implementation remain reference-only. No new prerequisites.

## 1. Closure

| Finding | Independent result |
|---|---|
| P2-1 | Closed. `A[A[Integer]]` and triple nesting pass defaults, pure arguments and queries. Text fails all three appropriately. |
| P2-2 | Closed. `A` requiring `$>2` wrapped by `B` requiring `$>3` rejects 1 and 3, accepts 4 directly and through `optional[B]`. |

## 2. Invariant analysis

Nested optional aliases accepted positive and null defaults, rejected negatives. Sibling, optional and constrained scalar destinations failed closed. Wrong-field and wrong-branch guards failed. Generic query graphs round-tripped identically.

## 3. Risks and next action

Constrained wrappers retain existing admission limits. Confirm full suite and corpus comparisons before broader acceptance.
