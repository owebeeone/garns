# ScalarDefaults — CODE-AXIS REVIEW 2

**Review object:** DRAFT `phase5/relationships/scalardefaults.gyld.py`, GARNS e308afef9bc34e5e2b5699a9dbe278754a8de1d2, GWZ a69a8797261a6bb74e952a974938daf1789cb257  
**Baseline:** GARNS e1506fd, GWZ 183b9a0. Focused committed diffs from 7c62682 and c25b643.  
**Date:** 2026-12-22  
**Axis:** Independent, adversarial, read-only Code review. No reliance on the parallel axis. Filed verbatim by lane owner.

**Verdict: GO** — one local P2 closed. No new findings.

## 0. Evidence base

Verified both HEADs before and after review. Rechecked the draft, host defaults verdict, remediation plan, `analysis/defaults.rs` 5–20, 66, 101–103, `analysis/calls.rs` 281–310, 758–792 and regression tests. Installed release passed six scalar tests and 27 independent cases across check, analyze and repeated check. `installed3` recorded 224 passes.

## Problem, requirement provenance, and scope

The owner's shared compiler parity request covers direct stored defaults. One-layer unwrapping rejected otherwise compatible present values. Reusing an internal optional payload accessor corrects the responsible Rust checks locally. No parser, SQL, dependency, wire, expectation or public interface changes were required.

## 1. Prior-finding closure

| ID | Classification | Result |
|---|---|---|
| P2-1 | Local | Closed. Original `optional[optional[I]]` with `intent I:Text` accepts `"ok"` and required `s:Text` in both modes. |

## 2. Invariant analysis

Depths two, three and five accepted null and matching intermediate optional inputs. Excess optional depth, distinct intents and wrong carriers failed. The shared host-result check tests exact equivalence before descending. Runtime template admission remains guarded.

## 3. Risks and next action

Record focused acceptance only. Unit and Rust reruns were underway and reader3 unavailable at inspection. Broader corpus parity remains open.
