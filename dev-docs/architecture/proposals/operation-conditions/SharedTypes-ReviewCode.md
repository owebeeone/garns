# SharedTypes — Code-AXIS REVIEW

**Review object:** 2d80e0a0e65edc5ee9b8b6a1f224561e626fb54c, `shared-types.gyld.py` DRAFT  
**Baseline:** GARNS 241b0d9, `git diff` and snapshot  
**Date:** 2026-12-26  
**Axis:** Interfaces and compatibility. Independent, adversarial, read-only, peer-blind. Filed verbatim by lane owner.

**Verdict: NO-GO** — two P2 findings.

## 0. Evidence base

`git rev-parse HEAD` matched twice. Read architecture README, operators Contract/Gates, SharedTypes rules, `test_native_shared_types.py` 1–142, native diff. Ran synthetic `resolve_application_sources` → `from_graph_json` probes.

## Problem, requirement provenance, and scope

Owner requested cross-module identities, round trips, both example reruns and review. Consumer-local lookup lost lexical ownership. GARNS publication, import, tests and evidence suffice. Dependencies remain reference-only.

## 1. Findings

### [P2-1] Alias replay uses literal prefix

`import/enums.rs` 120–144. Change imported-vocabulary test to `import "common" as C` and use `C.Shared.Stage.Ready` with corresponding fields. Export succeeds, import reports mismatched variant. Resolve aliases to lexical owners from graph evidence. Require round trip and reject redirection.

### [P2-2] Enum uniqueness ignores file

`import/enums.rs` 24–30. Import two files exporting `Shared.Stage` as A and B. Fields `A.Shared.Stage`, `B.Shared.Stage` trigger invalid static owner on import. Include defining file in uniqueness and lookup. Test distinct identities after import.

## 2. Invariant analysis

Aliased arithmetic and cyclic signatures round-tripped.

## 3. Risks and next action

Repair both importer cases and rerun focused checks.
