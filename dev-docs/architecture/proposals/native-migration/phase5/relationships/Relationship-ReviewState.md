# Relationship publication — STATE-AXIS REVIEW

**Review object:** GARNS 224b06335ef77b2475bc14aa7498efc0929525ae, `dev-docs/architecture/proposals/native-migration/phase5/relationships/result.gyld.py` draft and implementation  
**Baseline:** GARNS b4605fb8b2494f46688ffdb2d71b8b0f12f7b91a, GWZ 0f9d867873ee6ca9cfb2cd4ce1805ab9c26b5831. Read committed diff and root files. Both heads verified unchanged.  
**Date:** 2026-12-21  
**Axis:** State and reconstruction. Independent, adversarial, read-only. Parallel review excluded. Filed verbatim by lane owner.

**Verdict: NO-GO** — Two local P2 findings. I pre-commit to GO on a revision resolving both as specified.

## 0. Evidence base

Read workspace rules, architecture index, Switch checkpoint Findings, draft Contract, Rust retention, linking and import, and publication tests. All 75 permitted unittest cases passed. Ran additional in-memory probes.

## Problem, requirement provenance, and scope

The owner requested live and imported relationship parity after checked fields failed publication. Retaining resolved edges and reconstructing inverse indexes locally addresses that failure within authorized graph, binding, transport and test boundaries. No parser, backend or dependency prerequisite.

## 1. Findings

### [P2-1] Alias bypasses mandatory relationship validation

`resolved_graph/import.rs:916–934` checks only direct identity types. Export the alias regression, change `parent.view` to `field` and replace details with just `declared_type` referencing `Parent`. Import succeeds. The alias targets identity yet `relationship_target` is absent and `Rows.inverse_fields()` empty. Reject stripped relationships through aliases too. Test this mutation and intact alias round-trip.

### [P2-2] Field names become properties

`build/library/analysis.rs:883–920` retains preexisting text-based analysis artifacts. Replace checkpoint `parent` with `inverse` or `deletion`, without modifiers. Analysis completes with an empty property. New linking rejects publication with `E_GRAPH_UNSUPPORTED`. Extract properties from actual modifier nodes. Verify both names publish absent properties live and restored.

## 2. Invariant analysis

Both original checkpoint variants resolved identically through snapshot and source routes. Cycles, distinct instances and direct malformed references passed regression checks.

## 3. Risks and next action

Correct both local defects and rerun the focused gate. Overall Switch remains unassessed.
