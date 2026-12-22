# NullableDefaults — CODE-AXIS REVIEW 2

**Review object:** DRAFT `phase5/relationships/nullabledefaults.gyld.py`  
**Baseline:** GWZ 5d23726..0e48a0134fdf892a31c528fad1bfd01abd1e19fd, GARNS 38676f7..adad0a5a7549847a58a0b7c7a16e3f5d884f7a9a.  
**Date:** 2026-12-22  
**Axis:** Code. Independent, adversarial, peer-blind, read-only. Filed verbatim by lane owner.

**Verdict: GO** — both local P2 findings closed. No new findings.

## 0. Evidence base

Verified both HEADs twice. Read committed remediation diff from 8df8814, prior reports, remediation plan, `defaults.rs` carrier and inspection branches, and regression tests. Replayed both counterexamples using isolated installed snapshots.

## Problem, requirement provenance, and scope

Owner authorized existing-rule Rust default corrections. Constant plan Routing and Defaults require independent checks and preservation of transparent type equivalence. Local resolver changes suffice. No parser, dependency, SQL, application or policy changes.

## 1. Prior findings

| Finding | Closure evidence |
|---|---|
| Code P2-1 | Closed. `[a,1]` and `[1,a]` reject at columns 69 and 67. `[a,"x"]` retains exits 0/3/0. |
| State P2-1 | Closed. Original `list[O]`, inline equivalent and `optional[L]` pass check/analyze/check for `["s"]`. `[1]` fails at the item. |

## 2. Invariant analysis

`[1,a,2]` reports both positions. Missing names remain diagnosed. `[null]` remains unsupported across wrappers.

## 3. Risks and next action

Confirm pending suite results before recording checkpoint acceptance. Overall Switch remains separate.
