# Rust resolver Stages 2 and 4 — STATE-AXIS REVIEW

**Review object:** garns member HEAD `521a8b0`, whose `native/` and `tools/` match `c46fa30`, plus the 19-file overlay for Stages 2 and 4 captured at 04:26 AEDT. The object tree is `/private/tmp/claude-501/-Volumes-projects-limbo-garns-wz/21c7da24-f4c0-46fc-a29c-eb0ec52aada9/scratchpad/verify/combined-s2s4/tree`. The overlay hashes are in `.../verify/combined-s2s4/overlay-sha256.txt` (that list file's SHA-256 is `d4b7ecf7…66880`). **Baseline:** a `git archive c46fa30` export. **Date:** 1 November 2026. **Axis:** State: environment interning and `LayerIndex`, lookup and decoration caches, memoized selections and failures, and the fail-closed direction. Independent, adversarial, read-only. The other axis runs in parallel; nothing here relies on it. Filed verbatim by the lane owner.

**Verdict: NO-GO.** 0 P0, 0 P1, 1 P2, 2 P3. I pre-commit to GO on a revision that resolves P2-1 as specified. P3-1 and P3-2 do not block.

## 0. Evidence base (what was read and run, with results)

**Tuple verification**
- I checked the tuple at 04:26:59 and again at 05:02:40. All 19 overlay files matched their recorded SHA-256 both times.
- HEAD is `521a8b0`, and `git diff --stat c46fa30 521a8b0 -- native tools` is empty.
- Every file outside the overlay is identical to the `c46fa30` export, with one exception: `tree/tools/__pycache__/report_harness.cpython-311.pyc`.
  - It was created at 04:27:33, before this review's only Python run (04:35), so this review did not create it.
  - It is not one of the 19 hashed files.

**Documents read**
- Revision 2:
  - lines 45-101 (scope, effort control and stopping);
  - lines 190-207 (Stage 2);
  - lines 245-257 (Stage 4).
- `RustResolver-DecisionRequests.md`: A-1 to A-3 and D-1 to D-9; D-4 and D-9 are applied below.
- `RustResolver-CausalContract.md`, the working-tree draft: sections 1, 2, 3.2, 3.3, 4 and 5.
- Gate A ledger rows P3-001, P3-002, P3-003, P3-011, P3-012, P3-013 and P3-030.
- `RustResolver-ConvergenceReview-2026-11-01.md`, lines 52-172.
- Both implementer reports.
- Full diffs of all 19 overlay files against `c46fa30`.
- The code paths they touch: `resolve.rs`, `specializations.rs`, `capture_patterns.rs`, `guard_projection.rs`, `guard_proofs.rs`, `conditions.rs`, `reference_uses.rs` and `binding.rs:270-350`.

**Copies used.** Work ran in `/private/tmp/claude-501/-Volumes-projects-limbo-garns-wz/21c7da24-f4c0-46fc-a29c-eb0ec52aada9/scratchpad/review-state/`, never in the object tree or the repository.
- `tree`: the object plus scratch probes. Target directory `target`.
- `clean`: a pristine copy of the object. Target directory `target-clean`.
- `base`: the `c46fa30` export plus scratch probes. Target directory `target-base`.

**Normal suite:** `cargo test --locked --no-fail-fast -p garns_resolver -p garns_values -p garns_syntax`.

| Run | Load average | Passed | Failed | Ignored |
|---|---|---:|---:|---:|
| Pristine copy, first run | about 91 | 154 | 1 | 2 |
| Clean copy, final run | about 10-20 | 155 | 0 | 2 |

- The one failure was the clock assertion of `environments::distinct_first_lookups_on_a_growing_prefix_stay_linear`: "causal lookup: time grew 0.0304s / 0.0033s" (see P3-2). In isolation it passed 6 of 6 runs at load 7-20.
- The two ignored tests are the held-back F2 whole-program clock test and P3-001.
- `--ignored` on P3-001 fails exactly as contained: it gets `("E_CONSTANT_UNSUPPORTED", "multiple selected candidates need selection-use recipes", 7, 31)` where the test requires `("E_MEMBER", "Selected has no member Key", 6, 43)`.

**Context-free replay**
- The `template_parity` example's `OUT.jsonl` is byte-identical to the recorded `plain-rust.jsonl` (SHA-256 `39235afc…a1c`).
- `compare-plain`, run with the object's `tools/template_parity.py`: 1,701 queries compared, 1,662 match, 39 differ (32 unavailable, 6 diagnostics, 1 identity/outcome).
- `DIFF.jsonl` equals `plain-differences.jsonl` row for row, with the same 39 indices.

**Seam count**
- Search: `(Failure::new|\.fail)\(\s*"E_CONSTANT_UNSUPPORTED"` over `templates/*.rs`.
- Result: 20 constructions at `c46fa30` and 20 in the object. Raw occurrences go from 22 to 24, all in `rules.rs`.

**Probes.** All are scratch code in my copies. Sources are in `.../review-state/probes/` (SHA-256 prefixes given).
- `zz_review_index.rs` (`ecf945c8`): differential and work probe for the index (section 2.1).
- `zz_review_degrade.rs` (`bca1f4cc`): the source generator for P2-1, reproduced in P2-1.
- `zz_review_degrade_stats.rs` (`4cbb103f`).
- `zz_review_degrade_spec.rs` (`efd71436`).
- `zz_review_outcomes.rs` (`cb9d0722`): the R1, R3b-R8 and batch-program-451 runs.
- `zz_review_order.rs` (`419455f5`).
- A scratch unit test, `review_projected_trees_adversarial`, added to my copy's `uses.rs` test module.

**Scratch instrumentation, in my copies only**
- Object copy, `model.rs`: a `review_max_find: Cell<u64>` field and `Store::review_index_stats()`, returning (chains, largest single-lookup work).
- Base copy, `model.rs`: `Counters.environment_steps`, incremented once per traversed layer in the original `Store::binding` walk.

The two counters measure different units, so I compare growth ratios rather than absolute counts.

## Problem, requirement provenance, and scope

**Requested outcome and authority.** The operator adopted revision 2 for Stages 0, 1, 2 and 4 at 02:58 AEDT.
- **Stage 2** (revision 2, lines 190-207):
  - contain F1 using the decisions the code already computes, or the existing unsupported condition (P3-011);
  - project facets through one exhaustive operation (P3-012, closing P3-003);
  - give the rule lists one owner with their contents unchanged (P3-013).
- **Stage 4** (lines 245-257):
  - index first lookup of binding prefixes in `Store` and `Uses`, keyed by environment (P3-002);
  - add semantic lookup accounting (P3-030);
  - preserve the listed invariants, within 4.5 times work and 6 times coarse time per fourfold increase.

**Observed problems.** F1, F2 and F3 come from the targeted review. In my `c46fa30` copy:
- the F1 program resolves `Test.A` to Integer;
- the F3 program resolves `Test.A` to Integer;
- the F2 lookup pattern grows quadratically.

**Necessity.**
- **Stage 4.** Formal names are looked up through `Store::binding` inside resolution memoized on node, scope and environment, so a binder-local index cannot fix F2. That makes an index inside `Store` and `Uses`, keyed by environment, a demonstrated necessity, as revision 2 says. Accepted.
- **Stage 2.** Routing primary fallback through the existing seam at `capture_uses.rs:36` is what revision 2 prescribes. Its eager reach beyond F1 is a consequence the object neither pins nor records (P3-1).

**Component authorization.**
- All 18 files of the Stage 2 and 4 changes are under `native/resolver`. `tools/template_parity.py` is Stage 1 work and out of scope; its `compare-plain` output is unchanged.
- No Cargo or dependency change.
- Reference-only components are untouched.
- The new read-only accessors (`Uses::parent_environment`, `local_bindings`, `decoration`, `environment_lookup_state`; `Store::environment_lookup_state`) are internal additions inside the editable component.
- I found no unauthorized expansion and no unsupported prerequisite.

**Outside-scope observations.** These are deferred or outside the object, and not findings:
- the quadratic `Core::lookup` (deferred);
- the reverse facet pairing at `guard_projection.rs:99-104`;
- the inline code checks revision 2 did not list for Stage 2;
- the untyped-empty-list condition remaining a message match.

## 1. Findings

### P2-1 Long side branches put every prefix layer in its own index chain, so first lookups become quadratic (a regression from `c46fa30`)

**Location.** `native/resolver/src/templates/model.rs`:
- line 230: `EVICTION_LIMIT = 4`;
- lines 286-330: `LayerIndex::promote`. When the base is followed by more than `EVICTION_LIMIT` layers, the promoted leaf starts a new chain that continues at its base (299, 307-313).
- lines 392-433: `find`, which visits each chain on the path once.

It affects `Store::binding` (`model.rs:778`) and `Uses::binding` (`uses.rs:411`).

**Root cause.**
1. A binding layer joins its base's chain the first time something extends it.
2. Suppose a default forms a side branch of 6 or more binding layers under the current prefix layer Pk. Its first 5 layers join Pk's chain.
3. When Pk+1 is promoted, its base is therefore followed by 5 layers, more than `EVICTION_LIMIT`, so Pk+1 starts a new chain.
4. Repeated for every formal, this gives one chain per prefix layer.
5. Answers are cached only at the queried environment. So every first lookup from a fresh layer visits one chain per earlier prefix layer. This covers absent names such as `Tuple`, pack names bound in outer instances, and distinct earlier formals.
6. `c46fa30`'s walk cached every traversed (environment, symbol) pair, so the same program stayed linear there.

**Violated invariant.**
- Plan R2 (lines 79-82), as required by revision 2's Stage 4: at most 4.5 times work and 6 times coarse time per fourfold increase.
- The Stage 4 aim of indexed first lookup of binding prefixes.
- No regression of a program the baseline handles linearly.

**Reproduction.** The source program is valid and resolves. For n formals per group and depth 6, at n = 2 it is:

```garns
module Tuple[...Zs] {} module O1[...X1] {public module O2[...X2] {public module O3[...X3] {public module O4[...X4] {public module O5[...X5] {public module O6[...X6] {public module Target[module A0=Tuple[X1, Tuple[X2, Tuple[X3, Tuple[X4, Tuple[X5, X6...[0]]...[0]]...[0]]...[0]]...[0]]...[0],module A1=Tuple[X1, Tuple[X2, Tuple[X3, Tuple[X4, Tuple[X5, X6...[0]]...[0]]...[0]]...[0]]...[0]]...[0]] {}}}}}}} module Test {public alias A=O1[Integer].O2[Integer].O3[Integer].O4[Integer].O5[Integer].O6[Integer].Target[]; public alias B=Integer}
```

The probe variant wraps the application in `specialize[type T] module Choose[T] requires supports(<application>)`. The generator is `deep_source` in `zz_review_degrade.rs`.

Each default's nested pack indices bind X1 to X6 one layer at a time (`indexing.rs:137`, `pack_index_uses.rs:90/103`).

Debug build, A group only:

| Program | Size (per group) | Object semantic steps | Object causal steps | `c46fa30` walk steps |
|---|---|---|---|---|
| depth 6, direct | 64 → 256 | 37,762 → 544,066 (14.41x) | — | 2,162 → 8,498 (3.93x) |
| depth 6, direct | 128 → 512 | 140,994 → 2,136,642 (15.15x) | — | — |
| depth 6, in a probe | 64 → 256 | 37,786 → 544,090 | 26,670 → 376,974 (14.13x) | causal 1,743 → 6,927 (3.97x) |
| depth 8, direct | 64 → 256 | 51,800 → 747,608 (14.43x) | — | — |
| depth 5, direct | 64 → 256 | 5,039 → 20,015 (3.97x) | — | — |

**Mechanism confirmed with the scratch statistics.**
- At depth 6 there is one chain per formal (64 chains at n = 64, 256 at n = 256).
- The largest single-lookup work is 2n+2: 130, 258, 514 and 1,026 at n = 64, 128, 256 and 512.
- At depth 5 the largest single-lookup work is 5.
- Retained state stays linear: 1,549 → 6,157 at 64 → 256.

**Release build.** Times are taken under load and are noisy.

| Size (per group) | Load average | Build | Lookup work | Time |
|---|---|---|---|---|
| 1,024 → 4,096 | 8-12 | object, direct | semantic 8,467,522 → 134,533,186 (15.89x) | 0.209 → 1.760 s (8.4x) |
| 1,024 → 4,096 | 8-12 | object, in a probe | causal 5,833,230 → 92,538,894 (15.86x) | 0.267 → 2.717 s (10.2x) |
| 1,024 → 4,096 | 8-12 | `c46fa30`, direct | semantic 33,842 → 135,218 (4.00x) | 0.134 → 0.475 s (3.5x) |
| 1,024 → 4,096 | 8-12 | `c46fa30`, in a probe | causal 27,663 → 110,607 (4.00x) | 0.171 → 0.621 s (3.6x) |
| 512 → 2,048 | 16-30 | object, direct | 15.78x | 7.7x |
| 512 → 2,048 | 16-30 | object, in a probe | 15.73x | 9.8x |

Adding the F2 B group (`module Bi=Ai`) leaves both builds quadratic:
- object: 40,353 → 579,009 (14.35x);
- `c46fa30`: 6,706 → 75,826 (11.3x).

So P3-002's property does not hold beyond its own generator.

**Public API orders**, 256 → 1,024 prefix layers (`review_index_work_under_adversarial_orders`):

| Order | Work | Growth |
|---|---|---|
| A 6-layer side branch after each prefix layer | 55,424 → 811,520 | 14.64x |
| A 5-layer side branch | 7,927 → 31,735 | 4.00x |
| A 2-layer branch hung 3 prefix layers back after the prefix advanced (the "late side branch" risk) | 52,840 → 801,256 | 15.16x |

**Impact.**
- Quadratic semantic and causal lookup work, and more than 6 times time growth, on valid programs where `c46fa30` was linear.
- At 4,096 per group the semantic lookup work reaches 134.5 million steps.
- Answers stay correct (section 2.1), so the defect is performance, not correctness.
- The implementer's report lists both residual risks as "not observed". The first is reproducible from source and the second through the API.

**Required correction.** Change how layers are assigned to chains so that the number of chains visited per lookup stays bounded. This must hold for side branches of any length, whether they form right after a prefix layer or after the prefix has advanced, while construction, moves and retained state stay linear and every answer still equals the walk's. Raising or removing `EVICTION_LIMIT` alone does not work, because the limit is what bounds moves (`model.rs` doc comment). The fix needs a rule whose move cost is amortized, or an equivalent structure.

**Closure test.**
- Normal-suite tests in `environments.rs` with this generator at depths 6 and 8, direct and inside `supports(...)`, at 64 → 256 and 128 → 512 per group. Semantic steps, causal steps and `environment_lookup_state` must each grow at most 4.5x.
- API-level orders with side branches of 5 to 12 layers after each prefix layer, and branches started 1 to 4 layers late, at 256 → 1,024: work at most 4.5x.
- The existing tests and the differential probes in section 2.1 must still pass.

### P3-1 The F1 containment's reach into existing-language programs is unpinned and unrecorded

**Location.**
- `argument_uses.rs:274-296`: `has_candidates` sends every primary fallback of a family that has any candidate through `selected_context_use`.
- `capture_uses.rs:34-39`: seam T-S01.

**Observation, existing-language program R1.** Synthetic, no packs:

```garns
module Present {}
module Holder[module X] {}
module Selected[module Item] {public alias Key = Integer}
specialize[module X] module Selected[Holder[X]] {}
specialize[module X] module Selected[Holder[Holder[X]]] {}
module Choose[module M] {public alias Result = Integer}
specialize[module M] module Choose[M] requires supports(Selected[M].Key) {public alias Result = Text}
module Test {public alias A = Choose[Present].Result; public alias B = Text; public alias D = Selected[Present].Key}
```

| Variant | `c46fa30` | Object |
|---|---|---|
| `Test.A` | Text | `E_CONSTANT_UNSUPPORTED` "multiple selected candidates need selection-use recipes" at 7:65 |
| `Test.A` with `supports(Selected[M])` (no member access) | Text | the same unsupported error |
| `Test.A` with one candidate | Text | Text |
| `Test.D` | Integer | Integer |

**Observation, a program from the replay corpus.** Batch program 451, from test `test_concepts_graph…exposed_without_retry`:
- Concept `C` has two specializations, and module `F` has `requires supports(C[T])`.
- Probe aliases were appended to force selection of `F[...]`.

| Expression | `c46fa30` | Object |
|---|---|---|
| `F[Integer].Missing`, a direct access outside any probe | `E_MEMBER` "F has no member Missing" | `E_CONSTANT_UNSUPPORTED` at 1:172 |
| `Probe[Integer].R` | Text | `E_CONSTANT_UNSUPPORTED` at 1:172 |
| `F[Text]`, `F[list[Integer]]` (a specialization selected among two candidates) | `E_CONSTANT_UNSUPPORTED` | `E_CONSTANT_UNSUPPORTED` |

The last row is a seam that already existed at `c46fa30`. Both resolution orders give the same outcomes.

**Population.** Every causal-path formation of an application of a family with two or more registered candidates whose primary is selected. That includes:
- `supports`, `requires` and concept probes;
- guard-proof replays;
- a primary's own `requires` clause evaluated during ordinary selection;
- successful probes, not only failures.

**Detectability.**
- The context-free batch has 9 programs (26 queries, none variadic) whose `supports(...)` applies a family with two or more specializations. Only 1 of the 1,701 queries touches `select`, so the unchanged replay cannot observe the widened seam.
- No test in the suite exercises it.
- In the Stage 1 capture, the 15 records of program 451's test that touch `select` are either:
  - part 2, opened by `concepts.evaluate.supports` (6 records), or
  - Phase 4, touching `clauses` (9 records).

  Both are outside the D-4 Gate A population.
- Across the capture, 33 records in 13 tests contain a primary selection among two or more rejected candidates in their own selection trace:
  - 25 non-speculative (11 Phase 3, 14 Phase 4);
  - 8 speculative (2 Phase 3 opened by `supports`, 6 Phase 4 opened by `clauses`).

**Honesty.**
- The Stage 2 report's residual risk 1 is accurate: "even when nothing depends on that choice".
- But the object pins none of this, and P3-011 describes only the F1 variant.
- Revision 2, Stage 1.3 requires a decision request for every difference from baseline behavior on an existing program. The targeted review's F1 repair step 3 says the containment "must remain visible in the acceptance ledger".

**Impact.**
- An R3 parity regression: correct results become `E_CONSTANT_UNSUPPORTED`, and a real `E_MEMBER` is masked.
- No current exit check observes it.
- P3-001's closing test covers only F1, so Stage 3 could close P3-001 and leave this class unsupported.

**Required correction.**
- In the object:
  - a normal-suite test pinning the current outcome on the R1 and program-451 shapes, tagged T-S01, P3-011 and P3-001;
  - a held-back test under P3-001 asserting the `c46fa30` outcomes: Text, and `E_MEMBER` "F has no member Missing".
- In the records:
  - name this population in T-S01 and in P3-011's history;
  - file the decision request revision 2 requires, or narrow the containment;
  - have Stage 5 count the part 2 and Phase 4 records.

**Closure test.** The two tests above, plus the decision request or its narrowing.

### P3-2 A wall-clock bound with a 2 ms floor in the normal suite fails under the operator's documented load

**Location.** `native/resolver/tests/environments.rs:408-431`. `assert_bounded` checks time as `large.2 <= 6.0 * small.2.max(0.002)`; `distinct_first_lookups_on_a_growing_prefix_stay_linear` (line 436) calls it.

**Observation.**
- At load about 91 the first full run failed: "causal lookup: time grew 0.0304s / 0.0033s".
- It passes in isolation (6 of 6 at load 7-20) and in the clean full run (load 10-20).

**Violated invariant.** The stage exit "the normal test suite passes" should not depend on machine load. The brief documents load averages of 25 to 110.

**Impact.** The stage exit evidence is nondeterministic, and gate runs pick up noise. The work and retained-state bounds in the same test are sound.

**Required correction.** Keep the work and retained-state bounds in the normal suite. Move the clock bound to the held-back clock test or to a recorded release-mode measurement, at sizes where the small case takes at least about 100 ms.

**Closure test.** The normal suite contains no clock assertion whose small case runs under about 50 ms. Clock evidence is recorded separately, together with the load average.

## 2. Invariant analysis (attacks that failed are part of the result)

**2.1 `LayerIndex` answers equal the parent walk.**

Proof sketch:
- A chain is a path segment: member i+1's nearest binding ancestor is member i, and member 1's is `continues`.
- `promote` appends a leaf only when its base is the chain's last member, after evicting at most 4 following layers, which keep their order in a new chain continuing at the base. Otherwise it starts a new chain at the base.
- Entries for each (chain, symbol) pair stay in ascending position. Appends go at the end; `evict` pops from the end and pushes into a fresh chain in order.
- So the newest entry at or below position p is the nearest binding among members 1 to p, and a miss continues at the next binding ancestor.
- Leaves search their own bindings, then their base. Layers without bindings map to their nearest binding ancestor.
- `Store` asserts unique symbols per layer, and every `Uses` binding list is built from a map or from a per-formal list.

Differential runs (release build, all passed; no mismatch and no panic, so the `evict` assertion never fired):

| Probe | Size |
|---|---|
| Exhaustive: every sequence of 6 steps, each extending any existing layer with symbol 0 or 1, or adding a layer without bindings | 524,880 sequences, each checked with end-only lookups and with every environment queried after every step, against an uncached walk, 6 symbols (2 never bound) |
| Structured side branches | 6,300 cases: prefix 1-9, side depth 0-9 (beyond the eviction limit), lag 0-6, late extension 0/1/3/5/7 layers, shadowing, with and without layers that carry no bindings |
| Siblings | 1,280 cases: 2-5 siblings, 1-8 rounds, round-robin and random order, parent extended between rounds |
| Random adversarial orders | 20,000 seeds of 20-119 layers mixing extend, owned, root and empty layers, parents biased to the newest layer, the prefix tip, recent layers, random layers and the empty environment |

**2.2 `Uses::binding` caches are never stale and decorations are never skipped.**
- Environments are immutable.
- A decorated layer d between the nearest explicit binding L and the queried environment E can only hold an answer derived from L:
  - `cache_binding` runs only after `binding` returned none (`guard_projection.rs:76-93`);
  - the projected walk runs only when no explicit binding is visible;
  - misses that are not projected are cached only at the queried layer.
- Decorations apply top-down, in the order the walk applied them.

Differential runs, indexed against the replaced walk on identically built `Uses`, with lookups both interleaved and at the end; compared `UseId`, evidence, kind and type evidence, and environment:

| Probe | Size |
|---|---|
| Causal random | 20,000 seeds |
| Causal structured | 432 cases (decorated prefixes, side branches 0-8, lag 0-5) |
| Projected trees (cached fallbacks, decorate and fallback layers) | 5,000 seeds |

All identical, so warm and cold runs give the same `UseId`s and evidence, and use provenance stays separate across callers.

**2.3 Containment and memoization: no failure becomes a cached success, and order does not matter.**
- `queries`, `selected`, `condition_results`, `capture_recipes` and `alias_uses` memoize successes only.
- `use_queries` memoizes failures, but keyed by each probe's fresh interface token (`reference_uses.rs:832-837`).
- The guard-proof cache removes its entry on failure (`guard_proofs.rs:164-196`).

Runs (the outcome table is in P3-1):
- The F1 program with direct, second-caller, bare-instance and nested-probe aliases: all 12 orders (rotations and reversals), cold and warm, agree in the object.
- Program 451 gives the same outcomes in both orders.
- The nested probe consistently inherits the hard unsupported error.

**2.4 Type evidence on success.** Type causes are recorded only at `capture_patterns.rs:91` and 94 (family-variable match) and 206 (arity).
- R3b, the F3 program: Integer becomes `E_MEMBER`, as intended.
- R4 to R8 give identical outcomes in both builds:
  - a member family reached through a module formal;
  - a family pack element;
  - arity through a family formal;
  - arity through a supplied pack length;
  - a family pack whose signature decides selection.
- The suite and the replay are unchanged.
- Family-signature compatibility is decided by declared spellings and domains (`binding.rs:303-343`), so closed type evidence for family formals is sound.
- Caches are unaffected: recipes store facets, and projection happens per caller.
- No program other than F3 changed outcome.

**2.5 Seams.** Constructions stay at 20. The seam's reach widened (P3-1). The seam for a specialization selected among several candidates is unchanged.

**2.6 Rule lists.** All contents are identical to `c46fa30`:
- 17 rejection-permission codes, 5 captured-admission codes, 5 always-hard codes;
- the admission and index facet tables, `E_ARITY` and the negative-index case;
- the untyped-empty-list condition.

The copy in `is_primary_guard_failure` is an equal set.

**2.7 Accounting (P3-030).** `Counters.environment_steps` counts index updates, joins, moves and per-lookup visits. Retained state counts chains, entries and cached answers; an eviction moves entries without duplicating them.

**2.8 Other path tried.** A specialization with several undeduced defaulted formals builds its use environment one formal at a time, but under the family's own environment, so it stays linear: 3,264 → 13,056.

## 3. Risks and next action

- **Stage 4 exit.** Do not accept it on P3-002 alone. The F2 row passes on its own generator while the index introduces a quadratic path that `c46fa30` did not have. Revise `LayerIndex` under P2-1 and rerun the closure tests and the differential probes. The "late side branch" order is shown only through the API; I found no source construct for it.
- **Stage 2 exit.** It is technically satisfied: the replay is unchanged and the seam count is still 20. But the containment's reach falls mostly outside D-4's Gate A population. Before P3-011 is marked passed, pin it and record it (P3-1).
- **Clock tests.** They remain load-sensitive across the whole suite (P3-2, plus the existing `declarations` and `probe_sources` clock tests).
- **Next action.** The lane owner briefs a bounded Stage 4 revision covering P2-1 and adds the P3-1 tests and records. The State axis is then re-reviewed using the probes listed in section 0.
