# SourceBindings — CODE-AXIS REVIEW 3

**Review object:** DRAFT `phase5/relationships/sourcebindings.gyld.py`, GARNS `2fe2535904ad62b0137131cdcb0d37acbddf1a86`, GWZ `832477506f8ecd0160e1beb170eb0ec9e98ce1c8`  
**Baseline:** GARNS `27caf14`, GWZ `e7387a7`, committed diffs with focused review since `8047329`.  
**Date:** 2026-12-22 AEDT  
**Axis:** Publication, engine call graph and import compatibility. Independent, adversarial, read-only. No reliance on the concurrent review. Filed verbatim by the lane owner.

**Verdict: NO-GO** — one local P2 remains. No new architectural root cause.

## 0. Evidence base

Verified both HEADs before and after. Read controlling DRAFT, combined verdict, previous reports, both remediation plans, production changes, `source_bindings.rs` 1–311 and `runtime_parity.rs` 470–652. Ran isolated installed Python snapshots, check, analyze, live serialization, JSON import and single-edge mutations. All 35 supplied cases round-tripped byte-identically. Logs showed 255 installed and 1,235 unit passes, Rust still running and 26 application failures.

## Problem, requirement provenance, and scope

Owner requested preserving checked existential source bindings and independently validating resource identity on import. The existing engine and published graph supply the necessary evidence for this remaining importer correction. No parser, SQL, dependency or expectation changes required. The uncovered combination has no demonstrated prior successful import.

## 1. Findings

### [P2-6] Shared traversal cannot cross from detached to inventoried providers

`native/resolver/src/resolved_graph/import.rs:1853–1873,1926–1952,2070–2098`. `SourceIndex::candidate` fixes the inventory for every sharing step, although the receiver and its provider can occupy different inventories.

Using `source_bindings.rs`’s scaffold, call:

```rust
graph(
    "module N {public shared inherit m} create N as x",
    "shared inherit m",
    "x.Links",
)
```

Both reports pass. Live serialization retains `x.m` and `m.Links`. Unchanged import fails `E_GRAPH_FORMAT: redirected existential source`. The world inventories `m.Links`, while `x` remains detached. Removing the world share restores recovery. Replacing it with `module D {public shared inherit m} create D as d` reproduces the failure.

Follow the published provider into its applicable inventory, preserving identity and ambiguity checks. Require both cases, transitive sharing, intact round-trips and sibling redirect rejection.

## 2. Invariant analysis

| Prior Code ID | Independent replay | Closure |
|---|---|---|
| P2-1 | World aliases to detached shares and aliases | Closed |
| P2-2 | Detached inherited creations and aliases | Closed |
| P2-3 | Opposite intermediate visibility and swaps | Closed |
| P2-4 | Both inventoried visibility orders and distinct-member marker redirect | Closed |
| P2-5 | Equivalent resource and component aliases, both orders and wrong targets | Closed |
| Combined Code P2-6 / State P2-2 | File aliases, nested creations and qualified shares | Closed |

Visited scopes bound traversal. Provider-label collisions recovered in both read orders.

## 3. Risks and next action

The bounded remediation rounds are exhausted. Escalate the remaining importer defect for disposition. Phase 5 remains open.
