# Phase 5 publication — STATE-AXIS REVIEW

**Review object:** GARNS `164ae88cf9cb7ae322425d138401bac2af3ad730..dc9bc7010cd631535cac236214188e688825affb`, `phase5/publication/result.gyld.py` DRAFT  
**Baseline:** GWZ `80d97505e5930c9d821514a0d20c61c770d31247`, member above. Both HEADs verified unchanged before and after.  
**Date:** 2026-12-20  
**Axis:** Independent adversarial, read-only, peer-blind State review.

**Verdict: NO-GO** — two local P2 findings.

## 0. Evidence base

Read workspace instructions, architecture index, committed README, application requirements, purpose/outcomes, Switch, prior verdict and State-4, publication draft, diff and code below. Python 3.13 discovery passed all six `test_graph_publication.py` tests. Ran in-memory snapshot and import probes.

## Problem, requirement provenance, and scope

The owner requires checked Rust facts and equivalent live/imported consumer views. Prior query publication failed. Both corrections belong in GARNS selected analysis or import under NativeFacts and Switch. No parser, dependency, driver, SQL backend or Phase 6 changes required.

## 1. Findings

### [P2-1] Runtime predicate checks skip defaults — local

`native/resolver/src/resolved_graph/build/library/analysis.rs:622–624`, `analysis/runtime.rs:42–62`. In `test_native_postgresql_expression`, change `text:Text` to `text:Text default missing`. Snapshot analysis exits zero and resolution publishes JSON. Nested `{default missing}` and wrong-type `default 1` also passed with a second intent. The runtime branch bypasses callable checks, certifying invalid declarations. Share parameter validation before dispatch. Test both default forms and valid controls through analysis and graph resolution.

### [P2-2] Import accepts foreign validation owners — local

`native/resolver/src/resolved_graph/import.rs:314–316`, `import/expressions.rs:139–148`. Add `intent Other:Text requires IsLong($)` beside Label. Redirect Other’s `validation_owner` to Label. Import succeeds and both `$` views identify Label. Category checks miss structural ownership. Thread the enclosing declaration identity through expression linking. Require `E_GRAPH_FORMAT` for redirected edges and preserve both original identities on round-trip.

## 2. Invariant analysis

Reviewed query now passes. Distinct sibling providers preserved Text/Integer ownership across import.

## 3. Risks and next action

Hold Switch for both corrections and independent replay.
