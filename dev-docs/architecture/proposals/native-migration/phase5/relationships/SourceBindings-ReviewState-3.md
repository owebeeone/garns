# SourceBindings 3 — STATE-AXIS REVIEW

**Review object:** DRAFT `phase5/relationships/sourcebindings.gyld.py`, GARNS `2fe2535904ad62b0137131cdcb0d37acbddf1a86`, GWZ `832477506f8ecd0160e1beb170eb0ec9e98ce1c8`  
**Baseline:** GARNS `27caf14`, GWZ `e7387a7`, committed diffs including remediation since `8047329`.  
**Date:** 2026-12-22 AEDT  
**Axis:** Checked provider state and JSON recovery. Independent, adversarial, read-only. No reliance on concurrent review. Filed verbatim by the lane owner.

**Verdict: NO-GO** — one local P2 finding. Both prior State findings closed.

## 0. Evidence base

Verified both HEADs before and after. Read workspace rules, architecture index, DRAFT, combined verdict, prior reports and remediation plans, engine alias retention, importer and publication changes, `source_bindings.rs` 1–311 and `runtime_parity.rs` 470–652. Ran installed isolated snapshots, both reports, serialization, import and mutations. Logs showed 255 installed and 1,235 unit passes, Rust still running and 26 application assertion failures.

## Problem, requirement provenance, and scope

The owner requested preserving checked existential source identity and validating independent resource edges. The remaining failure combines supported forms without evidence of previous successful import. Existing alias links offer a localized Rust publication and validation remedy. No parser, SQL, dependency or expectation changes required.

## 1. Findings

### [P2-1] World-owned receivers lose terminal alias selection within one provider

`build/library/analysis/runtime/query.rs:186–204` skips terminal alias capture for world-owned receivers. `import.rs:1938–1947,2096–2098` can only filter by owner, then rejects distinct targets.

In `source_bindings.rs`’s scaffold add `public resource Others of Link {identity(id) supplied}` inside M. Use prefix `module B {public alias m.Links as L} create B as b module C {public alias m.Others as L} create C as c`, members `module N {public shared inherit b shared inherit c} create N as x`, source `x.L`.

Both reports pass. Reversing visibility switches the live resource from `m.Links` to `m.Others`. Both component markers point to `m.M`. Both unchanged imports fail `E_GRAPH_FORMAT: redirected existential source`. Removing the private share or forwarding both aliases to Links restores recovery.

Retain and validate the checked terminal alias independently of the resource. Require both orders to round-trip and reject sibling swaps.

## 2. Invariant analysis

| Prior finding | Independent replay |
|---|---|
| State 2 P2-1 | Closed. Both colliding shapes, reversed reads and renamed controls passed. |
| State 2 P2-2 | Closed. L, Ref, w and via passed both orders. |
| State 1 P2-1/P2-2 | Closed. World aliases, inherited creation and aliases passed. |
| CombinedRuntime Code P2-6 / State P2-2 | Closed. Detached aliases and qualified shares passed. |

All 35 supplied cases round-tripped. Resource swaps and intermediate `x.b` to `x.c` redirect failed. Traversal remains bounded.

## 3. Risks and next action

Record the unresolved selection gap at the bounded review limit. Phase 5 remains open.
