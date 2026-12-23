# GrammarReuse — STATE-AXIS REVIEW

**Review object:** DRAFT `phase5/relationships/grammarreuse.gyld.py` and `mergeprobe.gyld.py`.  
**Baseline:** GWZ 21789f7..b665477e379c75582dbab5cdc0f83b26413b2af8, GARNS 06026a1..1d7644d26babd9ac9f67c28cc4da473d2126dd31. Committed diffs, tuple verified twice.  
**Date:** 2026-12-23  
**Axis:** Parser lifetime, evaluation isolation and measurement integrity. Independent, adversarial, read-only. Parallel review unseen. Filed verbatim by lane owner.

**Verdict: GO** — no findings.

## 0. Evidence base

Read engine changes, `db.rs:69–99,163–298`, values `evaluate.rs:34–110`, `validity.rs:100–129`, operator regressions, both timing harnesses and scratch kernel diff. Independently recomputed eight-pair medians and wins from both TSV files. Release suites were running.

## Problem, requirement provenance, and scope

Owner requested reuse of repeatedly constructed grammar lookup tables and a separate dependency experiment. Existing values handles support reuse with fresh evaluation state. Production changes remain within native engine storage and evaluation. Grammar, values API, kernel, dependencies, applications and SQL remain unchanged.

## 2. Invariant analysis

Borrowed parser lifetime and pointer identity constrain reuse. Suspension preserves handles. Parser replacement obtains fresh dispatch. The mutable ID-table borrow ends before computation. Evaluation caches, validity caches, counters, operand hosts and proof joins remain call-local. Regression tests cover reordered symbols, suspension and varying values and proofs.

Projected 256 median fell from 84.53 to 71.05 ms across eight wins. Independent dependency measurements reproduce the reported branch-control slowdown.

## 3. Risks and next action

Keep dependency optimization experimental. Confirm release and growth results before aggregate acceptance. No application performance inference follows.
