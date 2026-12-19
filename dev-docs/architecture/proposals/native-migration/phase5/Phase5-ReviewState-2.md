# Phase 5 Switch — STATE-AXIS REVIEW

**Review object:** GARNS fc73ccb6b3962bafe1400138cd132e6daae86570..22f4b0182d470103eb22963a1ac5f97f3dd6a407, `dev-docs/architecture/proposals/native-migration/phase5/result.gyld.py` DRAFT  
**Baseline:** GWZ afa1950084bbdc8988f795609dda2bc4c39bbb41, member above. Both HEADs verified unchanged before and after.  
**Date:** 2026-12-20  
**Axis:** State, recovery and fail-closed behavior. Fresh independent, adversarial, read-only, peer-blind review.

**Verdict: NO-GO** — two P2 findings block. One existing architectural root and one new local defect. No new architectural root.

## 0. Evidence base

Read workspace instructions, architecture README, application requirements, purpose outcomes, Switch, Phase 4 verdict, candidate, prior State report and remediation plan. Inspected committed diff, native loader, snapshot validator, graph producer/importer, Python CLI and proposal writer. Prebuilt Python 3.13 discovery passed `test_switch_review.py` (6) and `test_switch_goldens.py` (22 rows). Consumer errors persisted in concepts graph (17/17), templates (2/12), PostgreSQL probe (9/15) and target naming (3/9). Ran synthetic in-memory probes.

## Problem, requirement provenance, and scope

The owner requires Rust-only production semantics with preserved consumer contracts, except explicit parser-surface removals. Switch and NativeFacts require same-session publication and structurally validated imports. Existing bindings reproduce both failures. GARNS producer and importer corrections suffice without dependency changes, driver work or Phase 6 deletion.

## 1. Findings

### [P2-1] Incomplete graph publication — existing architectural root

`native/resolver/src/resolved_graph/build/application.rs:145–217` still rejects selected members. Add `query q(){select {Rows}}` after the previous reproduction’s resource inside `world App {record R {id:Text} resource Rows of R {identity(id) supplied unique(id)}} create App as app build mainBuild {world app}`. Analysis exits 0. `from_documents` raises `E_GRAPH_UNSUPPORTED`. Consumers cannot inspect the accepted application. Publish checked members and their dependencies from the same session. Require live/imported query and resource parity and passing consumer suites.

### [P2-5] Imported constraints can reverse authored order — new local defect

`native/resolver/src/resolved_graph/import.rs:158–174` validates individual clauses independently. `garns/resolved_graph/api.py:172–173` requires authored order. Add `x:Text` and `unique(x)` after the corresponding field and constraint above, without the query. Reverse only the serialized resource constraints sequence. `from_graph_json` exposes columns `[91, 80]`. Reject overlapping or backwards sibling spans before publication. Test original and reversed sequences.

## 2. Invariant analysis

Fresh replacement reviewer independently repeated prior counterexamples.

| ID | Closure evidence |
|---|---|
| P2-1 | Open. Original Rows constraint now round-trips. Query and consumer failures remain. |
| P2-2 | Closed. Cached B→A mutation preserves failure. Loader lines 58–78 verify checksum before decoding. |
| P2-3 | Closed. Missing and invalid UTF-8 imports retain line two and `E_IMPORT_LOAD`. |
| P2-4 | Closed. Original Huge equals `10**5000-1`. CLI regression preserves numeric digits. |

Duplicate normalized CST paths were rejected. Interrupted cache writes fail checksum and trigger parsing.

## 3. Risks and next action

Partial cache entries can remain cold because writes use exclusive creation. Merge the blocking corrections and repeat the Switch gate.
