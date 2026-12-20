# Relationship publication — CODE-AXIS REVIEW

**Review object:** GARNS 224b06335ef77b2475bc14aa7498efc0929525ae, phase5/relationships/result.gyld.py DRAFT  
**Baseline:** GARNS b4605fb8b2494f46688ffdb2d71b8b0f12f7b91a, GWZ 0f9d867873ee6ca9cfb2cd4ce1805ab9c26b5831. Git diff and root sources. Both heads verified twice.  
**Date:** 2026-12-21  
**Axis:** Code and API surface. Independent, adversarial, read-only, peer-blind. Filed verbatim by lane owner.

**Verdict: NO-GO** — two local P2 findings.

## 0. Evidence base

Read resolved_graph/{__init__,api}.py cold, workspace rules, architecture index, migration Review/Switch, checkpoint Findings, DRAFT, producer and importer. All 75 prescribed unittest cases passed. Additional in-memory probes used test_graph_publication constants.

## Problem, requirement provenance, and scope

Owner requires checked identity fields, inverse and deletion properties across live and imported graphs. Checkpoint failures justify retaining selected edges and extending transport, readers and tests. Local fixes suffice. Parser, backend and dependencies remain reference-only.

## 1. Findings

### [P2-1] Resource aliases break reimport

`resolved_graph/import.rs:899–911` excludes resource targets. Use `"world App {"+ROWS+"alias Target=Rows record Child {parent:identity[Target] inverse kids}}"+ROOT`. Analysis completes and live relationship links Rows. `from_graph_json(graph.to_json())` raises `invalid completed alias target category`. This preexisting restriction directly blocks relationship round-trip. Accept structurally valid resource aliases and test both field spellings, target identity and inverse index after import.

### [P2-2] Field names mistaken for modifiers

`build/library/analysis.rs:883–919` scans every child by first token. Replace checkpoint `parent` with `inverse` or `deletion`. Analysis completes with a phantom empty property. Publication rejects the static path. Retain properties from actual modifier nodes. Test both legal names with absent properties live and imported.

## 2. Invariant analysis

Checkpoint cases, dotted paths, optional modifiers, cycles, separate instances, identity-type aliases and corruption tests passed. Documented accessors were discoverable.

## 3. Risks and next action

Correct both local failures and repeat focused review.
