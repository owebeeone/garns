# GARNS Phase 5 publication — CODE-AXIS REVIEW

**Review object:** `dev-docs/architecture/proposals/native-migration/phase5/publication/result.gyld.py`, DRAFT  
**Baseline:** GWZ `fd9445eb5c28673ee3b67c96e08a64a1b69092b8`, GARNS `164ae88cf9cb7ae322425d138401bac2af3ad730..501d2ce2f0ef2222ed5237df0c28e9e63c08bbd7`. Verified before and after.  
**Date:** 20 December 2026  
**Axis:** Code. Independent, adversarial, peer-blind, read-only.

**Verdict: NO-GO** — one local P2.

## Surface

Read committed README and all four help screens first. Simulated maturin build, uv install, analyze, proposal removal and uninstall. Install and uninstall require README. Commands and lifecycle coherent. Paths required except analyze defaults to main.garns. Human diagnostics, pending allowed, parse timeout 30 seconds, cache, JSON, tree and proposal writing off.

## 0. Evidence base

Read workspace rules, architecture index, application requirements, outcomes, Switch, verdict, publication contract, prior Code report and remediation. Prebuilt CPython 3.13 discovery passed nine publication tests and the golden matrix.

## Problem, requirement provenance, and scope

Owner requires equivalent checked native and imported graphs after consumer failures. Switch requires structural owner validation. Local importer repair needs no parser, dependency or backend change.

## 1. Findings

### [P2-3] Foreign callable parameter accepted — local

`native/resolver/src/resolved_graph/import/expressions.rs:119–129` accepts arbitrary declaration references. `import.rs:394` checks parameter lists only. Add `predicate Other(text:Text)=length(text)>2` alongside IsLong in `test_redirected_input`, keeping one intent. Copy the second name expression’s referenced_declaration into the first. Import succeeded. IsLong’s body now references Other’s parameter, confirmed by identity comparison. Reject foreign callable-local parameter references structurally. Regression-test rejection and unchanged valid identities.

## 2. Invariant analysis

| Prior | Retest |
|---|---|
| P2-1 closed | `test_external_view_provider` preserved shared row and Rows identities across both views. |
| P2-2 closed | `test_redirected_input` rejected redirected validation owner. |

Reviewed query and named runtime arguments passed.

## 3. Risks and next action

Repair P2-3 and repeat independent review. Broader selected-query limitations and scheduler gaps remain. Hold Switch.
