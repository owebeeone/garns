# SourceBindings 4 — STATE-AXIS REVIEW

**Review object:** DRAFT `phase5/relationships/sourcebindings.gyld.py`, GARNS `cabf050e9e4206775931bcaaa0c8525c6d0dd0af`, GWZ `2d795dc785bdfddeb93e78a99e4da22e9c353218`  
**Baseline:** GARNS `27caf14`, GWZ `e7387a7`, committed diffs including remediation since `2fe2535`.  
**Date:** 2026-12-22 AEDT  
**Axis:** Checked provider state and JSON recovery. Independent, adversarial, read-only. No reliance on concurrent review. Filed verbatim by the lane owner.

**Verdict: NO-GO** — one local P2 finding. The original round-three example closed.

## 0. Evidence base

Verified both HEADs before and after. Read workspace rules, architecture index, DRAFT, combined verdict, prior reports and remediation plans, engine alias retention, `runtime/query.rs` 142–264, `import.rs` 1844–2176, `source_bindings.rs` 1–379 and `runtime_parity.rs` 470–652. Ran installed isolated snapshots, both reports, serialization, import and mutations. Logs showed 255 installed and 1,235 unit passes, Rust still running and 26 application assertion failures.

## Problem, requirement provenance, and scope

The owner requested retaining checked existential bindings and validating independent resource links. The existing graph representation handles the fully qualified control. The unresolved combination needs localized Rust capture and tests. No parser, dependency, SQL or expectation change required. Prior successful import is unproven.

## 1. Findings

### [P2-1] Inherited first components bypass terminal alias capture

`build/library/analysis/runtime/query.rs:153–157` gates the entire path traversal on direct lexical lookup. Use `terminal_alias_selects_between_resources_on_one_component`’s module, prefix and both visibility orders. Move `module N` before the world, replace `create N as x` with `module A {public create N as x} create A as a`, place `shared inherit a` inside the world and keep `exists x.L`.

Both reports pass. Reversing visibility switches the live source between `m.Links` and `m.Others`. Both terminal markers reference `m.M`. Unchanged import fails `E_GRAPH_FORMAT: redirected existential source` in both orders. Writing `a.x.L` instead retains `a.x.L` and both imports pass.

Follow the checked first component even when inherited. Require both spellings and visibility orders to recover, rejecting independent alias and resource swaps.

## 2. Invariant analysis

| Prior finding | Independent replay |
|---|---|
| State 3 P2-1 | Closed for original receiver. Both visibility orders recovered and alias/resource swaps failed. |
| State 2 P2-1/P2-2 | Closed. Provider-label collisions and equivalent inherited targets recovered. |
| State 1 P2-1/P2-2 | Closed. World aliases and detached inherited steps recovered. |
| CombinedRuntime Code P2-6 / State P2-2 | Closed. Detached aliases and qualified shares recovered. |

All 39 supplied cases round-tripped. Visited scopes bound traversal.

## 3. Risks and next action

Stop remediation under this object and report the remaining inherited-head gap for disposition. Phase 5 remains open.
