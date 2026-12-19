# Phase 5 publication — STATE-AXIS REVIEW

**Review object:** GARNS `164ae88cf9cb7ae322425d138401bac2af3ad730..501d2ce2f0ef2222ed5237df0c28e9e63c08bbd7`, `phase5/publication/result.gyld.py` DRAFT  
**Baseline:** GWZ `fd9445eb5c28673ee3b67c96e08a64a1b69092b8`, GARNS above. Both HEADs verified unchanged before and after.  
**Date:** 2026-12-20  
**Axis:** Independent adversarial, read-only, peer-blind State review.

**Verdict: NO-GO** — two local P2 findings.

## 0. Evidence base

Read workspace rules, architecture index, committed README, application requirements, purpose/outcomes, Switch, verdict, publication draft, remediation plan, prior State report, runtime.rs and importer sections below. Python 3.13 discovery passed nine publication tests and the golden matrix. Ran in-memory corruption and consumer probes.

## Problem, requirement provenance, and scope

The owner requires equivalent live/imported checked graphs following query publication failure. Switch requires structural validation before exposure. Both defects admit impossible graph structures. Local Rust importer fixes suffice without semantic replay, parser, dependency, driver, backend or Phase 6 changes.

## 1. Findings

### [P2-3] Foreign callable parameters accepted — local

`resolved_graph/import.rs:383–415`, `import/expressions.rs:119–129`. Extend `test_redirected_input` with `predicate IsShort(text:Text)=length(text)<4` and use `IsShort($)` for Other. Redirect IsShort’s `text` expression to IsLong’s parameter. Import succeeds. PostgreSQL lowering fails `no SQL name mapping for text`. Validate callable-local parameter references against their enclosing callable’s parameter identities. Test rejection with `E_GRAPH_FORMAT` and unchanged lowering for both controls.

### [P2-4] Structural view bypasses input validation — local

`import/expressions.rs:118`, `build/publication.rs:356`. Remove a `$` expression’s `validation_input` payload and set `view` to `structural`. Import succeeds. Lowering fails `unsupported expression syntax validation_input`. Require validation-input syntax to carry the corresponding owned view. Test rejection and intact round-trip.

## 2. Invariant analysis

|Inherited ID|Fresh replacement reviewer replay|
|---|---|
|P2-1|Closed. Direct/nested missing and integer defaults failed analysis and resolution with one/two intents.|
|P2-2|Closed. Redirected `$` rejected `E_GRAPH_FORMAT`.|

Reviewed query and shared provider controls passed.

## 3. Risks and next action

Hold Switch pending both importer corrections and independent replay.
