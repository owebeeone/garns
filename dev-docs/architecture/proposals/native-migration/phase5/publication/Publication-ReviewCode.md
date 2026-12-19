# GARNS Phase 5 publication — CODE-AXIS REVIEW

**Review object:** `dev-docs/architecture/proposals/native-migration/phase5/publication/result.gyld.py`, DRAFT  
**Baseline:** GWZ `80d97505e5930c9d821514a0d20c61c770d31247`, GARNS `164ae88cf9cb7ae322425d138401bac2af3ad730..dc9bc7010cd631535cac236214188e688825affb`. Verified before and after.  
**Date:** 20 December 2026  
**Axis:** Code. Independent, adversarial, peer-blind, read-only.

**Verdict: NO-GO** — two P2 findings.

## Surface

Read committed README and ran all four help screens first. Simulated maturin build, uv install, `python -m garns analyze`, proposal removal and uv uninstall. Installation requires README. Verb placement and lifecycle coherent. Required paths except analyze defaults to main.garns. Human diagnostics, 30-second parse timeout, pending allowed, JSON, cache, tree and proposal writing off.

## 0. Evidence base

Read workspace rules, architecture index, application requirements, outcomes, Switch, previous verdict, publication contract and cited Rust paths. Prebuilt CPython 3.13 discovery passed 69 tests across graph_publication, switch_goldens, switch_review and four historical consumer suites.

## Problem, requirement provenance, and scope

Owner authorized native producer, transport and bindings to close P2-5. NativeFacts and Switch require selected dependencies and structural validation. Both failures admit native repairs without external, parser or backend changes.

## 1. Findings

### [P2-1] External view closure incomplete — architectural

`native/resolver/src/resolved_graph/build/publication.rs:374–387` materializes missing external resources only. In `test_graph_publication.py` external DATA case, add `public view V of Row {key(id) select {from Rows show id=row.id}}` inside Data and select `d.V`. Snapshot analysis exits zero, resolve raises `E_GRAPH_UNSUPPORTED: missing selected relation`. Publish provider closure including views. Assert live/imported V, row and Rows identities.

### [P2-2] Validation owner unchecked — local

`import/expressions.rs:140–149` checks category alone. Add `intent Other:Text requires IsLong($)` to SQL test. Copy one validation_owner into the other. Import succeeds and Other reports Label. Require enclosing declaration identity and regression-test rejection.

## 2. Invariant analysis

Original query, inherited resources, naming and SQL examples pass. Provider composition still fails.

## 3. Risks and next action

Repair both and repeat independent review. Hold Switch.
