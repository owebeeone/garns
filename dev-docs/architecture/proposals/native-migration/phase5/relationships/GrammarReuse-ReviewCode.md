# GrammarReuse — Code-AXIS REVIEW

**Review object:** DRAFT `phase5/relationships/grammarreuse.gyld.py`, GWZ `b665477e379c75582dbab5cdc0f83b26413b2af8`, GARNS `1d7644d26babd9ac9f67c28cc4da473d2126dd31`.
**Baseline:** GWZ `21789f7`, GARNS `06026a1`, committed diffs.
**Date:** 2026-12-23
**Axis:** Independent, adversarial, read-only Code review. Parallel axis unseen. Filed verbatim by lane owner.

**Verdict: GO** — no findings.

## 0. Evidence base

Verified both commits and matching workspace lock before and after review. Inspected engine changes, `values/evaluate.rs:34–110`, `validity.rs:100–132`, both Gyld subjects, scratch harnesses, timing data and available release logs. Both new engine regressions passed.

## Problem, requirement provenance, and scope

Owner requested grammar lookup reuse and a separate dependency experiment. Repeated `Kinds` construction scans grammar symbols. Parser-specific lazy handles address this cost within engine scalar and requirement evaluation. Existing values interfaces suffice. Grammar, dependencies, production kernel, SQL and applications remain unchanged.

## 1. Invariant analysis

Suspension transfers the existing handles. Parser pointer comparison replaces handles when the borrowed parser changes. The borrow lifetime prevents address reuse while retained. Evaluation allocates fresh caches and counters, validity uses local state, and operator hosts and proofs remain per call.

Independent recomputation confirmed all eight projected pairs improved at each size. Initial resolution medians fell from 19.83 to 16.68 ms and 84.53 to 71.05 ms. Peel showed negligible change. The separate merge probe records its memory and branch-heavy regressions and remains scratch-only.

## 2. Risks and next action

Synthetic timings establish no application-wide speedup. Complete remaining release verification before broader acceptance.
