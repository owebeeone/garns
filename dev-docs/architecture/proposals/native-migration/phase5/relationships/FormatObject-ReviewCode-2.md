# FormatObject — CODE-AXIS REVIEW

**Review object:** DRAFT `phase5/relationships/formatobject.gyld.py` at GARNS `4d06b2ec54f8cd5789b9047a496b1ff6882207cb`, GWZ `a234000d0af5bd297c62f7d82f977c3227431032`.  
**Baseline:** GARNS `78c0c66`, GWZ `c73c491`. Focused committed diff since `77cfb80`.  
**Date:** 2026-12-23 AEDT  
**Axis:** Code and compatibility. Independent, adversarial, read-only. Parallel re-verdict unseen. Filed verbatim by lane owner.

**Verdict: GO** — one local P2 closed, zero open findings.

## 0. Evidence base

Verified tuple twice. Read remediation plan, DRAFT, `defaults.rs` lines 293–306, 374–380 and 679–685, and `test_format_object.py`. Focused log `t` passed seven tests. `final` and `rechecked` hashes matched.

## Problem, requirement provenance, and scope

Owner-approved formatted object resolution requires unsupported limits to fail closed. Empty children previously bypassed that requirement. Sharing the resolver’s format property check across collection paths directly addresses the failure. No new prerequisites or changes to translations, evaluator, dependencies, parser, upstream, Python product or SQL.

## 1. Closure

| Finding | Disposition | Evidence |
|---|---|---|
| P2-1 | Closed, local | Original `{k={}}` and analogous `{k=[]}` rejected under `max_bytes 1`. Unlimited controls passed in both mode orders. |

## 2. Invariant analysis

All 144 installed candidate calls matched expectations across repeated and reversed sessions, standalone and nested collections, additional format layers, metadata and depth limits.

## 3. Risks and next action

Confirm remaining broader suite results before acceptance. This verdict covers the reviewed object only.
