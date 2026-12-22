# CarrierPass — Code-AXIS REVIEW, round 2

**Review object:** DRAFT `phase5/relationships/carrierpass.gyld.py`, GARNS f6c206f1f79f1955cfc43b97bd0afdfedbdfd107, GWZ 421001a3a9dfd2c793065b578bf1e693ca953f7d  
**Baseline:** GARNS 79d33de / GWZ bbcda7c, remediation since a5013e6 via `git diff`  
**Date:** 2026-12-22  
**Axis:** Code. Independent, adversarial, read-only, peer-blind. Filed verbatim by lane owner.

**Verdict: GO** — three local findings closed. No new findings.

## 0. Evidence base

Tuple matched twice. Reviewed CarrierRules verdict, CarrierPass draft, merged remediation plan, carrier.rs traversal and default proof, and test_carrier_rules.py. Focused receipt reports ten passing tests. Ran 21 installed synthetic cases through check and repeated analyze.

## Problem, requirement provenance, and scope

Owner-approved constrained parity requires preserving nominal constraints, bound environments and optional default behavior. Local Rust traversal and regression tests suffice. No infrastructure prerequisites. Parser, Python implementation, applications, dependencies and SQL remain reference-only.

## 1. Closure

| Finding | Independent reproduction on corrected candidate | Status |
|---|---|---|
| P2-1 | Direct and optional C reject −1 and 7, accept 2 under inner positive and outer below-five requirements. | Closed |
| P2-2 | I[I[Integer]] passes default, pure validation and query. Text substitution rejects each. | Closed |
| P2-3 | Transparent optional alias accepts 2 and null, rejects −2. | Closed |

## 2. Invariant analysis

Both query directions round-trip identical graph JSON. Optional and sibling arguments fail. Wrapped format projection fails. Same-field guarded signed ExactNumber bound passes, wrong-field guard fails.

## 3. Risks and next action

Reconcile full corpus and suite results before broader acceptance. This verdict covers only the focused increment.
