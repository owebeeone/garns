# References — STATE-AXIS REVIEW

**Review object:** GARNS 6f955dc21f60b71a1616d214932821a2f5912101, GWZ 1c2dbbbc8e04694c3ca2e5626cf2c82195c89b97, DRAFT `dev-docs/architecture/proposals/native-migration/phase5/relationships/references.gyld.py`  
**Baseline:** GARNS 69362c4a704ef76b33ce7ee895a571ec2cdc4499, GWZ d8a6925b7b63c96f71f2d241031ce11715c08a2a via `git diff`  
**Date:** 2026-12-22  
**Axis:** Grouping, identity, provenance, reuse and coverage. Independent, adversarial, read-only. The other axis runs in parallel. Filed verbatim by the lane owner.

**Verdict: NO-GO** — one local P2. I pre-commit to GO on a revision resolving P2-1 as specified.

---

## 0. Evidence base

Verified both HEADs unchanged at start and finish. Read workspace rules, architecture index, `application.gyld.py` NativeFacts, Switch Reproductions, DRAFT Scope and Method, Rust diff including `analysis/references.rs` 1–492, historical `554569b:garns/frontend/references.py` 133–152 and both test diffs. Installed and unit logs recorded 182 and 1,161 passes. Ran four in-memory `test_reference_report.py` tests successfully and synthetic release-wheel probes with `-I -B`.

## Problem, requirement provenance, and scope

The owner requested restoring reference metadata and grouping. Atomic writes previously duplicated two edges across two consumers. Selected Rust analysis can preserve first-use provenance locally while tracking coverage separately. Tests, records and managed locks fit scope. No parser, SQL, Python or dependency changes required.

## 1. Findings

### [P2-1] Handler stack reverses first use

`analysis/calls.rs` 431–450 collects handlers in source order then pops the last first. `coverage.rs` 15–24 permanently retains that first encounter. Run `analyze` from the test helper on this source plus `ROOT`:

```text
module Data {requires pure function notify(value:Text):Boolean public record R {id:Text
 on change {notify(row.id)}
 on create {notify(row.id)}}} world App {create Data as data}
```

Complete, no diagnostics, one R→notify edge at 3:13. DRAFT Scope.aim requires 2:13. Traverse handlers in authored order or retain the earliest site. Assert one edge at 2:13 with both build and deployment present.

## 2. Invariant analysis

Distinct equal-argument creations survived grouping. Unrelated inputs preserved edges. Mutating returned edges left subsequent analysis identical to fresh output. Shared inheritance preserved deployment-only access and the build miss. No durable writes introduced.

## 3. Risks and next action

Close P2-1 and rerun focused checks. Broader reference census and Switch remain open.
