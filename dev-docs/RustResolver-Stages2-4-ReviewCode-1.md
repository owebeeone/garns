# Rust resolver Stages 2 and 4 — CODE-AXIS RE-REVIEW (round 2, fresh reviewer)

**Review object:** garns member commit `0676d3c`, that is `git diff c46fa30 0676d3c -- native tools` (26 files, 3,357 insertions, 255 deletions). It holds:
- the Stage 2 change (F1 containment, one facet projection, one owner for the rule lists);
- the Stage 4 change (indexed environment lookup);
- remediation round 1 (closed-input narrowing, four more rule sites, persistent lookup maps, growth tests);
- the Stage 4 `Core::lookup` continuation.

The frozen tree is `/private/tmp/claude-501/-Volumes-projects-limbo-garns-wz/21c7da24-f4c0-46fc-a29c-eb0ec52aada9/scratchpad/frozen/s24-rem1/tree`.
**Baseline:** member commit `c46fa30`.
**Date:** 1 November 2026.
**Axis:** Code (architecture, interfaces, call graphs, compatibility; whether the diff does what its controlling document claims and nothing it forbids). I am the fresh reviewer replacing the round-1 Code reviewer. I inherited P2-1 and P3-1 to P3-4 and re-ran each original counterexample. I did not read or ask for the State re-review.

**Verdict: GO.** Findings: P0 0, P1 0, P2 0, P3 0. All five inherited findings are closed (table below). Seven observations that are not findings against this object are in section 3.

## Prior-finding closure table

| ID | Disposition claimed | Verified on the corrected tree, with the original counterexample re-run | Status |
|---|---|---|---|
| Code P2-1: the containment also captured primary fallbacks with closed inputs | Fixed as specified: a fallback among two or more candidates is contained only if the receiver or a supplied argument is non-closed in some facet (`argument_uses.rs:250-296`). | Re-run on a clean build, cold and warm, they equal `c46fa30` in code, message and position:<br>- P14 `E_MEMBER "Sel has no member Key"` 5:76.<br>- P18b `E_TEMPLATE_REQUIREMENT "template requirement is false for Need"` 6:59.<br>- P18 `E_ARGUMENT_KIND` 6:59.<br>- P21 `E_MEMBER` 6:81.<br>- P09 in both candidate orders `E_MEMBER "Selected has no member Key"` 7:46, and 8:46 with three candidates.<br>Every F1-class probe stays contained with `E_CONSTANT_UNSUPPORTED "multiple selected candidates need selection-use recipes"`: P02-P08, P16 and F03. Single-candidate controls are unchanged (P01, P06s, P10, P14s, P16s, P17bs, P18bs, S1-S3, F04).<br>I added 55 F1-shaped programs that `c46fa30` resolved silently (pack spread, pack index, `pack_length`, `Box[Ms]...`, alias pass-through, concept, `not supports`, `and`; six candidate orders). All now fail closed, with zero silent successes. 20 closed-input programs (2 and 3 candidates, ten guard forms) and 12 alias-ignored closed forms equal `c46fa30`. The closure test `p3_011_closed_input_fallbacks_keep_their_c46fa30_diagnostics` passes, and it fails when the round-1 trigger is restored (mutation B). | **Closed** |
| Code P3-1: the containment's reach was unrecorded and unmeasured | Records, five held-back tests and two pins. | D-12 is filed and still open. Contract row T-S21 (section 3.2) and the P3-011 history note exist. The five held-back P3-001 tests assert D3 `Text`, P13A `Integer`, P17b `E_MEMBER` 7:80, R1 `Text` and program 451 `E_MEMBER "F has no member Missing"`. All five pass on a `c46fa30` export. On the object they fail with the contained error: D3 5:58, P13A 5:58, P17b 7:63, R1 7:65, program 451 1:172. The two `t_s01_*` pins pass on the object and fail on `c46fa30`. The affected-record count (at most 11 of 458, exact at Stage 5) is as filed in D-12; I did not recompute it. | **Closed** (count not recomputed) |
| Code P3-2: four inline code tests outside `rules.rs` | The four sites were routed through `rules.rs` predicates. | `grep` for literal code tests finds nothing in `matching.rs`, `capture_patterns.rs` or `admission.rs`. The sites call `family_signature_non_match` (twice), `structural_member_non_match` and `structural_constraint_non_match`. Four unit tests in `rules.rs` pin the lists and predicates. | **Closed** |
| Code P3-3: the R2 clock backstop for F2 was held back | `f2_programs_keep_name_lookup_and_time_linear` was un-ignored. | The test runs in the normal suite: three shapes, direct and probe, 128→512 and 256→1,024 per group. It asserts name-lookup work at most 4.5 times and a best-of-three clock at most 6 times. At load 4.6-5.0 it ran 18 s and printed no "clock not asserted" line, so the clock was asserted. It passes in the clean suite. | **Closed** |
| Code P3-4: repeated lookups regressed, and cost depended on tree shape | Persistent lookup maps replaced the chain index. | My original probes now grow by these factors per fourfold increase:<br>- Side chains off the tip, depths 1-8: work ×4.01, retained ×4.01.<br>- Late branches 1-5 behind: ×4.01-4.03.<br>- Repeated lookup, 2,048→8,192 layers: ×4.00 with and without a side chain (`c46fa30`: ×4.00 repeated, ×15.96 distinct).<br>The test `side_branch_orders_keep_lookup_work_linear` pins side chains of 5-12 layers, 2- and 8-layer branches 1-5 behind, and the repeated shapes. It runs on `Store` and `Uses` at 256→1,024 layers, each at most 4.5 times for work and retained state. | **Closed** |

## Changed-range analysis

The 3,612 changed lines split as: `declarations/` 121, `templates/` 1,220, tests 1,725 (four new files), `tools/template_parity.py` 546.

**Containment narrowing (`argument_uses.rs`).**
- `closed_in_every_facet` reads all six facets through `Facet::project` over `rules::ALL_FACETS`.
- The fallback branch now gives `receiver.member_evidence`. `c46fa30` gave `evidence` (the joined value evidence) when a registry existed, and `receiver.member_evidence` otherwise. For closed inputs both are `closed`, and with no registry it is the same expression, so the two forms are equal.
- The removed `registries.contains_key` test cannot be false for a registered symbol.
- A selected specialization and a single-candidate registry take the recipe route exactly as before.
- No decision representation or code list was added, and no argument was tagged as causal.

**Rule owner and facet projection.**
- `rules.rs` holds the 17-code permission list, 5 admission codes, 5 always-hard codes, the admission and index facet tables, the shape code, the untyped-empty-list condition and three non-match lists.
- All 16 round-1 sites and the 4 new sites call it.
- `Facet::project` is the only facet-to-property match. `capture_uses.rs` no longer has a catch-all.
- I read `index_uses.rs`, `source_binding.rs`, `failed_uses.rs` and `pack_builtin_uses.rs` against `c46fa30`; they are equivalent. Joins from `closed` give identical `EvidenceId`s, and the negative-index test runs only for its code, as before.

**Persistent lookup maps (`model.rs`, `uses.rs`).**
- Design:
  - `LayerIndex<V>` is shared by `Store` and `Uses`. It is a fixed-depth radix trie of 8 levels of 16 slots over 32-bit symbol IDs.
  - A layer is mapped only when a binding layer first extends it. The map is the base's map plus its own bindings, copying 8 nodes per binding.
  - A lookup searches at most one leaf and one map.
- Invariants:
  - A leaf's base is always mapped or absent, by induction in `add`.
  - Every environment is interned through `Store::intern_environment` or `Uses::intern_environment`, the only paths that call `layers.add`. There is no rollback or clone of either store.
- Interface:
  - `Store::binding(&self)` and `Uses::binding(&mut self)` keep their signatures.
  - Additive public items: `Counters::environment_steps` (`Cell<u64>`), `Store::environment_lookup_state`, and `Uses::{parent_environment, local_bindings, decoration, environment_lookup_state}`.
  - `LayerIndex` is `pub(super)`. `Counters` still derives `Default`, `Clone` and `Debug`.
  - `cargo check --locked --workspace --all-targets`, including the PyO3 crate, is clean with no warning in `garns_resolver`.
- `Uses::binding`:
  - Applies only the decorations between the found binding and the query layer, resuming at the nearest decorated layer whose answer is cached.
  - Projected trees with no explicit binding keep the old walk. A fallback cached by `cache_binding` can never shadow an explicit binding, because `use_binding` caches only after a `None` answer and projections are inherited downward.
- Panics and unwraps added to production code:
  - `LayerIndex`: an interning-order `assert_eq!`, three `unreachable!`, and `expect` calls on u32 conversions. `SymbolId` is `u32`, so the symbol-ID `expect` cannot fail.
  - `Uses::extend_environment`: the unique-symbol `assert!`, which mirrors the one in `Store`. Its callers push one binding per formal symbol, or build the vector from maps.
  - The empty sentinel `u32::MAX` is shared by node and entry indices. Reaching it needs 2^32 nodes.
- Retained-state accounting:
  - `retained()` counts trie nodes and entries; the lookup-state methods add the cached answers.
  - The per-layer vectors (`places`, `depths`, `decorated_layers`) are not counted. They are one entry per layer, so they are linear by construction.

**`Core::lookup` chains (`declarations/`).**
- Each header's formal prefix scopes form a chain: position `k` binds formal `k-1`, and `continues` is the scope the first prefix extends. Nested family signatures continue into the enclosing prefix. A lookup reads a chain in one step and then continues.
- Callers are `resolve.rs`, `indexing.rs`, `specializations.rs`, `reference_uses.rs` and tests. All use the unchanged signature.
- `lookup_cache` keys changed from `(ScopeId, String)` to `(ScopeId, u32)` through `lookup_names`. `bind` and `export_alias` still clear it.
- Prefix scopes are written only by `bind`, which mirrors each binding into the chain at its position. `next_prefix` asserts the chain is extended in order.
- Imports bind into file or deployment scopes, never prefix scopes. `resolve_path` in `link.rs` is an uncached walk over the unchanged name tables.
- Scope creation order and every `ScopeId` are unchanged.

**Tests and tooling.**
- `tools/template_parity.py` is in the commit range but is Stage 1.2 capture work. `compare_plain`, `prepare_plain` and `stats` are unchanged (function text compared between the commits).
- The new capture installs wrappers and restores them in a `finally` through `uninstall`.
- I did not review the Python capture code beyond that.

## 0. Evidence base

### Tuple check
- At 05:36 AEDT and again at 06:13 AEDT, `git diff --stat c46fa30 0676d3c -- native tools` gave 26 files, 3,357 insertions and 255 deletions.
- The frozen tree is byte-equal to `git archive 0676d3c native tools` for all 129 files.
- `native/` and `tools/` are unchanged between `0676d3c` and the current HEAD `348c984`.
- The garns working tree was clean at the start. At the end one untracked file had appeared, `dev-docs/RustResolver-Stages2-4-ReviewState-1.md`. It is not mine and I did not open it.
- Against the round-1 snapshot (`verify/combined-s2s4/tree`), 13 files differ and `name_lookup.rs` is new. The differing files are `collect.rs`, `declarations/mod.rs`, `declarations/specializations.rs`, `admission.rs`, `argument_uses.rs`, `capture_patterns.rs`, `matching.rs`, `model.rs`, `rules.rs`, `uses.rs`, `containment.rs`, `environments.rs` and `reproductions.rs`.

### Documents read
- Revision 2: scope 45-73, Stage 0 step 4, Stage 2 190-207, Stage 4 245-257.
- Decision requests (D-12).
- Causal contract sections 1, 2, 3.2, 3.3, 4 and 5.
- Ledger rows P3-001, P3-002, P3-003, P3-011, P3-012, P3-013, P3-016 and P3-030.
- The round-1 Code report, the round-1 State report (not re-read for this review), the merged remediation plan, and the three implementer reports.
- The Stage 0 inventory in the continuation log.

### Runs
Commands in this table were run in a private copy, `$S` = `/private/tmp/claude-501/-Volumes-projects-limbo-garns-wz/21c7da24-f4c0-46fc-a29c-eb0ec52aada9/scratchpad/review2-code`. Logs are in `$S/final/`.

| Check | Result |
|---|---|
| `cargo test --locked --no-fail-fast -p garns_resolver -p garns_values -p garns_syntax` (clean build) | 165 passed, 0 failed, 7 ignored:<br>- Resolver: lib 14, containment 5, declarations 8, environments 10 (+1 ignored), name_lookup 3, packs 7, probe_sources 20, prototype 6, reproductions 2 (+6 ignored), substitution 5, template_goldens 1, template_parity 2, template_sources 52, templates 17.<br>- Syntax: 1.<br>- Values: 6 + 6. |
| `--test reproductions -- --include-ignored` | F2 and F3 pass. F1 fails at 7:31 with the contained error. The five P3-001 tests fail with the contained errors listed in the closure table. This is the held-back design. |
| Context-free replay (release `template_parity`, then `compare-plain`) | 1,701 compared, 1,662 match, 39 differ (32 unavailable, 6 diagnostics, 1 identity/outcome). The output SHA-256 is `39235afcf87343814ce23dc50921e6adea7f44f6f147c10f7949658b37e29a1c`, equal to the recorded `plain-rust.jsonl`. The difference rows and the 39 indices equal `plain-differences-mac.jsonl`. |
| Core dumps of the 1,458 core programs (`core_parity`, same working directory), object against `c46fa30` | Byte-identical, SHA-256 `ad85882fa90da374…`. |
| `cargo check --locked --workspace --all-targets` | Clean. |
| `cargo clippy -p garns_resolver --all-targets`, lint classes and counts | Identical to `c46fa30`. |
| Round-1 probe sets plus mine (set1-set15, file sets 1-2) on the object | 171 programs, 216 name resolutions, cold equals warm in every one. |
| The same sets on a `c46fa30` copy | The comparisons in the closure table. |
| Wide-symbol differential, my own `zz_review_trie.rs`: trie index against a parent walk, symbol IDs across all eight hex digits and `0xFFFF_FFFF` | 1,106,400 semantic comparisons (400 seeds × 70 steps) and 400 causal seeds, all equal. |
| Duplicate-formal programs (Core reports `E_DUPLICATE`; resolver run anyway) | Object equals `c46fa30`: no panic, and `Core::lookup` equals the parent walk at every position. |
| F2 whole programs, release, direct and probe, three shapes, 256→1,024→4,096 per group (up to 8,192 total formals) | Every counter grows ×3.9-4.0 per fourfold increase:<br>- Semantic work.<br>- Causal work.<br>- Name lookups.<br>- Retained state.<br>With several callers of one guard, each caller adds the same linear cost. |
| Best-of-five `resolve` time, release | ×3.7-4.3 at the plan's sizes. See section 3 for larger sizes. |

### Mutation checks (my copies, each in its own target directory)

| Mutation | Result |
|---|---|
| A: swap Kind and Type in the reverse facet construction (`guard_projection.rs:100-101`, outside the diff) | All 11 suites pass. Not pinned. |
| B: restore the round-1 trigger in `argument_uses.rs` | Only `p3_011_closed_input_fallbacks_keep_their_c46fa30_diagnostics` fails. |
| C: replace the six-facet closed check by the value facet alone | All suites pass, including `environments` and `name_lookup`, and every probe set is unchanged. |
| D: `at <= position` to `at < position` in `prefix_binding` | `named_cases_match_the_parent_walk`, `systematic_declarations_match_the_parent_walk` and several `template_sources` tests fail. Pinned. |

### Methodology note
After my first mutation runs I found that cargo reuses one compiled library across source trees of identical layout that share a target directory. Freshness is checked by file times against relative dependency records. An earlier duplicate-formal output that looked like a regression (`E_NAME` for `type X = X`) came from this artifact: the library was still the mutation D build. I then ran `cargo clean -p garns_resolver` in the object's target directory and re-ran every result above from a clean build of the frozen tree. The clean results are the ones reported here.

## Problem, requirement provenance, and scope

**Requested outcome.** Revision 2 Stage 2 asks for:
- F1 containment (P3-011);
- one exhaustive facet projection (P3-012);
- one owner for the rule lists with their contents unchanged (P3-013).

Revision 2 Stage 4 asks for indexed first lookup of binding prefixes in `Store` and `Uses` (P3-002) with semantic lookup accounting (P3-030). The `Core::lookup` continuation is needed for the Stage 4 time criterion at 512→2,048 total formals.

**Does the remedy address the problem?** Yes.
- F1 is contained: no silent success in any program I could build.
- F3 is fixed in the normal suite.
- The rule lists have one owner.
- F2 is linear in work, retained state and `Core` name lookups.

**Component authorization.**
- All `native/` changes are under `native/resolver`, including its declarations.
- No Cargo or dependency file changed.
- `tools/template_parity.py` is Stage 1.2 and is editable under revision 2.
- Each change traces to revision 2 (Stages 2 and 4, and 1.2 for the tool), to a round-1 finding in the remediation plan, or to the 04:25 continuation authorization. That authorization rests on a demonstrated need: `Core::lookup` grew ×15.9 per fourfold increase.

**Constraints not traced to authority.** None. Two points for the record:
- The containment still reaches valid programs by design (revision 2 permits it; D-12 is open).
- `E_CONSTANT_UNSUPPORTED` constructions are still 20. Literal occurrences moved from 22 to 24: the always-hard list entry moved to `rules.rs`, plus two test literals.

## 1. Findings

None open. My attacks are listed in section 2.

## 2. Invariant analysis

Attacks that failed are part of the result.

**Containment.**
- Closed-input fallbacks equal `c46fa30` by construction and in 32 sweep programs plus the round-1 set.
- No F1 leak. The shapes tried:
  - pack spread, pack index, `pack_length`, `Box[Ms]...`, alias pass-through and concept;
  - `not supports` and `and`;
  - a family reached from an imported file;
  - a family-signature program (H3);
  - three candidates in six orders.
- The same program reached by a closed caller and a dependent caller, in four resolution orders and cold and warm, gives `E_MEMBER` for the closed caller and the contained error for the dependent one.
- A contained failure never turns soft. `E_CONSTANT_UNSUPPORTED` is in the always-hard list and absent from the permission list.
- Ordinary resolution outside probes is unchanged (P15, W).
- The claim in D-12 that the containment fires "only" when inputs carry evidence holds.

**Rule lists.**
- Extracted contents equal `c46fa30`.
- The remaining literal code decisions are outside the four sites and outside the routed set: `guard_uses.rs:103`, `specializations.rs:322`, `source_binding.rs:273` (rewrite target), `guard_proofs.rs:171`, `reference_uses.rs:96`, and the evaluator tests.

**Facet projection.**
- `Facet::project` is exhaustive. The six-token test passes.
- F3 gives a hard `E_MEMBER`. The pack-signature (G2) and single-candidate (G4) soft cases stay soft.

**Stage 4.**
- The persistent maps equal the parent walk in all differential runs.
- A cached projected fallback can never shadow an explicit binding.
- The decoration walk compares depths with `>`. A binding layer is never decorated, because decorated layers have no bindings.
- Duplicate symbols in one layer cannot occur on a reachable path.
- No rollback or clone exists, so the layer, depth and decorated vectors cannot desynchronize.
- The F2 counters grow exactly ×4.0 at sizes up to 8,192 total formals, on direct and probe forms, with one or several callers.

**`Core::lookup`.**
- It equals the parent walk on duplicates, nested signatures, shadowing, imports and deployments, and on my duplicate-formal programs.
- Cache poisoning across positions is impossible, because the key includes the scope and each prefix scope has a unique position.
- Imports and `export_alias` never write prefix scopes.

**Repository rules.**
- Every control-flow body is braced. The only `#[cfg]` are the two `#[cfg(test)] mod tests { … }` blocks (`rules.rs`, `uses.rs`), which are enclosing modules.
- No attribute moved to another declaration.
- CRLF files (`declarations/mod.rs`, `collect.rs`, `source_binding.rs`, `pack_builtin_uses.rs`) are CRLF on every line.
- `p3_011_a_dependent_fallback_is_unsupported_never_a_wrong_hard_error` passes on `c46fa30` and accepts success as well as the contained error, so its name over-claims. It is the same condition round 1 noted. The `t_s01_*` tests and `p3_011_two_inapplicable_candidates_never_turn_f1_into_a_success` are the real pins. This does not block.

## 3. Risks and next action

**Observations, not findings against this object.**
1. **D-12 footprint.** Valid programs and later independent errors are contained until Stage 3 slice 1. P17 (the `E_ARGUMENT_KIND` variant of P17b: `E_ARGUMENT_KIND` 7:59 at `c46fa30`, `E_CONSTANT_UNSUPPORTED` 7:63 on the object) has the same cause as P17b but no held-back test. The Gate A count (at most 11 of 458) is an upper bound I did not recompute.
2. **P3-013 owner rows.** The contract assigns T-C03 (`guard_uses.rs:103`), T-C21 (`specializations.rs:322`) and T-C22 (the rewrite target at `source_binding.rs:273`) to P3-013, and they still decide inline. The cells amendment already lists the T-C21 conflict and asks Stage 2 for a T-C03 isolating test that is not present. P3-013 should not be marked passed until the owner decides: route them, or record the narrowing.
3. **Pin gaps.**
   - Mutation C: the six-facet strictness is unpinned. I found no program where the value facet alone differs from all six, so this is a hypothesis.
   - Mutation A: the reverse facet-to-property construction in `guard_projection.rs:99-104` is unpinned. It is outside the diff, pre-existing, and not a requirement of P3-012.
   - A suggested follow-up is a six-token test of `projected_argument`.
4. **Projected trees.** Absent-name lookups in a projected tree still walk every layer, as at `c46fa30`. This is a forward risk for Stage 3 projections, which build such trees. No current program shows it.
5. **Index cost beyond the plan's sizes.**
   - Each mapped binding costs 8 nodes of 64 bytes (about 512 bytes), against about 16 bytes before.
   - Peak resident memory of an F2 program, release: 23 MB (128 formals), 37 MB (2,048), 85 MB (8,192), 266 MB (32,768; 318 MB in the probe form).
   - Best-of-five resolve time per fourfold increase is ×3.7-4.3 at the plan's sizes (256→1,024 per group). It drifts to ×4.3-6.3 at 1,024→4,096 and 4,096→16,384 per group, with every work counter at exactly ×4.0. This is consistent with memory-hierarchy effects but I did not isolate it. No requirement covers these sizes.
6. **`lookup_names` growth.** It grows by one string per distinct looked-up name and is never cleared. This is bounded by the program text.
7. **Process hazard.** Do not share a cargo target directory between two checkouts of the same layout. A stale compiled library gets reused and can produce a false regression or a false pass (see the methodology note).

**Not verified.**
- The Gate A record count.
- The Python capture code beyond wrapper restoration.
- The State-axis items (retained-state bounds, clock stability under load).
- A Windows build.

**Next action.**
1. No correction is required for this verdict. The lane owner records the five closures per its process.
2. Decide the P3-013 residual rows (observation 2) before marking P3-013 passed.
3. Add a held-back test for P17 with the P3-001 tests, and optionally the follow-up pins in observation 3.
4. Re-measure the larger-size time drift and per-binding memory at the Stage 6 R2 audit (observation 5).
