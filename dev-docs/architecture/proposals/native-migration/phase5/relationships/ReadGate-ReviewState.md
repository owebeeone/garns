# ReadGate — STATE-AXIS REVIEW

**Review object:** DRAFT `phase5/relationships/readgate.gyld.py`.
**Baseline:** GWZ 3599d06..af9aecc5895427122399b7d6f66ed3a0045c1c36, GARNS 88cd6fa..18def36b6961c3ce598618dcac599101a5dd5a3c. Committed diffs, tuple verified twice.
**Date:** 2026-12-23
**Axis:** Declaration and instance evidence, strict acceptance. Independent, adversarial, read-only. Parallel review unseen. Filed verbatim by lane owner.

**Verdict: GO** — no findings.

## 0. Evidence base

Read `readgate.gyld.py`, `providerreadsverdict.gyld.py`, `corpus_tests/test_public_applications.py:19–65,108–170` and `_reports.py:92–105`. Inspected installed synthetic V2 reports with absent, repeated and reversed creations. Isolated `readgate/log` recorded three passing tests.

## Problem, requirement provenance, and scope

The owner approved separating open declarations from concrete reads while retaining zero pending obligations. The prior assertion rejected valid open declarations alongside concrete evidence. The localized test correction implements that distinction. Production, dependencies, translations and source models remain unchanged.

## 2. Invariant analysis

An open-only synthetic library report was complete with zero obligations, confirming why concrete evidence needs an independent assertion. Repeated equal-argument creations shared declaration identity while retaining distinct instance paths. Selected reports contained only concrete reads.

The helper requires matching declaration ID, kind and name within the same report. It rejects unresolved instances, bound or applied incomplete reads, missing counterparts and incomplete analysis. Matching is order-independent. Complete status and zero pending obligations apply to directory and canonical checks. Existing CLI outcome, coverage and specialization checks remain intact.

## 3. Risks and next action

Accept the scoped test correction. Aggregate phase acceptance remains separate.
