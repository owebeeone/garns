# Inspection remediation 2 — STATE-AXIS REVIEW

**Review object:** `inspectionedges.gyld.py`, GWZ `5bc3c4b8dd9d3c639174527cb244929af9e4fa86`, garns `65d84a2ea3cf3ea7694fb34afd66c15d0686bfae`  
**Baseline:** GWZ `c9f6ece4416494abc6454578044c165c0188f56c`, garns `0df24f2baf0538bbf541ce03315c213ece357626`, git show/diff  
**Date:** 2026-12-24 AEDT  
**Axis:** State. Independent, adversarial, read-only. No reliance on parallel review. Filed verbatim by lane owner.

**Verdict: NO-GO** — one existing P2 remains open.

## 0. Evidence base

Verified tuples and pins twice. Read remediation plan, Edges criteria, probe and selection-test diff. Replayed synthetic cases through the rebuilt release binary.

## Problem, requirement provenance, and scope

Owner requires reliable private inspection. Resource relationships require evidence independently of row declarations. A local probe correction suffices. Compiler and dependencies remain reference-only.

## 1. Findings

### [P2-4] Resource inspection still depends on a row declaration

`inspect_selection.rs:181–183` returns before inspecting target fields when `of` is absent. In the new resource-body regression replace the resource with

```garns
public resource Rows {identity Text identity owner: right.Rows}
```

The check completes successfully with empty references despite only left being reachable. Optional spelling behaves identically. The inventory silently accepts the stray owner. Guard only row traversal on shape presence. Repeat both qualifiers and owners without `of`, requiring one reference and `E_REFERENCE_FAMILY` for right.

## 2. Invariant analysis

| Prior | Closure |
|---|---|
| P2-1–3 | Remain closed |
| P2-4 | Original typed-row replay passes all four combinations. Rowless variant fails. |

Passed 1,512 combined, 317 isolated, 53 Rust and both seven-test public runs. All 1,158 dry IDs byte-match retained discovery and pass.

## 3. Risks and next action

Correct the existing local omission. Retirement remains separately blocked by diagnostic fidelity, mixed assertions and tooling consumers.
