# HostDefaults — CODE-AXIS REVIEW 2

**Review object:** DRAFT `phase5/relationships/hostdefaults.gyld.py` at GARNS `16ce20d5e6eef13abec4266c997ab3d3226fa3ca`, GWZ `8aab990fdaaa70c616fe781a151b0a71a015852f`  
**Baseline:** GARNS `59938dc`, GWZ `a0db13d`. Focused committed diffs since `7ebef57` and `c77d21d`.  
**Date:** 2026-12-22  
**Axis:** Code and compatibility. Independent, adversarial, read-only. No reliance on the parallel review. Filed verbatim by the lane owner.

**Verdict: GO** — both local Code findings closed. No new findings.

## 0. Evidence base

Verified both SHAs at start and end. Read `HostDefaults-RemPlan.md`, `calls.rs` 281–320, 776–798 and 879–902, `runtime.rs` 346–352 and `test_host_defaults.py` 65–90. Ran all nine host-default tests successfully through isolated release Python and repeated synthetic probes independently.

## Problem, requirement provenance, and scope

The owner directed shared record-rule and runtime-default parity corrections. Applied intent carrier lookup failed in both paths. The additional one-line record-rule fix addresses the same reproduced shadowing failure within authorized components. No change to parser, dependencies, public interface, graph schema or SQL. No additional prerequisite.

## 1. Prior-finding closure

| Finding | Disposition | Independent evidence |
|---|---|---|
| P2-1 | Closed | Outer `U=Text` no longer admits `I[Integer]` from Text. `I[Text]` passes without outer U and with outer `U=Integer`. Library and selected agree. |
| P2-2 | Closed | Open `intent I:T` and Text binding yield ordinary/strict exits 0/3. Integer binding fails E_TYPE. Selected Text passes and Integer fails. |

## 2. Invariant analysis

Record-rule `length` independently rejects the shadowed Integer carrier with E_COLLECTION_TYPE and accepts Text. Applied `I[T]` checks distinguish Text and Integer even when both intent applications share a Text carrier. Alias results remain accepted. Pending supplied argument tests passed across repeated checks.

## 3. Risks and next action

Accept this local increment only. Preserve separate callback discrepancies and outstanding phase gates.
