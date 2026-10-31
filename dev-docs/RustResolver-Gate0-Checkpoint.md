# Rust resolver Gate 0: reference, baseline, grammar and prototype

Status: checkpoint for review. Covers Phases 0 and 1 of
RustResolver-ImplementationPlan-DRAFT.md and the go/no-go measurements. Written in
the `variadic` lane, 31 October 2026. The dual peer-blind review the plan requires at
this gate has not been run yet.

## Authority and scope

The operator approved the plan in full (31 October 2026) and asked for work to continue
without stopping except for an architectural issue. The plan, the variadic language
rules it cites (VariadicTemplates-ImplementationPlan-DRAFT.md sections 2, 3, 7, 8) and
RustResolver-Phase0-Log.md control this gate.

Object: lane member commits `6dd92bc` through `6f7fa8e`:

| Commit | Content |
|---|---|
| `6dd92bc` | Python reference fix: declared-type recursion through instances (depth-2 member error) |
| `e3a3472` | Report canonicalization (`resolutions`), harness coverage, candidate-route carry-over tests |
| `2382018` | Harness: huge integers in hex; failing tests printed. **Baseline commit** |
| `46c327e` | Phase 0 log; plan approval recorded |
| `3e7dbbe` | Variadic pack grammar (D1) and `cst.reference_spine` pack-index steps |
| `6f7fa8e` | Cargo workspace, linear CST depth tracking, prototype resolver, Python handoff |

Not claimed: any resolver phase beyond the prototype (Phases 2–7), open decision P0-1,
or switching any entry point to Rust.

## Phase 0 evidence

See RustResolver-Phase0-Log.md. In brief:
- the depth-2 member error is fixed in the Python reference;
- recursive inheritance by instance identity is a listed Rust-only difference;
- the report harness records promoted reports, analyzer reports, resolved-graph walks
  and the corpus; it is deterministic and sensitive to deliberate changes;
- 198 programs only the candidate route checked are pinned by
  `tests/test_candidate_carryover.py`;
- baseline at `2382018`: unit 2,285 calls and corpus 52 calls, each identical across
  two recordings.

## Phase 1 evidence

**Grammar (D1).** Strict LALR, zero conflicts, 1,375 rules and 2,936 states. Every new
form parses with the expected CST role, every forbidden form is rejected, and the
native parser matches Lark on all of them (`tests/test_pack_syntax.py`). Existing
programs are unchanged: 0 harness differences on all 2,285 unit calls and all 52 corpus
calls after the grammar change, and again after the native rebuild.

**Workspace.** `native/` is a Cargo workspace:
- `garns_syntax`: the parser runtime, its types public;
- `garns_resolver`: pure Rust;
- `garns-native-parser`: the PyO3 bindings, still building the single `_garns_native`
  wheel.

The Python generator and safety tests (7) pass.

**An existing quadratic cost removed.** The native parser computed each reduced node's
depth by scanning all its children. A flat comma list of n elements therefore cost
O(n^2): 10.2 s for 65,536 pack elements. Depth is now tracked as children are collected:
0.32 s, about 4x per 4x the input. `native/syntax/tests/linear.rs` guards it, and the
retained depth and limit behavior are unchanged (Python parity and safety tests pass).

**Prototype** (`native/resolver/src/prototype.rs`). It covers:
- module families with `type`, `value` and pack formals;
- full and partial specializations with D4 sequence patterns;
- pack-aware binding and expansion;
- member aliases, integer arithmetic and `create`.

It follows the plan's data model: interned terms and instances, packs as shared slices
(O(1) tails, structural identity via suffix hashes), memoized members, and a depth
counter on a thread sized from the limit. Eight Rust tests cover:
- both shapes at several depths;
- the budget diagnostic in place of overflow;
- cycles and missing specializations;
- one identity for equal instances;
- zero pack-element comparisons while peeling.

## Go/no-go measurements

`cargo run --release -p garns_resolver --example gate0` and
`python -B tools/probes/gate0_handoff.py`, release build, Windows 11:

| Target (plan Phase 1) | Counted alias chain | Pack peeling | Result |
|---|---|---|---|
| ≤ 8 KB stack per level | 1,040 B | 1,040 B | met |
| ≤ 20 µs per level at 65,536 | 3.1–3.4 µs | 4.9–6.4 µs | met |
| linear work counters | 8.00 units per level at every depth; 4.00x per 4x | 9.00 per level; 4.00x per 4x | met |
| handoff ≤ 20% of resolution | lazy handle +7% at 65,536 (+7–10% from 4,096); copy +19% | lazy handle +3%; copy +9% | met with the lazy handle from 4,096 levels up; at 1,024 a fixed cost of a few ms dominates |

65,536 levels resolve in 0.20 s (chain) and 0.42 s (peeling, excluding the 0.32 s parse
of the 65,536-element argument list). For comparison, the Python resolver took 19 s on
the alias chain even after all the in-memory fixes.

**Decision: go.**

## Decisions taken at this gate

1. **Graph handoff (open decision 1): Rust-backed objects read lazily** (PyO3 classes),
   not a full copy. It is the cheaper option in every measurement, and it avoids
   building Python objects nobody reads.
2. **New Rust dependencies (open decision 2): none needed so far.** Interning and
   lookup use the standard library's `HashMap` with a fixed-key hasher, which is
   deterministic. Insertion-ordered output can use a vector beside the map.
   `indexmap` or `rustc-hash` would be proposed only if a measurement shows a need.
3. **Thread sizing:** 16 KB reserved per level of the limit, plus 16 MB, against a
   measured 1.0–1.3 KB per level. The real resolver re-measures its own cost per level
   and adjusts this factor before Gate A.

## Open before later phases

- **P0-1** (Phase 0 log section 5): five rule disagreements between the retired
  candidate route and the promoted reference. Needed before Phase 3 (templates) and
  Phase 4 (concepts).
- **Gate 0 review**: dual peer-blind Consistency and Safety review of the object above.
