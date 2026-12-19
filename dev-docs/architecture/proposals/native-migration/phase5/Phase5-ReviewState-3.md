# Phase 5 Switch — STATE-AXIS REVIEW

**Review object:** GARNS fc73ccb6b3962bafe1400138cd132e6daae86570..fdc9b3dae910a965c36571746b305fa32ad13517, `dev-docs/architecture/proposals/native-migration/phase5/result.gyld.py` DRAFT  
**Baseline:** GWZ ff1c8cb6d8bfa99589003d0b7cb666997febd4ba, member above. Verified both HEADs before and after.  
**Date:** 2026-12-20  
**Axis:** State, recovery and fail-closed publication. Fresh independent, adversarial, read-only, peer-blind review.

**Verdict: NO-GO** — two P2 findings block. One recurring architectural root and one new local defect.

## 0. Evidence base

Read workspace rules, architecture index, application requirements, purpose outcomes, Phase 4 verdict, Switch, candidate, prior State reports, remediation plan and committed README. Inspected remediation diff. Python 3.13 discovery passed eight Switch regressions and all 22 golden rows. Errors persisted in concepts (17/17), naming (3/9), templates (2/12) and PostgreSQL probe (9/15).

## Problem, requirement provenance, and scope

Owner requires Rust-only routing with consumer parity except parser-surface removals. Switch requires same-session publication and structural validation. Existing bindings reproduced failures. GARNS producer and importer corrections suffice without dependency, driver or Phase 6 changes.

## 1. Findings

### [P2-1] Incomplete publication — recurring architectural root

`native/resolver/src/resolved_graph/build/application.rs:121–143` rejects `query q(){select {Rows}}` added after `resource Rows of R {identity(id) supplied unique(id)}` in `world App {record R {id:Text} …} create App as app build mainBuild {world app}`. Analysis exits zero, `from_documents` raises `E_GRAPH_UNSUPPORTED`. Publish checked members and dependencies. Require live/imported parity and passing consumer suites.

### [P2-6] Invalid constraint structure accepted — new local

`resolved_graph/import.rs:723–748` validates generic tree shape only. Without the query, change serialized `unique_clause` child 2’s kind from `path_list` to `unique_clause`. `from_graph_json` exposes a constraint missing its required path list (`grammar.lark:126`). Validate clause child structure before exposure. Accept original and reject mutation.

## 2. Invariant analysis

| ID | Fresh reviewer replay |
|---|---|
| P2-1 | Open. Resource round-trips, query fails. |
| P2-5 | Closed. Reversed clauses return `E_GRAPH_FORMAT`. Original order survives. |

Cache damage, import locations and huge integers passed again.

## 3. Risks and next action

Keep Switch blocked pending complete publication and importer correction. No new architectural root.
