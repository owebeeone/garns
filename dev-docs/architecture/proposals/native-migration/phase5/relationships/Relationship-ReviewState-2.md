# Relationship publication — STATE-AXIS REVIEW

**Review object:** GARNS 195f92b0ef0989faf10437e3c75d6b38f2b6e3eb, phase5/relationships/result.gyld.py DRAFT  
**Baseline:** GARNS b4605fb8b2494f46688ffdb2d71b8b0f12f7b91a, GWZ 0339000c81a2b5f66baa3d1a0ac48f07a3a311d2. Root files and committed diffs. Both heads verified twice.  
**Date:** 2026-12-21  
**Axis:** State and reconstruction. Independent, adversarial, read-only, peer-blind. Filed verbatim by lane owner.

**Verdict: NO-GO** — one new local P2.

## Prior-finding closure table

| ID | Disposition claimed | Verified on corrected tree | Status |
|---|---|---|---|
| State P2-1 | Inspect aliases | Stripped Parent rejected | Closed |
| Code P2-1 | Admit resource aliases | Both spellings round-trip | Closed |
| State P2-2 | Filter modifiers | Neither name creates properties | Closed |
| Code P2-2 | Filter modifiers | Both names publish | Closed |

## Changed-range analysis

Since 224b063 only planned guards, modifier filtering, regressions and evidence changed. The new finding concerns original import validation.

## 0. Evidence base

Read workspace instructions, architecture index, Switch, checkpoint, draft, prior reports and remediation. All 78 prescribed unittest cases passed.

## Problem, requirement provenance, and scope

Owner requires live/imported relationship parity. Checked edges previously failed publication. Local retention, bindings, transport and validation suffice. Parser, backend and dependencies remain untouched.

## 1. Findings

### [P2-1] Import permits split identity types

`resolved_graph/import.rs:918–934` validates each edge independently. Using checkpoint constants, publish `"world App {"+ROWS+"record Child {parent:identity[Rows] inverse a other:identity[Rows] inverse b}}"+ROOT`. Copy parent’s declared-type node under `n-000000000000001f` and redirect only parent’s declared-type reference there. Import succeeds. Both inverse fields retain identical resource identity but declared-type identity equality changes from true to false, violating Contract.model sharing. Reject conflicting type IDs per resource. Test this mutation and intact sharing.

## 2. Invariant analysis

Checkpoint plain, modified, Text and component cases agreed across snapshot, source and restored routes. Cycles, distinct instances and direct malformed references passed regression checks.

## 3. Risks and next action

Correct the local importer invariant before acceptance. Overall Switch remains unassessed.
