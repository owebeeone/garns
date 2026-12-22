# Providers948 — CODE-AXIS RE-REVIEW

**Review object:** `relationships/providers948.gyld.py` DRAFT and implementation, GARNS e8fe6f217ff7968498626b8b2015f087e28cc67e, GWZ a8f32f894d6030e41666340156a15f8467afc350  
**Baseline:** GARNS fd2a1e3, GWZ 411f765. Remediation against 3446a3b. Committed diffs and `git show HEAD:`  
**Date:** 2026-12-22  
**Axis:** Code, compatibility and remediation closure. Independent, adversarial, read-only, peer-blind. Filed verbatim by lane owner.

**Verdict: GO** — One local Code P2 closed. No open findings.

## 0. Evidence base

Verified both HEADs before and after review. Read `Providers948-RemPlan.md`, DRAFT, runtime verdict, calls.rs remediation and `test_provider_repairs.py`. Focused receipt `repair948w/t` reports three passing tests. Ran installed isolated synthetic snapshot probes.

## Problem, requirement provenance, and scope

Owner-approved E5/J3 repairs require preserving symbolic validator inputs, rejecting signatures and retaining component provider references. The local Rust correction uses existing obligations and type information. Tests, evidence and managed locks remain authorized. No parser, dependency, application, host or SQL changes required.

## 1. Prior-finding closure

| Finding | Verification | Disposition |
|---|---|---|
| Code P2-1 | Replayed `W[type T]`, `policy:T`, formal Text, both query orders twice. Text passes with one library obligation and none selected. Integer produces one `E_ARGUMENT_KIND` at 1:123 in both modes. | Closed |

## 2. Invariant analysis

A dependent formal also passed after Text substitution. Direct, optional, list, union and nested aliased signatures rejected in both modes. Optional Text passed. Wildcard implementation remained unchanged.

## 3. Risks and next action

Merge focused verdicts and verify suite and corpus receipts. Phase exit remains separate.
