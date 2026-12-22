# CombinedRuntime — STATE-AXIS REVIEW 3

**Review object:** DRAFT `phase5/relationships/combinedruntime.gyld.py`, GARNS `0564225395e48116142cabad9c9156d77be9d6ef`, GWZ `be9c032e5a79df9e7363fffe9c23d3d2c147a2db`.
**Baseline:** GARNS `dbb499d`, GWZ `2de99e5`. Focused committed diff from GARNS `e57f8ee`.
**Date:** 2026-12-22 AEDT
**Axis:** Checked state, resource identity and graph recovery. Independent, adversarial, read-only. No reliance on the concurrent review. Filed verbatim by the lane owner.

**Verdict: NO-GO** — one local P2 remains, with no new architectural root cause.

---

## 0. Evidence base

Verified both heads before and after. Read prior reviews, `CombinedRuntime-RemPlan-2.md`, importer changes and `runtime_parity.rs` 470–652. Ran isolated installed Python snapshots, both reports, live graphs, JSON round-trips and mutation probes. Logs recorded 255 installed and 1,235 unit passes, Rust still running and 26 application assertion failures.

## Problem, requirement provenance, and scope

Owner requested combined runtime parity and equivalent live/imported checked graphs. The remediation explicitly includes preserving provider identity. The remaining failure concerns new importer logic within authorized Rust graph handling and synthetic tests. Parser, SQL, dependencies and historical expectations remain untouched. No additional infrastructure required.

## 1. Findings

### [P2-2] Qualified existential lookup ignores shared members

`native/resolver/src/resolved_graph/import.rs:1912–1926,1965–1970`. Initial lookup considers shared providers. Qualified suffix lookup considers only direct members.

```garns
module M {
 public record Link {id:Text}
 public resource Links of Link {identity(id) supplied}
}
create M as m
world Demo {
 record Item {id:Text}
 resource Items of Item {identity(id) supplied}
 module A {public shared inherit m}
 create A as a
 query find(){select {Items as i where exists a.Links e where true}}
}
create Demo as demo
build mainBuild {world demo}
```

Both reports pass without diagnostics and live serialization succeeds. Importing unchanged JSON fails `E_GRAPH_FORMAT: redirected existential source`. The published provider is `m.Links`. An explicit alias inside A works.

Apply bounded shared-provider lookup to each qualified component step, preserving direct-member precedence and rejecting ambiguous or redirected edges. Require this exact case to round-trip and reject mutation to Items.

## 2. Invariant analysis

| Prior ID | Replay and closure |
|---|---|
| P2-1 | Closed. Both shadowing cases rejected and renamed controls round-tripped. |
| P2-2 | Partial. Original direct, ancestor, qualified and same-name sibling controls passed. All four redirects failed correctly. Shared qualified case remains. |
| P2-3 | Closed. Both reordered host calls round-tripped and duplicate labels failed import. |

Both original object-key alias comparisons round-tripped.

## 3. Risks and next action

Record the unresolved local provider lookup defect and apply the review-loop remediation limit. Overall Phase 5 remains open.
