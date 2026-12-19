# Phase 4 selected analysis — CODE-AXIS REVIEW

**Review object:** GARNS 8b0e2ce97be49dd0d8ea03aa5b2b53a8d1661339, `dev-docs/architecture/proposals/native-migration/phase4/result.gyld.py`, draft  
**Baseline:** GARNS 810ca1ecaf53aafada57817792f6509bfd694e1e, GWZ a43709170fb29238a9d4749e6e8574022deca6a4. Both HEADs verified unchanged before and after.  
**Date:** 2026-12-19  
**Axis:** Code. Independent, adversarial, read-only, peer-blind. Filed verbatim by lane owner.

**Verdict: NO-GO** — two local P2 findings. I pre-commit to GO on a revision resolving both as specified.

## 0. Evidence base

Read workspace instructions, architecture README, application requirements, outcomes, Targets, bindings verdict, result, prior Code review, remediation plan and `git diff bd21a9c HEAD -- native tests`. Prebuilt extension passed 14 selected and 21 library tests. Both probes below returned exit 0 and complete true. Append `create App as app build mainBuild {world app}`.

## Problem, requirement provenance, and scope

Owner requested Rust selected analysis and generic bases. Targets and CompleteVsPassed forbid verified failures. Local Rust walk and test corrections suffice. No infrastructure prerequisite, external edits or public switch required.

## 1. Findings

### [P2-1] Identity removal skips external dependencies

`analysis/calls.rs:399–411` records usage without scheduling the relation and owner as `analysis.rs:494–507` does.

`module D {public record R {id:Missing} public resource Rows of R {identity(id) supplied}} create D as d world App {operation deleteRow(r:identity[d.Rows]) {effects {remove r}}}`

Inventory is empty. Share dependency scheduling across reads and removals. Require blocked coverage and no proposals, then an accessed inventory entry with Text.

### [P2-2] Recursive views verify themselves

`analysis/calls.rs:232,340–342`, `analysis.rs:214`. Visited suppression misses dependency cycles prohibited by `tests/test_collections.py:140–143`.

`world App {record R {id:Text} view V of R {key(id) select {from V as r show id=r.id}} query q() {select {V}}}`

Detect cycles before coverage. Reject self and mutual cycles while accepting acyclic chains.

## 2. Invariant analysis

| Prior issue | Closure |
|---|---|
| Code P2-1 | Direct query fixed. Removal remains above. |
| Code P2-2 | Private denied, public accepted. |
| Code P2-3 | Projection, filter and key probes closed. Cycles remain above. |
| Owner identity | Two-level inheritance retained distinct instances and only one accessed. |

## 3. Risks and next action

Correct both traversal gaps and rerun focused review before advancing.
