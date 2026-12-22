# AfterDefaults — STATE-AXIS REVIEW 2

**Review object:** `relationships/afterdefaults.gyld.py`, DRAFT  
**Baseline:** GWZ b53250c..dd405d9b9a609f0d2bd7bd32a0d61c7aaa532575, GARNS 70a2312..af4e3cda53e45f32a05e3dce911179c53a683bc7. Both heads verified before and after.  
**Date:** 2026-12-23 AEDT  
**Axis:** State and graph integrity. Independent, adversarial, read-only. Parallel review unseen. Filed verbatim by lane owner.

**Verdict: GO** — zero open findings.

## 0. Evidence base

Read committed remediation diff from 0518a1e, `AfterDefaults-RemPlan.md`, changed tests and keyless proposal. Inspected focused test and application logs. Replayed installed candidate probes using snapshots, checked_graph and from_graph_json.

## Problem, requirement provenance, and scope

Owner authorized native corrections for rejected application declarations. The previous checker erased distinct intent types before ordering. The local `runtime.rs:1463–1473` correction preserves field identity specifically for resource rules. No expanded prerequisites or changes to reference-only dependencies, parser, Python production or SQL. Keyless remains design only.

## 1. Closure

| Prior issue | Result |
|---|---|
| State P2-1 | Closed. All four operators reject distinct intents, grouped mismatches and Boolean ordering. Same-intent and literal controls pass. |
| Code P2-1 | Duplicate source labels rejected. Distinct labels accepted. |
| Installed regression | Builtin length returns `E_NATIVE_REPORT_UNSUPPORTED`. Declared pure call passes. |

## 2. Invariant analysis

Forty ordering sessions exercised both check/analyze orders with repetition. Invalid cases refused graph publication. Valid cases reimported successfully. No state leakage observed.

## 3. Risks and next action

Two expected CAPE identity diagnostics remain. Confirm broader gate results before phase disposition.
