# Relationship publication — CODE-AXIS REVIEW

**Review object:** GARNS 195f92b0ef0989faf10437e3c75d6b38f2b6e3eb, phase5/relationships/result.gyld.py DRAFT  
**Baseline:** GARNS b4605fb8b2494f46688ffdb2d71b8b0f12f7b91a, GWZ 0339000c81a2b5f66baa3d1a0ac48f07a3a311d2. Root files and Git diffs. Heads verified twice.  
**Date:** 2026-12-21  
**Axis:** Code and API surface. Independent, adversarial, read-only, peer-blind. Filed verbatim by lane owner.

**Verdict: NO-GO** — two local P2 findings.

## Prior-finding closure table

|ID|Claim|Replacement reviewer replay|Status|
|---|---|---|---|
|Code P2-1|Fixed|Both resource alias spellings round-trip|Closed|
|State P2-1|Fixed|Stripped alias rejected|Closed|
|Both P2-2|Fixed|Both keyword names retain absent properties|Closed|

## Changed-range analysis

Since 224b063 only modifier filtering, alias validation, regressions and evidence changed. New findings concern original linking checks.

## 0. Evidence base

Read API docs cold, rules, index, Switch, checkpoint, draft, original reviews, remediation, producer, bindings and importer. All 78 prescribed tests passed. Ran in-memory probes.

## Problem, requirement provenance, and scope

Owner requested live/imported identity and property parity. Checkpoint failures justify retaining checked edges and extending transport. Local importer fixes suffice. Parser, backend and dependencies remain reference-only.

## 1. Findings

### [P2-1] Foreign-world relationships accepted

`import.rs:918–929`. Add `record Child {parent:identity[Rows] inverse kids}` to shared App in `test_native_application_graph.py:246–253`. Swap both parent nodes’ details. Import succeeds. Both targets now belong outside their respective world closures. Validate target membership respecting shared providers. Reject this swap and retain intact controls.

### [P2-2] Duplicate applied identity accepted

Same location. Add `other:identity[Rows]` to checkpoint Child. Clone identity declaration under `n-0000000000000000`, redirect only other’s declared_type. Import exposes distinct type identities for one target, violating draft Contract.model. Require one applied identity per resource and reject this mutation.

## 2. Invariant analysis

Checkpoint variants, aliases, separate creations and inverse ordering passed. Accessors were discoverable.

## 3. Risks and next action

Return both local findings for owner disposition at the review cap.
