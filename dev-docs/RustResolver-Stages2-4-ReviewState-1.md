# Rust resolver Stages 2 and 4 — STATE-AXIS RE-REVIEW (round 2, fresh reviewer)

**Review object:** garns member commit `0676d3c`, `git diff c46fa30 0676d3c -- native tools`: 26 files, +3,357/−255. It holds the Stage 2 and Stage 4 changes, remediation round 1 and the Stage 4 `Core::lookup` continuation. Member HEAD during the review was `348c984`; its `native/` and `tools/` equal `0676d3c`. The frozen tree is `/private/tmp/claude-501/-Volumes-projects-limbo-garns-wz/21c7da24-f4c0-46fc-a29c-eb0ec52aada9/scratchpad/frozen/s24-rem1/tree`. I worked in a clone, `.../scratchpad/review2-state/tree`.
**Baseline:** `c46fa30`.
**Date:** 1 November 2026, 05:34–06:20 AEDT.
**Axis:** State: resolver state, caches and memoization, and the fail-closed direction. Independent, adversarial, read-only. I did not read the parallel Code-axis report.

**Verdict: GO.** 0 P0, 0 P1, 0 P2, 1 P3.
- The P3 (R-1) is the part of the inherited P3-2 closure test that is not met suite-wide. It sits in two clock assertions in `declarations.rs`, outside the changed range.
- P2-1 and P3-1 are closed. P3-2 is closed for the object.
- I found no wrong answer, stale cache, change in UseId or evidence creation order, non-linear retained state, symbol-ID or depth failure, or order-dependent contained result.

## Prior-finding closure table

| ID | Disposition claimed | Verified on the corrected tree, original counterexample re-run | Status |
|---|---|---|---|
| P2-1: long side branches put each prefix layer in its own chain, so first lookups are quadratic | `LayerIndex` rewritten as a persistent radix-trie map per layer (8 levels of 16 slots over u32 symbol IDs). A lookup searches at most one leaf and one map. Closure tests are in the normal suite. | **`deep_source`** (my round-1 `zz_review_degrade.rs`, unchanged except that it now prints retained state). Depths 6 and 8, depth 5 as control. Direct and inside `supports(...)`, with and without the B group, 64→256 and 128→512 per group. Semantic 3.955–3.983x, causal 3.977–3.990x, retained 3.962–3.985x, declaration-scope name lookups 3.70–3.90x. Worst 3.99x (round 1: 14.41x and 15.15x). **Release time**, depth 6, 1,024→4,096: direct 0.129→0.457 s (3.5x), probe with B group 0.150→0.573 s (3.8x). Round 1 measured 8.4x and 10.2x. **API orders** at 256→1,024 (`review_index_work_under_adversarial_orders`): 6-layer side branch 4.00x (was 14.64x), 5-layer 4.00x, 2-layer branch hung 3 prefix layers back 4.02x (was 15.16x). **Wider set:** I swept 1,920 shapes through the public API, semantic and causal. They cover side branches of 0 to 20 layers, branches 0 to 7 layers behind the tip, branches extended again 1 to 4 steps later, 1 to 3 siblings, wide layers, and repeated lookups of the oldest binding. Worst work 4.083x, worst retained 4.084x. The plan's own 5–12 and 1–4 sets are the object's `side_branch_orders_keep_lookup_work_linear`, which passes. **Differential probes** (Evidence) pass at full size. | CLOSED |
| P3-1: containment reach unpinned and unrecorded | Five held-back P3-001 tests, two normal-suite pins, contract row T-S21 (pending D-12), P3-011 history, decision request D-12. | The five held-back tests exist in `tests/reproductions.rs`, each `#[ignore]`d under P3-001. They fail on the object exactly as held back and pass on a `c46fa30` build of the same file. The two pins (`t_s01_*`, `tests/containment.rs`) pass on the object and fail on `c46fa30`. The records exist: T-S21 in `CausalContract.md` (seam `capture_uses.rs:34-39`, correct in the object), D-12 in `DecisionRequests.md` (open), and the P3-011 history note. | CLOSED |
| P3-2: wall-clock bound with a 2 ms floor flakes under load | `distinct_first_lookups_on_a_growing_prefix_stay_linear` asserts work and retained state only. Its clock moved to a held-back test (16,384→65,536 layers). `assert_clock` skips any small case under 50 ms. | In the object, `environments.rs` has no clock assertion on a small case under 50 ms. The held-back test passes with `--include-ignored` (11 of 11, 41 s). With `--nocapture` the skip message never printed, so every clock in the file was asserted on a case of 50 ms or more. **The suite-wide wording of my closure test is not met.** `declarations.rs` keeps two assertions with small cases of 3.1 ms and 5.3 ms (R-1). They are unchanged since `c46fa30`. | CLOSED for the object; R-1 open (P3, non-blocking) |

## Changed-range analysis

**1. `LayerIndex` (`model.rs:197-370`), shared by `Store` (`:681-733`) and `Uses` (`uses.rs:250-290`, `:405-465`).**
- Every fresh environment is indexed in interning order, and nothing else interns. I checked that only `Store::intern_environment` and `Uses::intern_environment` call `Interner::intern` on environments, and that nothing truncates or rolls back an interner.
- A layer with bindings starts as a leaf. The first binding layer that extends it, directly or through binding-free layers, maps it.
- A map is its base's map plus the layer's own bindings, by path copying. A leaf's base is always mapped or absent, so `find` runs at most two iterations: one leaf search and one trie walk.
- Entries carry the owning layer, which `Uses::binding` needs for its depth comparison.
- Environments are immutable and interned. Caches hold only exact answers per (environment, symbol). Nothing can go stale.
- The trie covers every 32-bit symbol ID with 8 levels of 4 bits. `SymbolId` is itself `u32`-backed (`ids!` macro), so no symbol can exceed the depth.

**2. `Uses::binding`.**
- The old walk is kept verbatim as `projected_binding`. It is used only when the index finds no explicit binding and the tree is projected. A cached fallback on an ancestor therefore still reaches descendants.
- When an explicit binding is found, only the decorated layers deeper than the binding layer are walked. They are processed from the binding outward, which is the old creation order, and each decorated layer's answer is cached.
- No layer holds both bindings and a decoration, so skipping non-decorated layers is exact.
- `cache_binding` is called only after `binding` returned none (`guard_projection.rs:75-92`).
- Each `UseEnvironment` interner key includes parent, bindings, decoration, inherited evidence and projection. Distinct provenance therefore stays distinct.

**3. `Core::lookup` prefix chains (`declarations/mod.rs:134-270`).**
- Every write to an `Own` names table goes through `bind`, which mirrors prefix-scope names into the chain. The only other writers are the export tables, which are never prefix scopes. `export_alias` clears the cache.
- `next_prefix` asserts that each prefix extends the newest one.
- A nested family signature starts a new chain whose `continues` is the outer prefix scope at that moment. The walk then re-enters the outer chain.
- Cache keys are interned names. `lookup_names` grows only with distinct names looked up.
- Line endings are consistent: `mod.rs` and `collect.rs` stay CRLF and `specializations.rs` stays LF.

**4. Narrowed containment (`argument_uses.rs:219-307`).**
- With `candidates > 1`, `selected == symbol` and every facet of the receiver and supplied arguments closed, `member_evidence` is `receiver.member_evidence`. That equals the old joined `evidence`, which is also closed. This reproduces `c46fa30` exactly, so the narrowing cannot invent a success. The containment error is the existing missing-service error from `capture_recipe`.
- Failures are memoized only in `use_queries`. Its key includes the probe's interface token, which is monotonic (`Substitution::fresh_token`, `checked_add`) and fresh per probe. The key also includes the use environment, which fixes the inputs and so fixes the `closed_inputs` result.
- `queries`, `aliases`, `condition_results`, `alias_uses`, `capture_recipes` and `guard_proofs.cache` drop their entries on failure. `capture_recipe` does not memoize its failure.
- A contained error therefore cannot be inherited by a later non-speculative resolution, and I found no order dependence (Section 2).

## 0. Evidence base

**Tuple.**
- Checked at 05:36 and again at 06:11. All 129 `native/` and `tools/` files in my clone equal the `0676d3c` blobs (`git show` plus `cmp`), and the file lists are identical.
- `git diff --stat c46fa30 0676d3c -- native tools` shows 26 files, +3,357/−255.
- `git diff 0676d3c HEAD -- native tools` is empty, and `git status` is clean.
- Nothing was written under `/Volumes/projects/limbo/garns-wz/garns`.
- The warm target's mtimes made cargo treat it as fresh, so I touched every `.rs` and rebuilt debug and release before the final runs. The binaries therefore match the verified sources.
- Scratch probes were moved to `.../review2-state/zz-stash/`, so the final runs used the pristine tree. Logs are in `.../review2-state/logs/`.

**Documents read.**
- Revision 2: Scope, Stage 2, Stage 4.
- `DecisionRequests.md` (D-12), `CausalContract.md` (sections 1–3.2, 5; T-S21).
- Ledger rows P3-001, 002, 011, 016, 022, 030.
- The round-1 State report and `Stages2-4-RemPlan.md`.
- The three implementer reports.
- The full diff of all 26 files.
- The surrounding code: `guard_proofs.rs`, `guard_projection.rs`, `capture_uses.rs`, `reference_uses.rs`, `resolve.rs`, `conditions.rs`, `link.rs`, `collect.rs`.

**Runs.**

| Run | Result |
|---|---|
| `cargo test --locked --no-fail-fast -p garns_resolver -p garns_values -p garns_syntax`, pristine tree, final | 165 passed, 0 failed, 7 ignored (1 held-back clock, 6 reproductions). Load 2–6. The first run on the warm target gave the same counts. |
| Reproductions with `--include-ignored` | F2 and F3 pass. The six P3-001 tests fail as held back: F1 gives unsupported at 7:31 (requires `E_MEMBER` at 6:43). D3 and P13A give unsupported at 5:58. P17b gives unsupported at 7:63 (requires `E_MEMBER` at 7:80). R1 gives unsupported at 7:65. `F[Integer].Missing` gives unsupported. |
| The object's reproductions file on a `c46fa30` build | Five of five P3-001 tests pass. F1, F2 and F3 fail, as they should. |
| The object's containment tests on a `c46fa30` build | Both `t_s01_*` pins fail. The closed-input test passes. |
| Context-free replay (release example, then `python3 -I tools/template_parity.py compare-plain`) | 1,701 compared, 1,662 match, 39 differ (32 unavailable, 6 diagnostics, 1 identity/outcome). Output SHA-256 `39235afcf8734381…e29a1c`, equal to the recorded baseline. The differences file is byte-identical to `plain-differences-mac.jsonl`. |

**Probes** (all through the public API; copies are in `zz-stash/`).
- **Round-1 differential probes**, at their full settings:
  - 524,880 exhaustive six-step orders.
  - 6,300 side-branch cases and 1,280 sibling cases.
  - 20,000 random seeds.
  - 20,000 causal seeds plus the structured causal cases.
  - `zz_review_degrade_stats.rs` was not re-run. It needs the round-1 `review_index_stats` instrumentation of a design that no longer has chains. Retained-state counters replace it.
- **High symbol IDs.** The same suites with the symbol IDs remapped by 12 bijections over u32 (rotations of 4 bits up to 28, golden-ratio multiply, complement, bit reversal). They exercise every trie digit. All pass (29,160 exhaustive plus 6,300, 1,280, 6,000 random and 6,000 causal, per mapping).
- **Projected trees.** The in-crate test scaled from 300 to 40,000 seeds passes. `UseId`s and evidence are compared numerically, so creation order is identical.
- **`Core::lookup`.** 600 adversarial programs (duplicate formals, packs, family signatures nested to depth 3, specializations with duplicate formals, imports). Every `ScopeId` found by id, every bound and absent name, forward, reverse, shuffled, plus 20,000 random repeats per program. 39,157,005 lookups equal the uncached parent walk. `core_dump` JSON equals the `c46fa30` build's on the same 600 programs.
- **End-to-end differential.** I patched a copy of the object so `Store::binding`, `Uses::binding` and `Core::lookup` use the replaced walks (Stage 4 off, everything else equal). 3,400 random template programs (prefix defaults, constraints, nested families, deep pack-index chains, multi-candidate guards, failing guards) and 1,500 random pack programs (repeated pack names, nested expansions, indices, builtins) gave identical outcomes including raw `TermId`s, and no panics.
  - Cold equals warm for all 20,293 aliases.
  - Against `c46fa30` on 400 programs, 72 of 2,878 outcomes move `ok` to `E_CONSTANT_UNSUPPORTED` (the D-12 footprint). Four are benign `TermId` renumberings. None is an invented result. The pack corpus is identical to `c46fa30`.
- **Order tests around the narrowed containment.**
  - F1 program with closed and evidence guards plus nested probes: 400 of 5,040 permutations agree.
  - P14 shape: all 24 orders.
  - R1 with a nested probe: all 120 orders.
  - Program 451: all 720 orders.
  - Each alias is checked cold and warm, and gives one outcome in every order.
- **F1 variants** where the evidence arrives through something other than a supplied argument (a receiver that is a member of an instance carrying M, a family reached through an alias, a closed inner probe in an evidence outer probe):
  - The instance-member variant is contained. `c46fa30` resolves it silently.
  - The other two give the hard `E_MEMBER` in both builds.

**Necessity of the continuation.** With `Core::lookup`'s chains switched off, declaration-scope name lookups on the `deep_source` family grow 4,169→65,801 (15.8x) for 64→256 per group. With the chains on, 3.7–3.9x.

## Problem, requirement provenance, and scope

| Change | Problem and necessity | Provenance | Within scope |
|---|---|---|---|
| `LayerIndex` in `Store` and `Uses`, with counters | F2: quadratic first lookup. On `c46fa30`, probe plus B group at 4,096 per group takes 16.9M causal steps, 7.6 s and 4.5 GB RSS. The object takes 1.2M steps, 0.52 s and 413 MB. | Revision 2 Stage 4; P3-002, 016, 022, 030; State P2-1; Code P3-4 | Yes, `native/resolver` |
| `Core::lookup` prefix chains and interned names | Whole programs stayed quadratic after the `Store`/`Uses` index (15.8x name lookups, see above). | Stage 4 exit evidence (256→1,024 and 512→2,048 total formals); P3-016. Authorized by the lane owner at 04:25 and recorded in the RemPlan. | Yes. Revision 2 Stage 4 names `Store` and `Uses`. The Scope list allows `native/resolver` "including its declarations". |
| Containment, narrowed to evidence-carrying inputs | F1 silent success. | Stage 2; P3-011; Code P2-1 | Yes |
| `rules.rs`, `Facet::project`, routed code tests | Single owner for rule lists; F3. | Stage 2; P3-012, 013; Code P3-2 | Yes |
| Tests (`environments`, `name_lookup`, `containment`, `reproductions`) | Closure evidence. | Remediation plan | Yes |
| `tools/template_parity.py` (+519/−27) | Capture and event tooling. | Stage 1.2, not Stage 2/4 | Within the Scope list's components, outside `native/resolver`. This axis checked only that `compare_plain` is unchanged (a trailing comment only) and that the replay is unaffected. |

No Cargo or dependency change. The only `#[cfg]` attributes added are two `#[cfg(test)] mod tests` blocks, which are enclosing boundaries.

## 1. Findings

### R-1 (P3, residual of the inherited P3-2, outside the changed range): two normal-suite clock assertions have small cases under 50 ms

- **Location:** `native/resolver/tests/declarations.rs:57-77`. `assert_linear` asserts `time_b <= 6.0 * time_a.max(0.002)`. It is used by `files_in_an_import_chain_cost_linear_work` (`:80`) and `diagnostic_provenance_is_linear_in_files` (`:85`). The file is unchanged since `c46fa30` and is not in the 26-file range.
- **Violated invariant:** the P3-2 closure test as filed, "the normal suite contains no clock assertion whose small case runs under about 50 ms", and the stage exit "the normal suite passes" independent of load.
- **Reproduction:** a clone of `declarations.rs` with an `eprintln!` of the two times, run three times at load about 4:

  | Test | Small case | Large case |
  |---|---|---|
  | files with diagnostics | 3.1–3.4 ms | 12.4–12.7 ms |
  | import chain | 5.3 ms | 21.6–21.9 ms |
  | declarations | 94 ms | 384 ms (above the threshold, not affected) |

  `probe_sources.rs` (small cases of about 0.2 s, because of parser setup) and `syntax/tests/linear.rs` (0.147 s) are above 50 ms.
- **Impact:** the same flake mode as round-1 P3-2, which failed at load about 91. It is not introduced by the object and was not triggered here. The remediation plan assigned the correction to the Stage 4 implementer, whose boundary excluded these files, so it could not be met by the assigned work.
- **Required correction (the lane owner decides; discovery does not authorize an edit):** either extend the boundary so the P3-2 rule applies to these two tests (counters stay in the normal suite, the clock moves to a held-back test or to sizes whose small case is at least 50 ms), or amend the closure test to "files changed by Stages 2–4".
- **Closure test:** as filed or as amended.
- **Blocks the requested outcome:** no.

## 2. Invariant analysis (attacks that failed are part of the result)

- **Answers equal the parent walk's answers for every construction order.** The index is exact by construction, and the differentials confirm it across the following spaces:
  - all six-step orders, side branches of 0–9 layers at lags of 0–6, siblings, random orders, and tens of thousands of causal seeds;
  - symbol keys over all digit positions;
  - end-to-end programs through both lookup paths.
- **Caches never go stale.** Environments are immutable and every cache stores exact answers. Failures are not cached outside a probe-scoped key.
- **`UseId` and evidence creation order is unchanged.** The numeric comparisons of `UseId`s match. The projected-tree test at 40,000 seeds matches, and raw `TermId`s are identical in the end-to-end runs.
- **Retained state is linear.** Retained state grows 4.00x per fourfold increase in the API orders (14,336→57,344 for the 6-layer side branch), at most 3.99x in `deep_source`, and at most 4.084x across the 1,920-shape sweep.
  - Memory is not a regression on the direct deep program: RSS 297 MB against 293 MB at 4,096 per group.
- **Symbol-ID and depth assumptions.** Eight digits of 4 bits cover every `u32`. `EMPTY = u32::MAX` is used only for node and entry indices. The `expect`s on `u32` conversions can fire only beyond 4 billion nodes or entries.
- **New assertion.** `Uses::extend_environment` now panics if a layer binds a symbol twice (`uses.rs:383`). `Store` already asserted the same. No program in the 4,900 random programs reached it. All call sites build their lists from a map, from single bindings, or from lists mirrored by the `Store` side.
- **Fail-closed direction.** The containment can lose a result but cannot invent one. In the closed-input branch the explanation equals `c46fa30`'s, and the existing `c46fa30` diagnostics are kept.

## 3. Risks and next action

These are limitations or optimization opportunities. None is a defect of the object, and none regresses from `c46fa30`.

- **Decoration chains.** If decorated layers sit inside a growing prefix chain, each distinct lookup applies every decoration between the binding and the use. This is the lazy-decoration cost the implementer disclosed.
  - A decorated layer every 3rd prefix layer: 8.71x. Every layer: 11.62x. None: 4.01x. `c46fa30`: 15.8x in all three.
  - The F2 generator does not build such chains: decorations come from probe nesting, and probe-nesting depth bounds them.
  - No test covers the shape. It belongs in the Stage 6 R2 audit.
- **Wide leaf layers.** The leaf binary search is counted, so work on a layer with n bindings and n distinct lookups is n log n.
  - A template with n formals and one body alias naming each of them: 4.25–4.27x (semantic) and 4.26–4.31x (causal) per fourfold increase, from 64→256 to 512→2,048.
  - A longer body shape measured 4.39–4.42x.
  - These stay under 4.5x with about 5% margin, and no test covers the shape. A cheaper per-element base cost could narrow the margin.
- **Constant memory per mapped binding.** Path copying costs 8 nodes of 64 bytes per binding. A batch build per layer would cut that.
- **Unindexed walks remain.** These are projected-tree misses (`projected_binding`) and `resolve_path` (`link.rs:176`), as disclosed.
- **Records.** The P3-001 ledger row's Tests and Closure fields (`Phase3-Acceptance.md:56`, `:58`) still name only the F1 test. The five held-back tests are tied to P3-001 only by their `#[ignore]` strings and D-12. Add them to the row's closure before Stage 3 so un-ignoring F1 alone cannot close it.
- **Not verified here:**
  - Gate A record counts, which need the Stage 5 replay (D-12 gives "at most 11 of 458").
  - The Python reference, which is unavailable on this machine, so "correct" means the `c46fa30` outcome.
  - The capture and events code in `tools/template_parity.py`.

**Next action.**
1. The lane owner accepts the State axis for the Stage 4 exit evidence (P3-002, P3-030, the `Core::lookup` item of P3-016, and P3-022 at the F2 sizes).
2. The lane owner decides R-1.
3. The operator decides D-12 before Stage 3.
4. The lane owner records the two Stage 6 audit shapes above (decoration chains, wide leaves).
