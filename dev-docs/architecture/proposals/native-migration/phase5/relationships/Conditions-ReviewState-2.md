# Conditions — STATE-AXIS REVIEW

**Review object:** `phase5/relationships/conditions.gyld.py` DRAFT, remediation 1  
**Baseline:** GWZ `641f9f4..6dffd6579488dee52329d076a5a87062467f622a`, GARNS `d482cf6..6e882b5a54c3d8983d01672af9ff7e10cfc08d62`. Both HEADs verified before and after. Read committed changes since `959d2c8`.  
**Date:** 2026-12-22  
**Axis:** State, fail-closed checking and graph reimport. Independent, adversarial, read-only. The other axis runs in parallel. Filed verbatim by the lane owner.

**Verdict: GO** — one local P2 closed. No open findings or architectural blockers.

## 0. Evidence base

Read Conditions, ScalarDefaults verdict, `Conditions-RemPlan.md`, `runtime.rs` changes at 309–320, 390–428 and 638–678, and `test_condition_parity.py`. Replayed all six tests through isolated installed Python plus synthetic probes. Logs report 230 installed and 1,210 unit tests passing.

## Problem, requirement provenance, and scope

Owner requested native parity for shared rules. The original candidate admitted incompatible declared fields sharing one carrier. Reusing direct equality checks addresses this inside the authorized resolver, tests and records. No parser, SQL, dependency, expectation or infrastructure change required.

## 1. Closure table

| Finding | Replay | Result |
|---|---|---|
| State P2-1 | Distinct Text intents A/B, `a:A b:B c:optional A`. Tested `a in {a,b}`, `a in {(b)}`, `a in {"x",b}` and `c==null or c in {b}`. | Closed. Check reports `E_COLLECTION_TYPE` and analysis fails. Same-intent and literal controls pass. |

## 2. Invariant analysis

Nested grouped guards passed without leaking into sibling conditions. Open generic membership retained one obligation, rejected incompatible concrete binding and diagnosed mixed known members immediately. Guarded scalar predicate and intent membership graphs round-tripped identically.

## 3. Risks and next action

Direct intent parameter graph import remains a separate prior limitation. Accept this focused correction only.
