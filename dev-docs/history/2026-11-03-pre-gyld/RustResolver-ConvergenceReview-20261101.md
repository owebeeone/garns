# Rust resolver with variadic templates: convergence review

**Review object:** the in-progress Rust resolver in the `variadic` local lane
(`D:\projects\limbo\garns-wz-variadic`, member `garns`): member HEAD `dd0e87a`
(31 October 2026 19:14 +11:00) plus the dirty and untracked Phase 3/4 tree described
in RustResolver-Phase3-Log.md and RustResolver-Phase4-Log.md; root HEAD
`b49b11f9d5de69e60658ecdca8ac6b565bd65242`. Controlling documents:
RustResolver-ImplementationPlan-DRAFT.md (the plan), VariadicTemplates-DRAFT.md and
VariadicTemplates-ImplementationPlan-DRAFT.md (the language rules), RustResolver-Phase0-Log.md
section 5 (P0-1).
**Date:** 1 November 2026 (Sydney). **Reviewer:** independent, read-only, single reviewer at
the operator's request (quota-constrained; no fan-out).
**Scope and boundary (stated before work began):** read-only on the Rust code, the plan, the
logs, the Python reference and the replay evidence under `garns/target/rust-takeover-01a19126`.
The only file written is this review. No code change, no commit, no push, no formatting, no
edit to any log. The Mac workspace copies are reference only. Commands run on the host were
`cargo check` and `cargo test` only (section 2); they wrote nothing but build output.
**Question asked:** is there a design flaw, and will the current plan converge?

**Verdict: converges with a named change.** The semantic core of the plan (interned terms and
packs, pack-aware binding, first-order sequence deduction and subsumption, H2 family
matching, D5 indexing, the exact evaluator with H6, memoized recursion on a sized thread) is
sound, matches the plan's data model, passes 140 Rust tests and 1,458/1,458 core parity, and
its remaining Phase 3 items are bounded corrections (section 5.2). The part that has not
converged is the causal failure service: the implementation of the reference's rule that a
failure rejects a candidate only when it is caused by a substituted argument inside an
immediate substitution context. The plan names that rule in one line (plan 177-178) as
"transactions over the resolver's logs", the language plan defers to "existing causal-context
rules" (variadic plan 847-849), and neither document states the decision procedure: which
operands, which facet of an operand (value, kind, type, validity, shape, member) and which
nesting of probes decide hard versus soft, construct by construct. The implementation is
discovering that procedure by cases. It now occupies 18 modules and 5,542 of the 12,060
templates lines (46%), carries 20 fail-closed `E_CONSTANT_UNSUPPORTED` seams of which 15 are in
those modules, needs a proof-abstraction cache whose eligibility domain is grown by enumeration
to keep R1, and its remaining-work list is the same at the end of the Phase 4 log as at its
start (section 5.1). The parity figure quoted at every milestone, 1,662/1,701, excludes every
speculative record by construction (`tools/template_parity.py:276-280`), so it measures the
converged half and not the unconverged one. No evidence shows the architecture must be
abandoned, and no component is mathematically unbounded: every recursion is depth-budgeted and
every search is memoized. But nothing filed defines when the causal service is finished, so
"continue as is" will keep producing green milestones without demonstrating closure. **The single
most important change: write the causal rule down as a finite table derived from the Python
reference's recorded rejections, make contextual (speculative) replay the acceptance measure
for it, and hold Gate A to the plan's Phase 3 list without it** (section 5.3, option 3 with 2). A
parallel review filed on the host the same night under a different file name reaches a
compatible verdict and adds two reproduced correctness defects and one reproduced quadratic
lookup that this review did not find on its own (section 11).

## 1. Questions for the operator

The files do not say the following; the answers change the weight of several findings.

1. **How long is "a long time"?** The evidence fixes wall clock: the Rust plan was committed at
   13:09 on 31 October, Phase 2 closed at 19:14, the takeover began about 20:00 (first capture
   file 20:08), and the host holds 51 test-run logs stamped between 21:00 and 23:57, one every
   3.5 minutes on average. Phases 3-4 therefore took about four hours of wall
   clock and the whole Rust effort about eleven. Is the concern elapsed time, the number of
   sessions or continuations, token cost, or the absence of a visible endpoint? If sessions:
   how many, and were Phases 0-2 and 3-4 produced under the same agent configuration?
2. **What is the acceptance criterion for "done"?** Gate A (Phases 2-3 as the plan lists them),
   Gate B, or the Phase 7 switch-over? The hold assessment records that treating the full
   Phase 4 causal service as a precondition for Gate A was the agent's sequencing choice, not
   an operator requirement (Phase 3 log 318-328). Is that correct?
3. **Are variadics required by a concrete example?** No v2 exploration document mentions packs
   or variadics (search of GarnsV2DesignCheckpoint.md, LanguageChangeRegister.md and the
   geymsla-garns-v2 specimen: zero hits; these live only in `garns-old-wz/garns-old/dev-docs`
   on the Mac). The one concrete consumer is Elaboration-DRAFT.md's `FieldsFrom[...Specs]`
   (Elaboration-DRAFT.md 165-203), itself a proposal ("Every new syntax form here is
   proposed", line 167); the exploratory verdict says variadics are "required for the proposed
   pack-driven variable-length elaboration interface, not for every fixed schema"
   (VariadicTemplates-ReviewVerdict.md 14-17). Is elaboration's `FieldsFrom` the example that
   justifies the feature, and does the 11 October v2 pivot change this lane's priority?
4. **Is the Python reference's hard/soft behavior itself the authority**, bug for bug, or may
   the Rust resolver adopt a stated rule (section 4.2) and list the differences as R8 does?
5. **May the uncommitted tree be committed on a lane branch** for review safety? 12,060 lines of
   `templates/`, 2,420 of `values/` and 3,200 of tests exist only on disk (section 9, O7). This
   review did not commit anything.

## 2. Evidence base

Read in full: the plan; the Phase 0, 2, 3 and 4 logs; the Gate 0 checkpoint; the architecture
review; VariadicTemplates-DRAFT.md sections on classification, failure ownership, consumption
and identity (104-215, 321-391, 444-474); VariadicTemplates-ImplementationPlan-DRAFT.md sections
2-8 (52-855); Elaboration-DRAFT.md 160-210; `native/resolver/src/templates/{mod,model,uses,
matching,capture_patterns}.rs` and `intern.rs`, `stack.rs` in full; `resolve.rs` 20-256 and its
item index; `specializations.rs` 588-700; `guard_proofs.rs` 1-130; `reference_uses.rs` 540-585;
`parity.rs` 120-150; `declarations/model.rs` 280-330; every module's header comment; every
test name; the golden README and one fixture pair; `tools/template_parity.py` 1-80 and
239-345; the Python reference's `substitution_context.py` in full, `model.py` 110-129,
`templates.py` 290-330, `specialization.py` 215-240 and 330-350; the v2 checkpoint 143-166 and
413-447 and register L7 177-200 (Mac, `garns-old-wz`). Evidence files pulled from the host:
`plain-differences.jsonl` (39 rows), `rust-tests-latest.log`, `clippy-latest.log`, the
`target/rust-takeover-01a19126` directory listing (74 files, 20:08 to 00:00).

Executed on the host in `garns\native` (Rust 1.96.0, cargo 1.96.0, Windows), started
2026-10-31T13:12:46Z (00:12 Sydney, 1 November), finished 13:13:39Z:

| Command | Result (verbatim counts) |
|---|---|
| `cargo check --locked --workspace --all-targets` | exit 0; `garns_values` (lib) 8 warnings, (lib test) 4 warnings; 20 warning blocks in all, all `dead_code` in `values/src/nfc_tables.rs` and friends |
| `cargo test --locked --workspace --no-fail-fast` | exit 0; **140 passed, 0 failed, 0 ignored** across 13 binaries with tests: `garns_resolver` unit 9, `declarations` 8, `packs` 7, `probe_sources` 20, `prototype` 6, `substitution` 5, `template_goldens` 1, `template_parity` 2, `template_sources` 52, `templates` 17, `garns_syntax/linear` 1, `garns_values` unit 6, `evaluation` 6; doc-tests 0 |
| host `clippy-latest.log` (31 Oct 23:57, not rerun) | 112 warnings, 0 errors: 56 "`Err`-variant returned from this function is very large", 18 "too many arguments" (8-12 of 7), 9 large-variant closures, 5 dead constants, 3 very complex types, others |
| host `rust-tests-latest.log` (23:57) | same 140/0 totals as the fresh run |
| `git diff --stat` (tracked) | 12 files, +204/-11: `Cargo.toml/lock`, `declarations/{mod,model,packs,references,collect,link}.rs`, `cst.rs`, `lib.rs`, `tests/packs.rs` |
| `git diff --check` | 260 lines of whitespace/line-ending findings (as the hold assessment reports) |
| `git status` | 32 untracked `templates/*.rs`, `values/`, `declarations/specializations.rs`, 7 test files, `tests/data/`, `tests/support/`, 2 examples, 2 tools, 2 logs |

Line counts (`wc -l`, host tree copied byte-exact): workspace 22,706 Rust lines; `templates/`
12,060 in 32 files (`resolve.rs` 1,398; `reference_uses.rs` 929; `specializations.rs` 858;
`source_binding.rs` 797; `uses.rs` 700; `matching.rs` 684; `model.rs` 632); `values/` 2,420;
`declarations/` 2,793; `prototype.rs` 721; resolver tests 3,209 plus 442 lines of `.garns`
fixtures in 10 pairs. Evidence-side modules (`uses`, `*_uses`, `capture_patterns`,
`condition_proofs`, `guard_proofs`, `guard_projection`, `guard_pack_projection`) total 5,542
lines, 46% of `templates/`; the causal tests (`probe_sources.rs`, `substitution.rs`) 990 lines,
31% of resolver test code. For comparison the Python promoted route's template machinery
(`templates.py` 622, `specialization.py` 447, `template_core.py` 165, `substitution_context.py`
137, `concepts.py` 232, `constant_values.py` 103, `expression_probe.py` 180) is 1,886 lines, plus
`semantics.py` 1,259 and `values/evaluator.py` 398. The ratio is not itself a finding (Rust is
denser in declarations, variadics are new, and nonquadratic structures cost lines); the 46%
share is.

Timeline (git author dates, +11:00; file times from the host listing):

| When | Event |
|---|---|
| 30 Oct 13:47 | first heterogeneous variadic draft (`ad7f8ea`) |
| 30 Oct 20:14-20:51 | dual exploratory reviews, GO; classification amendment |
| 30 Oct 21:11-23:04 | closing design + implementation plan draft; square-bracket switch merged |
| 31 Oct 07:18-08:20 | operator decisions D2/D4, H2, H6 |
| 31 Oct 13:09 | Rust resolver plan (`10a92dd`); 13:19 review fixes |
| 31 Oct 13:39-14:55 | Phase 0 (R8 fix, canonicalization, harness, inventory, log) |
| 31 Oct 15:00-15:16 | D1 grammar, workspace, prototype, Gate 0 checkpoint (performance GO) |
| 31 Oct 15:39-15:54 | P0-1 rules decided; `E_ALIAS_CYCLE` for type cycles |
| 31 Oct 16:01-17:14 | Phase 2 core, split, architecture review applied |
| 31 Oct 19:14 | Phase 2 pack rules (`dd0e87a`, HEAD) |
| 31 Oct ~20:00 | takeover; capture `programs.json` 20:08, Python records 20:10 |
| 31 Oct 21:00-23:57 | all 32 `templates/*.rs` written or last modified (21:17-23:54); 51 test-run logs, one every 3.5 minutes |
| 31 Oct 23:52 | Phase 4 log last modified (14 continuation sections) |
| 1 Nov 00:00 | hold; `pause-state.json`; hold assessment inserted at Phase 3 log line 226 |

## 3. What "variadic templates" means here, and what exists

The feature is the language plan's D1-D8 plus holes H1-H3 and H6 (variadic plan 52-555):
heterogeneous compile-time argument packs, one trailing pack per primary header and several
per specialization header, four expansion forms, first-order sequence deduction with
subsumption ordering, `Pattern...[I]` plus two builtins, pack identity by ordered element
identity, relaxed family matching through one `satisfies` relation, classification of each
element once by syntax shape and receiver dispatch, consumption through the scalar admission
checks without re-formation, and compile-time constant list indexing. The Rust plan adds
R1-R8: no quadratic algorithms with counter tests, parity with the Python promoted route, one
depth setting with a sized thread, determinism, external contracts, and three correctness fixes.

### 3.1 Plan items against the tree

State: **done** (implemented and exercised), **partial**, **not started**, **changed** (differs
from the plan text). Evidence is file:line in the host tree or a log line.

| # | Plan item (source) | State | Evidence |
|---|---|---|---|
| 1 | Interned identities, hash-consing, fixed-key hashing (plan 52-55, 118-121) | done | `intern.rs:4-14` `BuildHasherDefault<DefaultHasher>`; `model.rs:217-242` `Store` of interners; `semantic.rs:86` canonical equality |
| 2 | Packs as shared slices, O(1) tails, dependence prefix counts (plan 161-171; D6) | done | `model.rs:129-136,224-227,377-437`; `packs.rs`; test `peeling_shared_packs_and_indexing_do_not_scan_or_copy_their_prefixes` |
| 3 | Instance identity = (declaration, environment, creation, surface, role owner) (plan 167-171) | done | `model.rs:164-171` `InstanceKey`; test `instance_identity_includes_creation_surface_and_role_owner` |
| 4 | Memo per (operation, instance/term, mode); in-progress set for cycles (plan 174-176) | done | `resolve.rs:29-32,46,48` memo maps; `resolve.rs:225-254` `Memo::Busy` gives `E_ALIAS_CYCLE` |
| 5 | Depth counter on a sized thread; budget before overflow (R4) | partial | `stack.rs:9-36` (16 KB/level + 16 MB); `model.rs:619-631` one counter, one code `E_ALIAS_LIMIT`; concept path renamed at `conditions.rs:263`; `E_INHERITANCE_LIMIT` absent (Phase 5); `--max-template-depth` option absent (Phase 6); only `prototype.rs` tests 65,536; Gate 0 requires production remeasurement before Gate A (Gate0 105-107) |
| 6 | Candidate substitution with explicit transactions and exact rollback (plan 177-178) | changed | no journal exists (grep `rollback|transaction|journal|snapshot`: only comments at `matching.rs:1-2`, `admission.rs:78`); failures are returned as `Answer` values, not logged, so nothing needs rollback yet; `Session.queries` keeps `Done` entries created inside rejected candidates (`resolve.rs:245-252`); Python has a journal (`substitution_context.py:28-51`); R6 report logs that need it are Phase 6 |
| 7 | Pack-aware binding, fixed-first, one pack slot, defaults seeing earlier bindings (Phase 3; D2) | done | `binder.rs:10-26` one schedule, two hosts; `binding.rs:17-27,224-268`; `source_binding.rs:137-275`; tests `fixed_defaults_use_prior_bindings_and_the_pack_keeps_one_slot`, `value_formation_and_defaults_see_the_earlier_fixed_bindings` |
| 8 | H3 classification by syntax shape with receiver dispatch; H1 no re-formation | partial | `resolve.rs:256-274` constant vs reference view; `resolve.rs:827-960` bracket dispatch (builtin 832, family 848-858, constant index 867); union/`optional[X]` type formation missing (hold 301, query 1780); `E_PACK_ELEMENT_RUNTIME` is emitted nowhere (code list, section 2); `row(R)` constructor classification missing (queries 17036, 17056); H1 tests `expansion_elements_do_not_receive_scalar_auto_application`, `captured_families_are_never_reformed_or_auto_applied`; H1 diagnostic wording/note not done (hold 275) |
| 9 | Expansion: direct, elementwise, zip, concatenation; pending stays pending (D3) | partial | `binding.rs:110,356-453` `Expansion`, `expand`; `resolve.rs:1359-1393` `expand_syntax`; `E_PACK_LENGTH_MISMATCH` at 4 sites; general pending-to-concrete rechecking driver not finished (Phase 3 log 142-145; hold 277); `pending_pack_expansion_is_retained_for_rechecking_after_binding` |
| 10 | Registration, deduction, ordering with sequence terms; several packs per specialization; alpha-normalized duplicates (D2/D4) | done | `matching.rs:53-91` `Registry`; `152-303` `match_at`; `328-365` `match_sequence`; `379-412` `rank` (documented O(m²)); `558-684` `pattern_key`; `specializations.rs:588-700`; P0-1 rules 2-4 (`matching.rs:289`, tests `the_primary_public_formal_is_visible...`, `unused_specialization_formals_...`) |
| 11 | D4 seven worked rows and H2 thirteen rows as tests (variadic plan 212-220, 429-443, 722, 770) | not started | no test contains `Tuple[A...], Tuple[B` or `Opt[`; `Rest...]` only in `packs.rs`/`prototype.rs`; `Head` only in probe fixtures; the hold assessment says the same (rows 278-279) |
| 12 | H2 `satisfies`: length, kinds, exact constraint tokens, reversed nesting, completion against the formal | done | `binding.rs:270-355`; `model.rs:586-589` spelling interned; `matching.rs:191-206`; `family_uses.rs`; tests `family_matching_handles_pack_positions_defaults_and_reversed_nested_signatures`, `family_constraint_proof_uses_exact_tokens_instead_of_resolved_alias_identity`; golden `defaults.garns` |
| 13 | D5 `Pattern...[I]`, `pack_length`, `pack_element`, shadowing, cross-form identity | done | `indexing.rs`; `binding.rs:454-495`; `model.rs:70-73`; `resolve.rs:832`; tests `source_pack_indexing_builtins_and_elementwise_indexing_share_identities`, `pack_builtin_shadowing_uses_normal_lexical_binding`, `pack_index_errors_and_pending_lengths_are_positioned` |
| 14 | D8 admission with fail-closed `E_CONSTANT_UNSUPPORTED`; structural surfaces | done | `admission.rs:90-148,149-260` (fail-closed at 141, 241, 256); `binding.rs:125-223` (215); `E_FAMILY_RESULT_SURFACE` (`template_sources.rs`) |
| 15 | H6 constant list indexing in one evaluator; exact integers, NFC text, typed lists | done (crate) | `values/src/evaluate.rs` 663 lines (`Host` trait 13-30), `validity.rs` 419, `constants.rs`; test `source_constants_use_exact_arithmetic_typed_empty_lists_and_h6_indexing`; "full evaluator parity" not established (Phase 3 log 175-176) |
| 16 | Conditions and concepts: `requires`/`requires all`, `supports`/`evaluate`, recursion, cycles (Phase 4) | partial | `conditions.rs:100` `condition_uncached`; `condition_proofs.rs`; `resolve.rs:46`; tests `explicit_value_conditions_control_primary_and_candidate_requirements`, `concepts_evaluate_specializations_defaults_and_recursive_value_arguments`; `supports` under NOT and mixed IMPLIES excluded (Phase 4 log 419-421; `capture_uses.rs:276`) |
| 17 | Causal rule: reject only inside an immediate context when caused by the substituted argument; selected-body barrier (variadic plan 847-849; P0-1 rule 1) | partial | `uses.rs:610-699` `Substitution`, `can_reject` with code whitelist 676-697; `uses.rs:42-59` six evidence facets; 18 use-side modules; 15 fail-closed seams (section 4.2); remaining list unchanged (section 5.1) |
| 18 | R1 for guard proofs across callers (recipe cache) | partial | `guard_proofs.rs:14-29` facets/recipes; `92-108` eligibility; domain grown in four steps (Phase 4 log 396-399, 445-453, 457-470, 477-484); "pack, list and captured-owner guard recipe reuse still require work" (452-453) |
| 19 | R2 counters and scaled tests per dimension (plan 65-85) | partial | `model.rs:180-196` `Counters`; sizes present: 64/256 (`declarations.rs`, `template_sources.rs`, `templates.rs`), 256/1,024 (five files), 1,024/4,096 (three files), 10,000 tails; absent: 65,536 on any production path, zipped output 100/400 (no `400` in tests) |
| 20 | R3 parity: core; templates | partial | core 1,458/1,458 (Phase 3 log 103-113); context-free template queries 1,662/1,701 of 28,460 recorded (`template_parity.py:242,263-299`); contextual replay not built; harness report/graph compare not run |
| 21 | R5 determinism | done (design) | `intern.rs:4-5`; vectors beside maps for order; two-run suite identity (plan 292) not yet recorded |
| 22 | Phase 5 composition, inheritance, worlds; Phase 6 graph adapter, entry points, CLI option; Phase 7 switch-over | not started | `inherits`, `world` appear in no test; `parity.rs:22-150` is a phase-scoped replay adapter ("not the public graph adapter", `parity.rs:1-2`); 12 of 39 differences wait on Phase 5 (hold 305-307) |
| 23 | Gate 0 dual review; Gate A | not started | Gate0 5-6, 114; Phase 3 log 396-398 |
| 24 | D1 grammar, Phase 0 baseline, Phase 2 core and declaration-time pack rules | done | Gate0 41-61; Phase 2 log; `declarations/packs.rs`; `tests/packs.rs` 7 tests |

### 3.2 Items reworked more than once

"Why" is taken from the logs' own words; the count is of distinct rewrites of the same
mechanism, not of bug fixes.

| Mechanism | Times | What changed each time | Why (log) |
|---|---|---|---|
| Scalar/default formation order | 2 | binding formed scalars before earlier slots bound → one shared `binder.rs` schedule with structural and source hosts → the same schedule decorated again for causal argument uses | `Values[Integer, []]` and `Next = N + 1` regressions (Phase 3 log 185-193); causal arguments need the identical schedule (Phase 4 log 169-171) |
| H2 constraint proof | 1 | interned constraint term IDs → exact token sequences | aliases with different spelling passed the conservative proof (Phase 3 log 133-137 → 415-417) |
| Authored vs canonical reference identity | 2 (+1 open) | transparent aliases only → named `type` keeps its authored reference beside the canonical one → alias query references keep their authored declaration; applied name aliases and the graph facade still pending | deduction needs structural identity while the reference reports authored identity (Phase 3 log 405-413; Phase 4 log 99-101) |
| Evidence granularity | 5 | one evidence set per use → kind separate from value → type separate from payload → shape (length) separate from elements → validity → member; six facets in `uses.rs:42-59` | "a single aggregate of all operands is insufficient" (Phase 4 log 175-176, 215-221, 329-337, 423-424) |
| Use memoization keys | 2 | alias uses keyed (declaration, environment, token) → use queries keyed (syntax, scope, semantic environment, token, use environment) → active alias expansion also keyed by semantic declaration/environment | each occurrence needs its own site; recursive applications evaded cycle detection through fresh use environments (Phase 4 log 131-132, 184-186, 252-254) |
| Guard proof reuse (R1) | 4 (+1 open) | direct per-caller evidence → recipe cache for scalar/nominal/uncaptured inputs → nested instance bindings lazily → virtual pack/list projections and captured owners → reached index errors use the primary guard's replay proof; pack/list/captured-owner reuse still open | guard chain 2→8 levels grew work 110→7,670 (Phase 4 log 386-387); then each new input shape missed the cache (396-399, 445-453, 457-470, 477-484) |
| Independent-sibling validation after a dependent failure | 3 (+1 open) | alias operands → written suffix arguments after a failed receiver → scalar siblings after an expansion-planning failure; "other failed expansion patterns and prefix-dependent admission still need broader partial-binding validation" | the draft's rule that a dependent mismatch must not hide an independent invalid element (draft 329-331; Phase 4 log 150-153, 249-251, 305-308) |
| Nested `supports` probes | 4 | not equivalent to evaluated guards → requirements note → first milestone with inner token and outer projection → deep-chain recipe reuse → multi-context pack proofs with a segment tree | an unrelated outer argument must not soften a closed inner failure (Phase 4 log 314-316, 327-347, 349-382, 384-418) |
| Specialization discovery | 1 | top-level registration → nested candidates discovered in selected bodies' lexical scopes | deferred in the first milestone (Phase 3 log 142-143 → 423-426) |
| Family-formal completion | 2 (+1 open) | formal defaults first → result-surface check after completion → completion through the decorated source binder; result-surface diagnostics still hard in the causal path | H2 completion and `E_FAMILY_RESULT_SURFACE` (Phase 4 log 12-14, 264-270, 281-282) |
| Pattern capture projection | 2 (+1 open) | semantic matching only → a second traversal (`capture_patterns.rs`) for flat candidates → constructors and higher-order patterns; guarded and multiple candidates open | selected captures need causes per facet (Phase 4 log 486-509, 511-540) |

Four of the eleven rows are the same root under different names: evidence granularity, use
memo keys, guard proof reuse and nested probes are all consequences of tracking provenance
per use beside hash-consed identities (section 4.2).

## 4. Design judgment

### 4.1 Sound and implemented

The plan's representation is in place and is the right one for the stated language: a term
is an interned node whose children are IDs (`model.rs:75-162`), a pack is a slice of a shared
backing array with per-array prefix counts so that every peeled tail answers "dependent?" and
"needs replay?" in O(1) (`model.rs:224-227,395-405`), an environment is an interned sorted
binding vector with a lookup cache (`model.rs:173-178,494-519`), and an instance is an interned
key (`model.rs:164-171`). Sequence patterns are a term kind (`model.rs:131-134`), matched by the
D4 rule exactly as written (`matching.rs:328-365`: `k <= n`, tail binds the rest, a sequence
against a sequence keeps the other tail), with subsumption as the same matcher in `Ordering`
mode and a complete pairwise dominance relation (`matching.rs:379-412`), which is the plan's
documented quadratic exception with its own counter test. Alpha-normalized pattern keys make
duplicate detection linear (`matching.rs:558-662`). H2 `satisfies` follows the four rules with
reversed nesting (`binding.rs:270-355`). Indexing forms only the selected element. Every
recursive function takes a depth and calls `Store::frame` (`model.rs:619-631`) on a thread sized
by `stack::run` (`stack.rs:25-36`), and a panic becomes `E_INTERNAL` (R8). Hashing is fixed-key.
Core parity is 1,458/1,458 and the 140 tests include counter tests on seven dimensions. The
Gate 0 measurements (1,040 B and 3-6 µs per level; plan targets 8 KB and 20 µs; Gate0 83-91)
remain the only production-scale depth evidence, and they are for the prototype.

This half can express what the plan asks: four parameter categories and more (`Category`,
`model.rs:21-37`: type, intent, target, policy, component, value, record, role, projection,
order, fields, assignments, module, family, concept), defaults that see earlier bindings,
argument equivalence by canonical identity with authored references kept apart
(`semantic.rs`, `Term::Declared { transparent }`), instance identity with creation paths, and
cycle refusal by in-progress memo entries. Its remaining Phase 3 items are listed in the hold
assessment's table (Phase 3 log 273-281) and in section 5.2 here; each is a bounded correction
with a named test.

### 4.2 The decision procedure the plan never named: the causal failure rule

The language inherits from the Python promoted route the rule that a typed failure during
candidate substitution rejects the candidate only when (a) the innermost boundary is a
dependent interface, not a selected body, and (b) the failure's dependence set contains the
current candidate's token (`substitution_context.py:66-73`). Dependence rides on every Python
`Ref` as `substituted: frozenset` (`model.py:119`) and is unioned by hand at each site
(`templates.py:303`, `specialization.py:334,337-338`; 131 occurrences of `substituted` and 293 of
`dependent` in the frontend). Python can afford that because a `Ref` is a fresh object per use.

The Rust plan chose hash-consed identity (R1), which is correct for cost but means a term has
no "use": `F[M]` reached through a probe and `F[M]` written in a closed default are one ID.
The implementation therefore builds a second structure in parallel: `ArgumentUse` carries a
term ID plus six evidence IDs (value, kind, type, validity, shape, member), a use environment,
a use pack and two links (`uses.rs:42-59`); evidence is a hash-consed join DAG with memoized
membership (`uses.rs:101-126,181-200,570-606`); use environments mirror semantic environments
(`uses.rs:68-75,350-400`); use packs mirror packs with prefix, suffix and segment-tree unions so
that a tail's evidence is O(1) and an interior slice O(log n) (`uses.rs:487-569`). Every semantic
operation reachable from a probe then needs a use-side twin: `reference_uses`, `value_uses`,
`argument_uses`, `expansion_uses`, `index_uses`, `pack_index_uses`, `pack_builtin_uses`,
`family_uses`, `failed_uses`, `type_uses`, `guard_uses`, `capture_uses`, `capture_patterns`,
plus `condition_proofs`, `guard_proofs`, `guard_projection`, `guard_pack_projection`. And because
use memo keys contain the probe token (`resolve.rs:52-64`), nothing computed under one probe is
reusable under another unless it is first abstracted over its input facets and re-instantiated
per caller, which is what `Recipe` does (`guard_proofs.rs:25-29`) for the inputs its eligibility
checks admit (`guard_proofs.rs:92-108`).

None of this is wrong. It is a faithful, more general reproduction of the reference's rule.
The problem is that the rule's precision was never written down. The plan's one sentence
describes a different mechanism (a journal with rollback, which is what Python has and Rust
does not). The language plan says "existing causal-context rules" (847-849) and the draft says
"only under existing causal-context rules" (331-332). Python itself distinguishes at least two
facets ad hoc (`expression_probe.py:177` separates type dependence from value dependence;
`templates.py:303` unions actual and constraint dependence), so "existing rules" is whatever the
Python code happens to do on each construct. The Rust work is therefore specifying the rule
by discovering cases: the Phase 4 log's fourteen continuation sections each close one or two
cells of the product {construct} × {facet} × {probe nesting}, and the 15 fail-closed seams
mark cells not yet reached:

| Seam (`E_CONSTANT_UNSUPPORTED`) | Cell |
|---|---|
| `capture_uses.rs:36` multiple selected candidates | selection × any facet |
| `capture_uses.rs:87,172,316` selected admission decisions | admission × value/type |
| `capture_uses.rs:211` selected structural constraints | structural surface × member |
| `capture_uses.rs:276` successful support guards need exact interface proofs | `supports` under NOT / mixed IMPLIES |
| `capture_uses.rs:302`, `pack_index_uses.rs:69`, `pack_builtin_uses.rs:150`, `expansion_uses.rs:97`, `family_uses.rs:80` pending/symbolic use packs | any construct × pending length |
| `capture_patterns.rs:136` non-deduced selected checks | member/value patterns × replay |
| `argument_uses.rs:181,241` unsupported formed family; pending causal applications | application × captured uses |
| `reference_uses.rs:303` expression probes need causal operand uses | expression operand × value |

The five semantic-side seams (`admission.rs:141,241,256`, `binding.rs:215`,
`reference_uses.rs:341`) are the D8 fail-closed rule and the H3 runtime-call rule and are
expected.

### 4.3 Unbounded, enumerated, or hidden components

- **Recursion and search:** every recursive function is depth-budgeted, including evidence
  membership (`uses.rs:588`) and projection paths; every repeated question is memoized. Nothing
  is unbounded in the mathematical sense.
- **Enumerated:** the recipe cache's eligibility (`guard_proofs.rs:37-42,92-108`) and the use-side
  constructs (section 4.2) are finite only if someone writes the list. The code grows them one
  case per milestone and the logs never state the list.
- **Duplicated decision:** `match_at` (`matching.rs:152-303`) decides deduction and ordering;
  `capture_pattern_use` (`capture_patterns.rs:52-271`) re-walks the same structure to attach
  facet causes. They already differ: non-deduced patterns are checks in one
  (`matching.rs:170-179`) and unsupported in the other (`capture_patterns.rs:131-139`); pending
  reference pairs match in one (`matching.rs:217-222`) and fall to identity in the other; a
  variable against a member matches in `Ordering` mode only in one (`matching.rs:185`). The
  hold assessment names this (Phase 3 log 339-342). Supported disagreements fail closed, so the
  risk is parity failure, not wrong selection.
- **Hidden from the plan's acceptance:** the plan's R3 measure is the report harness
  (`report_harness.py compare`, plan 92-97), which no Rust entry point can run before Phase 6.
  The interim measure, `template_parity.py`, records 28,460 outermost resolutions and replays
  the 1,701 that have no bindings, no active frames and no speculation and touch only Phase 3
  features (`template_parity.py:242,276-280`). Candidate rejection happens only while
  speculating, so the measure cannot see the causal service at all. Its 1,662/1,701 has been
  the headline at ten successive checkpoints (Phase 4 log 102, 198, 239, 278, 322, 377, 408,
  415, 441, 514) while the causal modules grew from zero to 5,542 lines.
- **Rollback:** the plan's "transactions over the resolver's logs" (177-178) has no code. Today
  failures are values and the core `Diagnostics` sink (`declarations/model.rs:304-326`) is not
  written by template resolution (grep: only `registration_diagnostics`). When Phase 6 adds the
  report logs (`selection_trace`, `candidate_rejections`, `template_applications`; plan 203-207),
  speculation will need the journal Python has (`substitution_context.py:28-51`). Nine of the
  fourteen continuation sections list observable-effect rollback as remaining (lines 81,
  143, 163, 204, 243, 285, 318, 381, 508).

### 4.4 What the representation can and cannot express for the v2 exploration

The register's L7 and the checkpoint ask for parameter kinds (types, intents, predicates,
whole modules, typed constants and sets), intent arguments that keep qualified identity and
constraints, module contracts with member namespaces, argument equivalence, defaults,
forwarding, intent-dependent constant checking, hygienic (non-textual) substitution,
instantiation identity, nested instantiation and cycle refusal (LanguageChangeRegister.md
179-200; GarnsV2DesignCheckpoint.md 155-164, 433). Against the Rust model:

| Need | Expressible now | Where / what is missing |
|---|---|---|
| Parameter kinds type, intent, value, module/family, predicate | yes | `Category` (`model.rs:21-37`); `Domain` per formal (`resolve.rs:105-131`); a `type` formal admits Type, Intent and Record |
| Set-kind parameters, order-insensitive equivalence | no | packs are ordered sequences whose identity is the ordered element identities (D6); the evaluator has homogeneous typed lists, no set; nothing in the variadic rules asks for sets |
| Intent keeps qualified identity | yes | `Category::Intent` distinct from `Type`; `Term::Declared { transparent: false }` keeps nominal identity |
| Checking intent-dependent constants | fail-closed, not checked | D8: arbitrary intent predicates are not evaluated at compile time; `E_CONSTANT_UNSUPPORTED` (`admission.rs:141`; variadic plan 324-326) |
| Argument equivalence | yes | hash-consed terms; `semantic.rs` canonical equality; H6 rule 8 (`F[Limits[0]]` = `F[10]`) |
| Defaults | yes | `Slot::Fixed { default }` (`binding.rs:17-27`); sequential defaults (`binder.rs`) |
| Forwarding through applications | yes | `Expansion`, shared tails; goldens `expansions`, `defaults` |
| Forwarding through inheritance, shared inheritance | not yet | inheritance is Phase 5; `inherits` appears in no Rust test |
| Hygienic substitution | yes | substitution is over interned terms, never text (`matching.rs:414-556`); pending terms carry (syntax, environment) (`model.rs:137-161`) |
| Instance identity, distinct named instances | yes | `InstanceKey` with creation path (`model.rs:164-171`) |
| Nested instantiation, cycle refusal, diagnostics | yes | `Memo::Busy` → `E_ALIAS_CYCLE` (`resolve.rs:238-240`); budget `E_ALIAS_LIMIT` |
| Module contracts (surfaces, members) | partial | H2 `satisfies` and structural surfaces (`admission.rs:149`); callable, collection, target/role and inherited contracts deferred (Phase 4 log 23-24) |
| Variadic packs themselves | yes | the whole of section 3 |

The variadic feature is not referenced by any v2 document (section 1, question 3). What v2
needs from this lane is the scalar template core, which is the half that works.

## 5. Convergence judgment

### 5.1 Rate of closure against what remains

| Checkpoint (log) | Rust tests | Context-free template replay | Causal remaining list (abridged, in the log's words) |
|---|---|---|---|
| Phase 3 first milestone (Phase 3 log 83-154) | 29 pre-existing + new | not yet wired | 8 items: evaluator connection, candidate transactions, H2 exact proof, provenance, nested discovery, parity tool, depth, Phases 4-7 |
| source indexing (200-218) | 87 | 1,701 prepared | same |
| reference identity (430-443) | 105 | 1,659/1,701 (42) | "full causal substitution, condition/concept evaluation, module-surface admission, per-use provenance, contextual parity, depth" |
| Phase 4 "Required continuation" (44-55) | 51 focused / 77 combined (40-41) | | `supports` unsupported; "causal use evidence, immediate-context/body boundaries, independent-subtree validation, transactional observable effects" |
| alias references (99-106) | | **1,662/1,701 (39)** | expression, application, index, alias probes unsupported |
| causal arguments (167-205) | focused only (196-197) | 1,662/1,701 | "captured expansion uses, family-view completion, specialization capture uses, operand indices, causal family guards, definition-time validation, observable rollback" |
| captured packs (207-245) | 125 (prior checkpoint, 239) | 1,662/1,701 | "independent validation beyond a failed receiver, causal pack indices/zip length errors, family-view completion, specialization capture uses and family guards, definition-time validation, observable-effect rollback, graph/CLI services, production depth" (241-245) |
| family views (247-286) | 131 (276) | 1,662/1,701 | "causal family guards, specialization capture uses, pack indices, pending symbolic use packs, independent validation after planning failure, definition-time checking, observable rollback, adapter/CLI, depth" |
| primary guards (288-325) | 133 (320) | 1,662/1,701 | "structural result proof, specialization capture uses, pack-index uses, symbolic pending packs, definition-time validation, observable rollback, adapter/depth" |
| guard reuse (384-410) | 135 (407) | 1,662/1,701 | composite/captured arguments keep the direct path |
| pack-index probes (412-453) | 136 then 138 (414, 438) | 1,662/1,701 | "pack, list and captured-owner guard recipe reuse" |
| selected captures (486-509) | focused only (503-505) | 1,662/1,701 | "nested constructor captures, multiple or guarded candidate selection, structural admission/result proofs, exact interface proofs for NOT/IMPLIES, symbolic pending packs, definition/body/rollback/adapter/depth" |
| constructor captures (511-540) | 139 at its start (513); 140 at the hold (Phase 3 log 247) | 1,662/1,701 | "guarded/multiple-candidate selection, non-deduced selected checks, structural admission/result proofs and the other previously recorded services" |

Tests rise monotonically because each milestone adds the tests that define it. The replay
number moved once (42 → 39) and has not moved in ten refreshes. The causal remaining list at
the end names the same families of work as at the start. The hold assessment's own
conclusion, "more passing tests alone does not establish convergence" (Phase 3 log 394), is
correct on this evidence.

### 5.2 What remains: bounded corrections versus architectural work

| Remaining item | Kind | Bounded? | Evidence |
|---|---|---|---|
| H3 union/`optional` type formation; `E_PACK_ELEMENT_RUNTIME`; `row(R)` classification | correction | yes, three named defects with queries 1780, 17036, 17056 | hold 301-302; code list |
| D4 seven rows, H2 thirteen rows, H1 three cases as tests | test writing | yes | section 3.1 row 11 |
| Pending-to-concrete rechecking driver | correction | yes, one driver over `Term::Pending*` with `requires_replay` already tracked | `model.rs:321-346`; hold 277 |
| 24 replay projections (open dependent members); 1 identity projection | adapter | yes, `parity.rs:141-143` emits `unavailable` where `identity` returns `None` | `plain-differences.jsonl` rows with `touched: deferred, member` |
| Production stack remeasurement; 65,536 on template paths | measurement | yes, the prototype harness exists (`examples/gate0.rs`) | Gate0 105-107 |
| 35 setup-diagnostic programs triage | triage | yes | hold 313-315 |
| Causal service completion (section 4.2 cells) | specification + implementation | **not bounded as filed**: no cell list, no acceptance measure that can see it | sections 4.2, 4.3 |
| Recipe eligibility for packs, lists, captured owners, guarded/multiple candidates | implementation whose endpoint is the same unwritten cell list | not bounded as filed | `guard_proofs.rs:92-108`; Phase 4 log 452-453, 505-509 |
| Rollback journal for report logs | design item | bounded once Phase 6 defines the logs | plan 177-178, 203-207 |
| Phases 5-7 | planned work | bounded by the plan | plan 263-277 |

### 5.3 The smallest change that makes the plan converge

| Option | What it costs | What it gives up | Judgment |
|---|---|---|---|
| 1. Continue as is | open-ended agent time at the observed cadence; each milestone defines its own scope | nothing explicitly; implicitly, any closure date | not recommended: section 5.1 shows no closure signal |
| 2. Narrow Gate A to the plan's Phase 3 list plus the demonstrated Phase 4 seams (exact constants, D5 indices, the immediate-context failure seam for D5 and P0-1) | the six-step path already written in the hold assessment (Phase 3 log 360-381); days, not weeks, at the observed cadence | nothing permanently; the causal service moves to its own ledger | recommended, and already the hold assessment's recommendation |
| 3. Specify the causal rule from the reference and measure it | (a) instrument the capture to record, for every `can_reject` call in the 28,460 resolutions, the construct, the operands whose `substituted` sets entered `dependent`, and the boundary; (b) reduce that to a rule table per construct and facet, decided by the operator where Python is inconsistent; (c) extend `template_parity.py` to replay speculative records with bindings and frames reconstructed; (d) accept the causal service by that replay, not by hand-written goldens. Tooling work of the same order as `core_parity.py`, which already exists | nothing; it may show that some of the six facets never matter in the reference, which deletes code | **the named change.** It converts an enumeration without a list into a list |
| 4. Replace the evidence DAG and recipes by Python's mechanism: a per-use wrapper (term ID, one substituted set) with a speculation journal and rollback | rewrite about 5,500 lines plus 1,000 lines of tests; re-establish R1 for deep guard chains, which is exactly the problem recipes solve, so the component would likely reappear | cross-probe proof sharing and facet precision | not before option 3's data exists; the current design is more general, not wrong |
| 5. Stop and redesign | everything since 31 October 20:00 | a working, parity-tested semantic core | not supported by evidence |

Recommendation: 2 now, 3 before any further causal code, 4 only if 3 shows the six-facet
model is unneeded, 5 never on this evidence.

## 6. Findings

Grades follow the repository's gates (P0-P2 blocking for a gate, P3 not). Each is marked
**Confirmed** (reproduced from the tree, a command, or the logs) or **Plausible** (inferred).

### [P1-1] The causal failure service has no specification and no acceptance ledger. Confirmed.
The rule is stated by reference to "existing causal-context rules" (variadic plan 847-849;
draft 331-332) and by one line describing a different mechanism (plan 177-178). The
implementation decides hard versus soft per construct and facet (`uses.rs:42-59,664-699`), has
20 fail-closed seams (section 4.2), and its remaining list is unchanged across the Phase 4 log's
fourteen continuation sections (section 5.1). The hold assessment says the same in other words (Phase 3 log
231-237, 383-387). Impact: Gate A cannot be opened or closed against it, and no one can say
how far along it is. Fix: option 3 of section 5.3; until then, option 2.

### [P1-2] The parity measure cannot observe the component that is not converging. Confirmed.
`prepare_plain` keeps only records with no bindings, frames or speculation and only Phase 3
features (`tools/template_parity.py:276-280`): 1,701 of 28,460 (6.0%). Candidate rejection
exists only under speculation. The 1,662/1,701 headline therefore says nothing about the
5,542 lines of causal code, yet it is the convergence evidence every checkpoint cites
(section 4.3). Impact: the project's main instrument is pointed at the solved half. Fix:
contextual replay of speculative records before further causal features; report the causal
cells separately.

### [P1-3] Deduction and capture-cause projection are two traversals of one decision. Confirmed structure; divergence Plausible.
`matching.rs:152-303` and `capture_patterns.rs:52-271` re-implement the same case analysis; they
already differ on non-deduced patterns (`matching.rs:170-179` vs `capture_patterns.rs:131-139`),
pending reference pairs (`matching.rs:217-222`) and variable-against-member in ordering
(`matching.rs:185`). The second traversal exists because the first cannot record facet paths.
Impact: every future matching rule must be written twice; disagreements fail closed, so they
surface as parity failures on non-deduced patterns inside probes. The parallel review's F1
(section 11) reproduces one such disagreement that accepts an invalid program, which moves the
divergence from Plausible to Confirmed by that document's reproduction, not by this one. Fix: one traversal with an
optional recorder (a `MatchState` field that interns `InputPath`s as it goes), or derive
capture causes from the `Deduction` record instead of re-walking.

### [P2-1] R1 for guard proofs rests on an enumerated eligibility domain. Confirmed.
Outside `can_cache_guard_proof` (`guard_proofs.rs:92-108`) and the eligible term/environment/array
maps (`37-42`), a guard is replayed per caller; the first depth check measured work growing from
110 to 7,670 for 2 → 8 levels (Phase 4 log 386-387). Eligibility was widened four times and
pack, list and captured-owner reuse remain open (452-453). Impact: R1 cannot be claimed
without either a total domain or a documented exception with a growth test, which R1 itself
requires (plan 46-63). Fix: make eligibility total by construction over the `InputPath` forms,
or file the exception with its test.

### [P2-2] The plan's transactional rollback is unimplemented and its need arrives at Phase 6. Confirmed.
No journal exists (grep); `Session.queries` retains successful sub-results from rejected
candidates (`resolve.rs:245-252`), harmless now because memo keys are context-free and failures
are values, but the R6 report logs the plan preserves (plan 203-207) are side effects. Python
has `begin_effects` (`substitution_context.py:28-51`). Impact: a design item from the approved
plan has no owner or ledger entry. Fix: decide at the Phase 4 ledger whether Phase 6 adds a
journal or the logs are reconstructed from retained use evidence; write it down.

### [P2-3] Phase 3 acceptance tables are absent. Confirmed.
No test encodes the D4 seven worked rows (variadic plan 212-220) or the H2 thirteen rows
(429-443) or the H1 three cases (347-352) as such (section 3.1 row 11). The hold assessment lists
them as remaining (Phase 3 log 278-279). Impact: Gate A cannot be opened. Fix: one golden pair
per table, in the existing runner (`tests/template_goldens.rs`).

### [P2-4] Three current-phase classification defects. Confirmed.
Union/`optional[X]` is sent to constant evaluation (query 1780, hold 301); `row(R)` cannot be
classified (17036, 17056; hold 302); `E_PACK_ELEMENT_RUNTIME` is emitted nowhere although H3
requires it for call steps and runtime indexing (variadic plan 454, 466-468; code list in
section 2). Impact: H3 is incomplete at the shape table. Fix: the H3 table rows as code paths
in `resolve_uncached`/`bracket` with one test per row.

### [P2-5] R4 is not demonstrated on any production path, and the per-path codes are not there. Confirmed.
Only `prototype.rs` reaches 65,536; `Store::frame` reports `E_ALIAS_LIMIT` for every path
(`model.rs:619-631`) except concepts (`conditions.rs:263`); `E_INHERITANCE_LIMIT` and the CLI
option are later phases. Gate 0 made remeasurement a precondition of Gate A (Gate0 105-107).
Impact: the plan's hard acceptance item (plan 290-291) is unmeasured for the code that will
ship. Fix: run `gate0.rs`-style measurements over `templates::Session` at 2, 40, 1,000, 65,536
and 65,537 before Gate A.

### [P3-1] Hygiene. Confirmed.
112 clippy warnings (56 large `Err` variants: `Diagnostic` carries `String`s and `Vec<Note>` in
every `Answer`), 20 rustc dead-code warnings in `garns_values` (the NFC table checksums
`CHECK_*` are never verified), 260 `git diff --check` findings, and `resolve.rs` at 1,398 lines
against the 1,000-line end-of-cycle rule the architecture review set (ArchitectureReview
17-21), which the Phase 3 log acknowledges (79-81). Not blocking; box the error type and
verify the NFC checksums at the end of the cycle.

### [P3-2] Log structure obscures the record. Confirmed.
The hold assessment is inserted at Phase 3 log line 226 before an earlier continuation
(405-447) that reports older numbers (105 tests, 1,659/1,701); the Phase 4 log began before
Phase 3 closed; test counts mix method counts with golden result counts (Phase 4 log 119-125
warns about this). Fix: date every section and append only.

## 7. Limitations (stated by the implementation, not defects)

- `supports(...)` under NOT and mixed IMPLIES is outside the causal guard service until
  successful interface validity proofs are exact (Phase 4 log 419-421; `capture_uses.rs:276`).
- Pending or symbolic use packs are unsupported in causal paths (`expansion_uses.rs:97`,
  `family_uses.rs:80`, `pack_index_uses.rs:69`, `pack_builtin_uses.rs:150`, `capture_uses.rs:302`).
- Guarded or multiple-candidate selection causes are unsupported (`capture_uses.rs:36`).
- Callable, collection, target/role and inherited contracts need Phase 5 services (Phase 4
  log 23-24); 12 of the 39 differences wait on them (hold 305-307).
- Contextual replay (bindings, frames, speculation) is not built; 26,759 of 28,460 records are
  unmeasured.
- Phases 5-7 are not started; no entry point is switched (every log says so).

## 8. Hypotheses (to test, not findings)

- **H-a.** The six-facet evidence model is finer than the Python reference ever distinguishes.
  If the capture of `dependent` sets by construct (section 5.3, option 3a) shows the reference
  uses only value and type dependence, four facets and their plumbing can go. Unverified.
- **H-b.** The repeated edge-case work is caused by the missing specification, not by the
  architecture: the rework table's four largest rows share one root (section 3.2), and each
  was closed by a local change without touching `model.rs` or `matching.rs`. This is the hold
  assessment's hypothesis (Phase 3 log 355-358) with the evidence attached. Supported, not proven.
- **H-c.** A C++-style structural rule (interface versus body, no provenance) would satisfy
  every filed test except those that require a closed written operand inside an interface to
  stay hard (`Container[M, Missing]`, Phase 4 log 401-404) and P0-1 rule 1's definition-time
  checks. Whether the operator wants that precision is question 4 in section 1.

## 9. Out-of-scope findings (recorded, not acted on)

| # | Observation and evidence | Impact | Suggestion | Blocks this review's outcome? |
|---|---|---|---|---|
| O1 | `E_PACK_DEFAULT` is in the language plan's diagnostics (560) but the approved D1 grammar makes a pack default a parse error (Phase 2 log 57-59; hold 288-291) | a documented code can never occur | operator decides: drop the code or add the grammar alternative | no |
| O2 | P0-1 rule 5 says the Python reference accepts type cycles silently and must be fixed (Phase 0 log 183-185); commit `239197f` reports cycles as `E_ALIAS_CYCLE` but which route it changed was not verified here | reference drift from the baseline | confirm the Python fix and its baseline recording | no |
| O3 | The v2 exploration documents exist only in `garns-old-wz/garns-old/dev-docs` on the Mac, not in this lane nor in `garns-wz/garns` | reviewers of this lane cannot see the program's stated direction | place or link the checkpoint where the lane can read it | no |
| O4 | Gate 0's dual peer-blind review has not been run (Gate0 5-6; Phase 3 log 396-397) | Phases 2-4 build on an unreviewed gate | run it before Gate A, as the plan requires | no |
| O5 | `garns_values` generates NFC tables with checksums (`CHECK_SINGLE`, `CHECK_PAIRS`, `CHECK_REORDER`) that no code reads (cargo warnings) | table corruption would go unnoticed | verify at startup or in a test | no |
| O6 | 35 programs with setup diagnostics are retained but untriaged (hold 313-315) | unknown expected differences | triage with the 39 | no |
| O7 | About 18,000 lines of implementation and tests exist only as an uncommitted working tree on the lane's `main`; the pause manifests are in the ignored `target/` directory | loss or silent change is undetectable by `git diff` against HEAD | operator decision: a WIP commit on a lane branch (this review made none) | no |
| O8 | Variadics are motivated by Elaboration-DRAFT.md's `FieldsFrom`, itself a proposal; no v2 document or corpus program uses packs (plan 99-100 confirms no existing program does) | the feature's requirement provenance is one draft | operator confirms (section 1, question 3) | no, but it changes priority |

## 10. What this review did and did not do

Done: read the plan, logs, language rules, the Rust tree and the Python reference; ran
`cargo check --locked` and `cargo test --locked` on the host and recorded the output; built the
plan-to-tree and rework tables; judged design and convergence; recorded out-of-scope findings.

Not done: no gate verdict (this is not Gate A; the plan's dual review still applies); no
re-run of the Python replay or clippy (host logs were used and are dated); no reading of the
remaining 7,000 lines of `templates/` beyond the modules named in section 2 (claims about them
rest on their headers, their item indexes, the grep results and the logs); no measurement of
production stack cost; no commit, push or edit to anything but this file.

## 11. A parallel review filed the same night

While this review was being written, `dev-docs/RustResolver-ConvergenceReview-2026-11-01.md`
(37,314 bytes, host time 00:24, untracked, author not identified in the file) appeared in the
same directory. It calls itself "an informal architecture review, not Gate A acceptance" and a
"targeted repair proposal". It was read after this review's sections 1-10 were complete and was
not used to form them; nothing in it was edited. Its citations were checked against the byte-exact
copy of the tree used here; the reproductions themselves were not rerun.

Where the two agree: preserve the foundation (interned identities, separate use provenance,
shared pack tails, pure Rust crate, ordinary recursion); the duplicated matching and
cause-reconstruction traversals are the strongest architectural concern; the 1,701-query replay
is not a completion percentage; Gate A must not absorb all of Phase 4; a fixed acceptance ledger
with named closure conditions must precede further broad implementation; neither a restart nor
"continuing unchanged until the remaining edge cases happen to stop appearing" is supported.

What it adds, and what this review can say about each from the code as read:

| Its finding | Its status | Checked here |
|---|---|---|
| **F1 (P1)** Primary fallback can hide an independent error: with two inapplicable candidates and the primary winning, `argument_uses.rs:250-255` joins all supplied arguments' evidence and `291-295` uses that aggregate as the member evidence, so an unrelated `M` softens a hard `E_MEMBER` into a false probe; a complete 14-line program is given and the outcome flips when one impossible candidate is removed | reproduced on the unmodified tree | the cited code does exactly that (`argument_uses.rs:250-255,274-296`); this is the concrete form of P1-3 above; the reproduction was not rerun |
| **F2 (P1)** Distinct earlier defaults cause quadratic lookup: `assigned` extends the environment one binding at a time (`source_binding.rs:261-265`), defaults resolve through that prefix (`207-213`), and `Store::binding`/`Uses::binding` cache only `(environment, symbol)` pairs, so n defaults each naming a different earlier formal walk O(n) on first lookup; counters grow 4,096 → 65,536 → 1,048,576 for 64 → 256 → 1,024 formals per group | reproduced with counters on valid flat source | the mechanism is exactly what `model.rs:494-519` and `uses.rs:373-400` implement; the existing test `many_defaults_referencing_the_first_formal_do_not_rescan_the_prefix_chain` covers only the same-symbol case; this review missed it and it is an R1 defect in the semantic half, so section 4.1's "sound" must be read with this exception |
| **F3 (P2)** Type evidence interpreted inconsistently: `capture_uses.rs:153-157` maps only `Kind` and `Shape` and sends `Type`, `Validity`, `Member` to general value evidence, while `guard_proofs.rs:246-253` maps all six; a 12-line program resolves to `Integer` where the causal rule requires hard `E_MEMBER`, and a one-arm change flips it | reproduced; outcome change confirmed in an isolated copy | the two mappings differ exactly as stated; `reference_uses.rs:409` sets type evidence from the declared formal; this is an instance of P1-1's missing specification: six facets exist and no document says which consumer reads which |

Where this review goes further than the parallel one: it locates the root of the repeated work in
the absence of a written causal rule rather than in the interface between two traversals alone
(section 4.2); it proposes deriving that rule from the Python reference's recorded rejections and
measuring it by contextual replay (section 5.3, option 3); it records that the variadic feature's
requirement provenance is one proposal and that no v2 document mentions it (section 1, question 3;
section 9, O8); and it puts the operator's questions first. Where the parallel review goes further:
it reproduces defects, it specifies a selection outcome record (its "Targeted selection and proof
contract") and an indexed binding prefix (its "Environment repair") as the repair, and it lists
work packages. The two documents should be read together; the operator may wish to merge them
or to name one as controlling.
