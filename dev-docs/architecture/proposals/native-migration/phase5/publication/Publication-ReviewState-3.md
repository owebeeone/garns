# Phase 5 publication — STATE-AXIS REVIEW

**Review object:** GARNS `9b6b861524b68cf52d70b2a1e5a830a2934b7323`, `phase5/publication/result.gyld.py` DRAFT  
**Baseline:** GWZ `b3d801d90def59f7b56811cb93041fea118f1f5f`, GARNS above, both verified unchanged before and after.  
**Date:** 2026-12-20  
**Axis:** Independent, adversarial, read-only, peer-blind State re-review.

**Verdict: NO-GO** — two local P2 findings.

## 0. Evidence base

Read Publication-RemPlan-2, diff since `501d2ce`, importer and producer sections below. Python 3.13 passed ten publication tests and the golden matrix. Replayed corruption and SQL probes independently.

## Problem, requirement provenance, and scope

Owner-required equivalent checked views and Switch structural validation require the Rust importer to reject broken links. Local checks suffice without source replay or dependency changes.

## 1. Findings

### [P2-5] Orphaned callable parameter accepted — local

`import.rs:574–639`. In `test_callable_local_edges`, replace IsShort’s `details.parameters` with its empty `arguments` reference. Import accepts the still-referenced local parameter because the ownership map omits it. Other’s SQL lowering fails argument-count validation. Require callable-local parameter references to belong to the callable inventory, preserving template captures. Test this mutation for `E_GRAPH_FORMAT`.

### [P2-6] Typed literal erased — local

`import/expressions.rs:118`, `build/publication.rs:346–364`. In the same fixture remove a number expression’s `literal` payload and set `view` to `structural`. Import succeeds. SQL lowering reports unsupported number syntax. Require typed runtime integer literals to retain literal edges. Test rejection and unchanged control SQL.

## 2. Invariant analysis

|ID|Closure|
|---|---|
|P2-1|Closed, default tests pass|
|P2-2|Closed, foreign owner rejected|
|P2-3|Closed, foreign parameter rejected|
|P2-4|Closed, structural `$` rejected|

## 3. Risks and next action

Hold Switch for local corrections and replay.
