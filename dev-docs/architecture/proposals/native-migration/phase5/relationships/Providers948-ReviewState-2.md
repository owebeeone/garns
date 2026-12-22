# Providers948 — STATE-AXIS REVIEW 2

**Review object:** `phase5/relationships/providers948.gyld.py` DRAFT and remediation 1  
**Baseline:** GWZ 411f765..a8f32f894d6030e41666340156a15f8467afc350, GARNS fd2a1e3..e8fe6f217ff7968498626b8b2015f087e28cc67e. Both heads verified before and after.  
**Date:** 2026-12-22  
**Axis:** State. Independent, adversarial, read-only. The other axis runs in parallel. Filed verbatim by the lane owner.

**Verdict: GO** — one local P2 closed. No new findings.

## 0. Evidence base

Read `Providers948-RemPlan.md`, providers948 and runtime948verdict records, committed Rust diff from 3446a3b, `calls.rs:403–434,1185–1204`, and `test_provider_repairs.py:1–63`. Focused log passed three tests. Independently probed the revised installed release through isolated Python stdin.

## Problem, requirement provenance, and scope

Owner-approved E5/J3 requires typed data admission, signature rejection and preserved wildcard provider identity. Local resolver traversal and deferred checking address those failures within authorized Rust, tests, records and managed lock scope. No external changes or additional prerequisites.

## 1. Closure table

| Finding | Independent reproduction | Result |
|---|---|---|
| State P2-1 | Repeated analyze/check/analyze with `optional V`, `optional[V]`, `V \| Text` | Closed. All returned `E_ARGUMENT_KIND` in every call. |

## 2. Invariant analysis

Direct V, reversed union, list and nested optional-list signatures also rejected. Text and optional Text passed. Generic Text passed while Integer consistently failed. Repeated analysis surrounding library checking preserved wildcard configuration order db, w.m, w.n, w.m. No durable mutation introduced.

## 3. Risks and next action

Merge focused verdicts after remaining suite and corpus verification. This review establishes no broader Phase 5 exit.
