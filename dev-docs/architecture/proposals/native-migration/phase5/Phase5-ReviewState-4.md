# Phase 5 Switch — STATE-AXIS REVIEW

**Review object:** GARNS fc73ccb6b3962bafe1400138cd132e6daae86570..a162bb2d0859a3a2ad858630f8f2a508193950e5, `phase5/result.gyld.py` DRAFT  
**Baseline:** GWZ 107e743b3bac727693449951f3b4d2490717145a, member above. Both HEADs verified unchanged before and after.  
**Date:** 2026-12-20  
**Axis:** State, focused independent, adversarial, read-only, peer-blind re-verdict.

**Verdict: NO-GO** — one recurring architectural P2 remains. No new architectural root.

## 0. Evidence base

Read `Phase5-RemPlan-3.md` and remediation diff. Python 3.13 discovery passed all nine `test_switch_review.py` tests. Independently replayed both open counterexamples.

## Problem, requirement provenance, and scope

Owner requires Rust-only production routing with consumer parity. Switch requires structural validation and same-session publication. Local importer correction stays within GARNS. External dependencies, drivers and Phase 6 remain outside scope.

## 1. Findings

### [P2-1] Incomplete publication — recurring architectural root

`native/resolver/src/resolved_graph/build/application.rs:121–143` rejects `query q(){select {Rows}}` after `resource Rows of R {identity(id) supplied unique(id)}` in `world App {record R {id:Text} …} create App as app build mainBuild {world app}`. Analysis exits zero. `from_documents` raises `E_GRAPH_UNSUPPORTED`, preventing consumer inspection. Publish checked members and dependencies. Require live/imported parity and passing affected consumer suites.

## 2. Invariant analysis

| ID | Replay |
|---|---|
| P2-1 | Open. Query publication still fails. |
| P2-6 | Closed. Original constraint imports. Replacing child 2’s `path_list` with `unique_clause` returns `E_GRAPH_FORMAT`. Token, comparison and Boolean operator regressions pass. |

## 3. Risks and next action

Hold Switch for owner disposition of the publication redesign under the review cap.
