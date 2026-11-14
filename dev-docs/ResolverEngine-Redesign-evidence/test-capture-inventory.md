# What the test net must capture and compare (c9255ad): entry points, session parameters and scripts, term identity, diagnostics, pending outcomes, growth metrics, probes, capture concurrency

Path prefixes, all at `c9255ad`: `T/` = `native/resolver/tests/`, `R/` = `native/resolver/src/`. Counts come from a per-test call-closure script over the 58 committed test files (the three uncommitted files were excluded). Nothing was built or run.

## 1. How each test obtains outcomes

Columns are non-exclusive mechanisms; three tests appear in two columns, so the column totals sum to 492 for 489 tests.

- **S** = `support::resolve` / `support::reference` (`T/support/mod.rs:39-61`)
- **H** = file-local code calling `Session::resolve_scheduled` directly
- **G** = `graph_golden::check` (`T/support/graph_golden.rs:8`)
- **P** = production graph entry (`resolve_program`, `resolve_documents`, `resolve_library_program`, `resolve_application_program`)
- **R** = parity harness `replay_plain`
- **X** = `garns_resolver::prototype::resolve`
- **D** = declaration-level only (`link_program`, `Core::new`)
- **St** = Store-level only (`Store::new`, no Session)
- **N** = no resolver entry

| File | #[test] | S | H | G | P | R | X | D | St | N |
|---|---|---|---|---|---|---|---|---|---|---|
| application_graph.rs | 12 | · | · | · | 12 | · | · | · | · | · |
| containment.rs | 5 | 5 | · | · | · | · | · | · | · | · |
| declarations.rs | 8 | · | · | · | · | · | · | 8 | · | · |
| environments.rs | 11 | 4 | · | · | · | · | · | · | 7 | · |
| g6au_admission.rs | 6 | 6 | · | · | · | · | · | · | · | · |
| g6au_decisions.rs | 13 | 9 | 4 | · | · | · | · | · | · | · |
| g6au_nested_supports.rs | 6 | 6 | · | · | · | · | · | · | · | · |
| g6au_nested_supports_growth.rs | 5 | 5 | · | · | · | · | · | · | · | · |
| g6au_nested_supports_resources.rs | 8 | 8 | · | · | · | · | · | · | · | · |
| g6au_retained_boundaries.rs | 5 | 5 | · | · | · | · | · | · | · | · |
| g6au_retained_concept_growth.rs | 5 | 5 | · | · | · | · | · | · | · | · |
| g6au_retained_concept_permissions.rs | 5 | 5 | · | · | · | · | · | · | · | · |
| g6au_retained_concept_resources.rs | 13 | 13 | · | · | · | 1 | · | · | · | · |
| g6au_retained_concepts.rs | 8 | 8 | · | · | · | · | · | · | · | · |
| g6au_retained_packs.rs | 6 | 6 | · | · | · | · | · | · | · | · |
| g6au_retained_requirement_growth.rs | 1 | 1 | · | · | · | · | · | · | · | · |
| g6au_retained_requirements.rs | 11 | 11 | · | · | · | · | · | · | · | · |
| g6au_retained_selection.rs | 11 | 11 | · | · | · | · | · | · | · | · |
| g6au_retained_supports.rs | 10 | 10 | · | · | · | · | · | · | · | · |
| g6au_retained_supports_edges.rs | 5 | 5 | · | · | · | · | · | · | · | · |
| g6au_retained_supports_growth.rs | 2 | 2 | · | · | · | · | · | · | · | · |
| import_paths.rs | 2 | · | · | · | · | · | · | 2 | · | · |
| library_entry.rs | 5 | · | · | · | 5 | · | · | · | · | · |
| name_lookup.rs | 3 | · | · | · | · | · | · | 3 | · | · |
| packs.rs | 7 | · | · | · | · | · | · | 7 | · | · |
| probe_sources.rs | 20 | 20 | · | · | · | · | · | · | · | · |
| prototype.rs | 8 | · | · | · | · | · | 8 | · | · | · |
| reproductions.rs | 9 | 9 | · | · | · | · | · | · | · | · |
| resolved_graph.rs | 18 | · | · | 1 | 18 | · | · | · | · | · |
| resolved_graph_direct_rules_probe.rs | 5 | · | · | · | 5 | · | · | · | · | · |
| resolved_graph_oneof.rs | 4 | · | · | · | 1 | · | · | · | · | 3 |
| resolved_graph_rules_probe.rs | 4 | · | · | · | 4 | · | · | · | · | · |
| retained_argument_values.rs | 5 | 5 | · | · | · | · | · | · | · | · |
| retained_formal_members.rs | 6 | 6 | · | · | · | · | · | · | · | · |
| retained_member_values.rs | 4 | 4 | · | · | · | · | · | · | · | · |
| retained_pack_expressions.rs | 8 | 8 | · | · | · | · | · | · | · | · |
| retained_signature_defaults.rs | 2 | 2 | · | · | · | · | · | · | · | · |
| retained_structural_paths.rs | 10 | 10 | · | · | · | · | · | · | · | · |
| retained_written_constructors.rs | 5 | 5 | · | · | · | · | · | · | · | · |
| review_closeout.rs | 9 | · | 9 | · | · | · | · | · | · | · |
| route_audit.rs | 2 | 2 | · | · | · | · | · | · | · | · |
| scheduler_aliases.rs | 6 | 6 | · | · | · | · | · | · | · | · |
| scheduler_components.rs | 22 | 22 | · | · | · | · | · | · | · | · |
| scheduler_growth.rs | 10 | · | 10 | · | · | · | · | · | · | · |
| scheduler_pending.rs | 4 | 4 | · | · | · | · | · | · | · | · |
| scheduler_review_regressions.rs | 12 | 12 | · | · | · | · | · | · | · | · |
| scheduler_variadics.rs | 28 | · | 9 | 20 | · | · | · | · | · | · |
| selection_records.rs | 5 | 5 | · | · | · | · | · | · | · | · |
| substitution.rs | 5 | · | · | · | · | · | · | · | 5 | · |
| template_concept_parity.rs | 3 | · | · | · | · | 3 | · | · | · | · |
| template_goldens.rs | 1 | · | · | 1 | · | · | · | · | · | · |
| template_historical_parity.rs | 4 | · | · | · | · | 4 | · | · | · | · |
| template_parity.rs | 12 | · | · | · | · | 12 | · | · | · | · |
| template_sources.rs | 52 | 52 | · | · | · | · | · | · | · | · |
| template_supports_parity.rs | 5 | · | · | · | · | 5 | · | · | · | · |
| templates.rs | 17 | · | · | · | · | · | · | · | 17 | · |
| variadic_closeout.rs | 9 | · | 9 | · | · | · | · | · | · | · |
| variadic_coverage_reconciliation.rs | 2 | 1 | · | · | · | · | · | · | · | 1 |
| **Total** | 489 | 298 | 41 | 22 | 45 | 25 | 8 | 20 | 29 | 4 |

**The 40 files with `mod support;` (366 tests), exclusive split**

| Category | Tests |
|---|---|
| Through `support::resolve` / `reference` | 298 |
| Only through local direct `resolve_scheduled` | 40 |
| Only through `graph_golden::check` | 19 |
| Both of the two rows above (`scheduler_variadics.rs:20`) | 1 |
| No resolve entry | 8 |

The eight with no resolve entry are seven Store-level tests in `environments.rs` (`:136, :277, :291, :341, :525, :544` (`#[ignore]`), `:902`) and the parser-only `variadic_coverage_reconciliation.rs:142`. The other 18 files hold 123 tests.

**File-local code that calls `resolve_scheduled` (column H)**

| File | Helper or inline site | Line of the call | Tests |
|---|---|---|---|
| g6au_decisions.rs | `fn scheduled` (:14) | :17 | :118, :187, :193, :322 |
| review_closeout.rs | `fn scheduled` (:5) | :8 | all 9 |
| variadic_closeout.rs | `fn query` (:9) | :12 | all 9 |
| scheduler_growth.rs | `fn resolve` (:9) | :12 | all 10 |
| scheduler_growth.rs | inline in `mixed_cycle_work` (:158) | :174 | :186 |
| scheduler_growth.rs | inline in `causal_failure_work` (:466) | :479 | :490 |
| scheduler_variadics.rs | `fn scheduled` (:10) | :14 | :20, :92, :181, :206, :241, :499 |
| scheduler_variadics.rs | `fn answer` (:147) | :154 | :159, :181, :241, :499, :636 |
| scheduler_variadics.rs | inline in test :543 | :573, :574 | :543 |

The inline calls at `scheduler_variadics.rs:573-574` pass non-empty environments `left` and `right` that the test builds with `store.intern(Term::Variable{..})` and `store.owned_environment` (`:553-567`).

**Other entry details**

- Two S tests build their own Session and bypass `support::program`:
  - `template_sources.rs:730-744`: two documents, `Session::new(core, 4096)` at `:741`, own `stack::run(8192)`.
  - `g6au_retained_concept_resources.rs:326-362`: own 8 MiB thread, `Session::new(core, 65_536)` at `:347`.
- One S test also calls `replay_plain`: `g6au_retained_concept_resources.rs:459-573` (call at `:505`).
- `resolved_graph.rs:206` uses `resolve_documents`; `resolved_graph.rs:226` uses both G and P.
- The three N tests in `resolved_graph_oneof.rs` (`:7, :25, :45`) use the records API only.
- In-source unit tests (74 `#[test]` under `R/`, outside this table) also call the entry: `R/templates/guard_proofs.rs:739`, `retained_candidate.rs:70`, `retained_requirements.rs:83,97`, `retained_selection/source_uses/scalar.rs:605`, `zip_failures/tests.rs:246`.

**Is there one call every session-driven test passes through?**

- `Session::resolve` is a one-line delegate (`R/templates/resolve.rs:286-293`) to `Session::resolve_scheduled` (`R/templates/retained_selection/source_task.rs:78-86`), which calls `run_source(Source::Entry(site), environment)` (`source_task.rs:101-134`).
- Every S and H test (339 tests) passes through `resolve_scheduled`. No test in the 40 support files obtains a session outcome any other way, except the extra `replay_plain` call noted above.
- Graph entries (G, P) reach the same function from `R/resolved_graph/build.rs:358, 403, 437, 785`, `R/resolved_graph/build/application.rs:168, 246, 450` and `R/application.rs:112, 211, 245`.
- `apply_scheduled` (`source_task.rs:90-99`, `pub(crate)`, `Source::Apply`) has one caller, `R/application.rs:126`. Only application-graph tests reach it.
- **Bypass:** the parity harness calls `session.run_source(Source::RegisteredEntry(site), ..)` directly (`R/templates/parity.rs:194-198`, `R/templates/parity/historical.rs:64-75`). That covers the 25 R tests. `register_specializations` also calls `run_source` (`R/templates/specializations.rs:31`). The common point for everything, parity included, is `run_source`.
- `run_source` returns a cached answer without running when `source_results` has the key (`source_task.rs:110-112`).
- A hook at `resolve_scheduled` sees `(at: &Value, scope: ScopeId, environment: EnvironmentId)`. It does not see a query name or the source text. `Core::new` takes parsed trees (`T/support/mod.rs:21-22`).

## 2. Session parameters and scripts

**(a) Every `program_with_depth` call site: 21 in 8 files.** All other `support::program` calls use 4096 (`T/support/mod.rs:7-9`). `stack::run(8192, ..)` is fixed whatever the depth (`mod.rs:16`).

| # | Site | Depth | Enclosing test or helper |
|---|---|---|---|
| 1 | g6au_nested_supports_resources.rs:222 | 64 | test :221 |
| 2 | g6au_nested_supports_resources.rs:235 | 64 | test :221 |
| 3 | g6au_nested_supports_resources.rs:252 | 64 | test :245 |
| 4 | g6au_retained_concept_resources.rs:273 | 64 | test :272 |
| 5 | g6au_retained_concept_resources.rs:291 | 64 | test :272 |
| 6 | g6au_retained_concept_resources.rs:308 | 64 | test :304 |
| 7 | g6au_retained_supports_edges.rs:179 | 64 and 4096 (loop :178) | test :160 |
| 8 | probe_sources.rs:24 | 32768 | test :6 |
| 9 | probe_sources.rs:64 | 16384 | test :55 |
| 10 | probe_sources.rs:187 | 16384 | test :143 |
| 11 | probe_sources.rs:508 | 16384 | test :485 |
| 12 | retained_formal_members.rs:280 | 16, 20, 24, 28, 32, 40 (loop :279) | test :259 |
| 13 | scheduler_growth.rs:170 | 65536 | `mixed_cycle_work`, test :186 |
| 14 | scheduler_growth.rs:258 | 65536 | `causal_work`, tests :278, :304 |
| 15 | scheduler_growth.rs:352 | 65536 | test :311 |
| 16 | scheduler_growth.rs:375 | 65536 | `reporting_shape_work`, tests :401, :432, :438 |
| 17 | scheduler_growth.rs:473 | 65536 | `causal_failure_work`, test :490 |
| 18 | scheduler_growth.rs:516 | 65536 | `recursive_family_forwarding_work`, test :542 |
| 19 | scheduler_review_regressions.rs:16 | 64 and 4096 (loop :14) | test :6 |
| 20 | scheduler_review_regressions.rs:155 | 64 | test :144, in the child process only |
| 21 | scheduler_variadics.rs:193 | 5 | test :181 |

Depth and other session parameters set outside `program_with_depth`:

- `template_sources.rs:909`: `s.store.max_depth = 16;` mutated inside a default-depth session, then `A` fails with `E_ALIAS_LIMIT` and `B` resolves.
- `Session::new(core, 65_536)` at `g6au_retained_concept_resources.rs:347`; `Session::new(core, 4096)` at `template_sources.rs:741`.
- `session.verify_deferred_composition`: set from env `G6AU_VERIFY_COMPOSITION` for every session (`T/support/mod.rs:33`), and set by tests at `scheduler_growth.rs:260, :353` and `retained_structural_paths.rs:675`.
- Env `G6AU_LEGACY_ORACLE` changes a test's behaviour (`retained_structural_paths.rs:86`).
- Graph entries pass 128 (`resolved_graph.rs:19, 217, 527, 535, 559, 730`; `application_graph.rs`; `library_entry.rs`) or 4096 (`graph_golden.rs:21, 50`).
- `replay_plain` takes `max_depth` from the batch, default 65_536 (`R/templates/parity.rs:36-43`); `template_supports_parity.rs:161` uses 64.

**(b) Tests where the outcome of a query depends on its position or on query order**

| Site | What is asserted |
|---|---|
| g6au_nested_supports_resources.rs:221-234 (depth 64, one session) | `Deep` is `E_ALIAS_LIMIT` (:223). `Shallow` resolves (:224). `Deep` then resolves (:229) and repeats to the same term (:232). Doc comment :218-219: "A completed suffix may legitimately make Deep succeed." |
| g6au_nested_supports_resources.rs:235-239 (second session, same source and depth) | `Shallow` then `Deep` both succeed. |
| g6au_retained_concept_resources.rs:272-299 (depth 64) | Concept analogue does not flip. Session 1: `Deep` `E_CONCEPT_LIMIT`, `Shallow` ok. Session 2: `Shallow` ok, `Deep` still `E_CONCEPT_LIMIT` (:293-296), `Shallow` same term (:297). |
| template_supports_parity.rs:157-175 (`replay_plain`, depth 64) | Batch `["Deep","Shallow","Deep"]`; only row 0 is asserted (`E_ALIAS_LIMIT`, `contextual_limit == true`). |
| retained_formal_members.rs:279-293 | Limits 16 to 40: any failure of `A` or `B` must be `E_ALIAS_LIMIT`; at 16 at least one fails. The per-limit outcome is not pinned. |
| scheduler_review_regressions.rs:14-28 | Limits 64 and 4096, orders `[A,Good]` and `[Good,A]`, two passes: `A` is `E_ALIAS_LIMIT` at 64 in both orders and both passes. |
| scheduler_review_regressions.rs:154-174 | `A` is `E_ALIAS_LIMIT` on every pass, and `retained_context_limits` must grow each time: "contextual failures must be retried, not memoized" (:163-166). |
| g6au_nested_supports_resources.rs:252-262 | `Bad` fails twice with `E_ALIAS_LIMIT`; `retained_context_limits == 2` (:262). |
| scheduler_variadics.rs:193-202 (depth 5) | `A` is `E_ALIAS_LIMIT`; `Good` resolves. |
| g6au_retained_concept_resources.rs:92-150, :157-195 | The diagnostic depends on the entry query, not on order: `Concept` gives (`E_CONCEPT_CYCLE`, 3, 60), `Module` gives (`E_ALIAS_CYCLE`, 1, 40), in both orders and both passes (:100-118). |
| g6au_retained_concept_resources.rs:47-86 | Mutual cycle: `error.line` is 2 for entry `Bad` and 1 for `Peer` (:66), both orders. |

A regex scan of all 58 files for one literal query name used with both `.unwrap()` and `.unwrap_err()` in one function found 11 functions. Only `g6au_nested_supports_resources.rs:221` does it inside one session; the other ten use different sources.

Outside the committed suite, probe 20 shows the oracle giving two outcomes for one query in one session. In order `bad_through, bad_direct, through, direct`, the cold pass has `through` and `bad_through` at `E_INTERNAL`, and the warm pass has `Integer` and `E_CONSTRAINT` (`gap-oracle/defects-c9255ad.log:173-180`).

**(c) Tests that re-run queries warm**

Definition used: a `for _ in 0..2` or `0..3`, `[0, 1].map(..)`, or `["X","Y","X"]` loop whose body reaches a resolve call, in the test or a helper it calls. 165 tests match. A further 35 resolve the same literal name twice in one function without such a loop. The classification is by script; the line lists are test start lines.

| File | Loop-warm tests (of file total) | Start lines |
|---|---|---|
| containment.rs | 5 of 5 | 83, 103, 123, 172, 205 |
| environments.rs | 1 of 11 | 683 |
| g6au_admission.rs | 5 of 6 | 10, 31, 63, 93, 114 |
| g6au_decisions.rs | 10 of 13 | 118, 187, 193, 199, 213, 237, 256, 274, 298, 322 |
| g6au_nested_supports.rs | 6 of 6 | 28, 79, 128, 162, 200, 248 |
| g6au_nested_supports_resources.rs | 4 of 8 (plus 3 same-name: 26, 201, 221) | 129, 161, 245, 269 |
| g6au_retained_boundaries.rs | 4 of 5 | 53, 83, 137, 189 |
| g6au_retained_concept_permissions.rs | 5 of 5 | 30, 92, 144, 175, 211 |
| g6au_retained_concept_resources.rs | 8 of 13 (plus 232, 272) | 47, 92, 199, 304, 367, 396, 427, 580 |
| g6au_retained_concepts.rs | 8 of 8 | 39, 97, 145, 211, 266, 311, 385, 448 |
| g6au_retained_packs.rs | 1 of 6 | 234 |
| g6au_retained_requirements.rs | 8 of 11 | 20, 63, 137, 199, 299, 336, 400, 452 |
| g6au_retained_selection.rs | 5 of 11 | 157, 187, 364, 394, 423 |
| g6au_retained_supports.rs | 9 of 10 | 17, 81, 88, 95, 144, 188, 228, 267, 298 |
| g6au_retained_supports_edges.rs | 5 of 5 | 9, 46, 83, 122, 160 |
| g6au_retained_supports_growth.rs | 0 (same-name: 183) | |
| probe_sources.rs | 0 (same-name: 217, 329, 380, 411, 523, 591, 612, 658) | |
| reproductions.rs | 6 of 9 | 167, 184, 199, 217, 238, 258 |
| retained_argument_values.rs | 4 of 5 | 121, 126, 141, 227 |
| retained_formal_members.rs | 5 of 6 | 76, 136, 171, 212, 259 |
| retained_signature_defaults.rs | 2 of 2 | 85, 113 |
| retained_written_constructors.rs | 4 of 5 | 115, 125, 186, 221 |
| review_closeout.rs | 7 of 9 | 38, 49, 86, 121, 143, 155, 167 |
| scheduler_aliases.rs | 4 of 6 | 32, 78, 119, 145 |
| scheduler_components.rs | 7 of 22 (plus 7, 117, 420) | 193, 228, 342, 371, 457, 498, 525 |
| scheduler_growth.rs | 9 of 10 | 141, 186, 278, 304, 401, 432, 438, 490, 542 |
| scheduler_pending.rs | 3 of 4 | 6, 58, 89 |
| scheduler_review_regressions.rs | 12 of 12 | 6, 33, 68, 114, 144, 207, 260, 305, 331, 354, 393, 450 |
| scheduler_variadics.rs | 7 of 28 (plus 92, 206) | 20, 159, 181, 241, 499, 543, 636 |
| selection_records.rs | 3 of 5 (plus 6, 179) | 59, 86, 112 |
| template_sources.rs | 0 (same-name: 82, 101, 124, 222, 279, 468, 511, 549, 605, 747, 837, 872, 905) | |
| variadic_closeout.rs | 8 of 9 (plus 172) | 51, 67, 78, 94, 105, 118, 131, 143 |

What the warm repeats assert, by kind, with one exact example each:

| Kind | Example |
|---|---|
| Same `TermId` | `assert_eq!(resolve(s, scope, "Deep").unwrap(), deep);` (g6au_nested_supports_resources.rs:209) |
| Same diagnostic tuple (code, message, line, column) | `assert_eq!(cold, warm, "{name}: the warm resolution differs");` (containment.rs:68; helpers :25-43, :54-71; reproductions.rs:125-140) |
| Same code only | `assert_eq!(warm_result.unwrap_err().code, error.code)` (g6au_nested_supports_growth.rs:138) |
| No added work in named counters | `assert_eq!(work(s), cold);` over ten counters (g6au_nested_supports_resources.rs:208-210); twelve named counters (g6au_nested_supports_growth.rs:142-157); eight (scheduler_variadics.rs:215-233); seven (scheduler_growth.rs:520-533); `selection_records` unchanged, "warm selection must reuse its record" (selection_records.rs:162-175) |
| Partial counter equality | Indices 1, 5, 6, 7, 8, 9 of ten equal on the warm pass (g6au_retained_supports_edges.rs:208-214); indices 2, 3, 4, 5, 6, 8, 9 for a distinct alias of the same cycle (g6au_nested_supports_resources.rs:107-112) |
| Work must repeat | `retained_context_limits > limits` (scheduler_review_regressions.rs:163-166) |
| Route audit empty afterwards | `support::assert_scheduler_roots` (T/support/mod.rs:205-221), or inline `route_audit.root.is_empty()` |

Many of these tests also run two orders in separate sessions (`for order in [[..],[..]]` or `for reverse in [false, true]`), for example scheduler_pending.rs:15-34 and review_closeout.rs:12-22.

## 3. Identity and term shape

**`Term` has 23 variants** (`R/templates/model.rs:75-168`). Ids are `u32` newtypes (`model.rs:9-16`). Terms are interned, so `TermId` equality is identity within one Session (`model.rs:1-2`). Ids are allocation-order numbers and mean nothing across sessions.

| # | Variant and fields (model.rs line) | What an id-free rendering needs | Where it is reachable |
|---|---|---|---|
| 1 | `Component { instance: InstanceId, definition: TermId }` (:79) | The instance key (declaration path, environment, creation path, `surface`, `role_owner`), plus the definition | `Store::instance_key` (:930) gives `InstanceKey` (:170-177); creation path via `Store::creation_sites` (:939, `pub(crate)`) |
| 2 | `Alias { reference, target }` (:83) | Both children. `support::resolve` strips it (`T/support/mod.rs:60`); `reference` returns it raw | `Store::term` (:693), `unalias` (:682) |
| 3 | `Declared { reference, target, transparent: bool }` (:87) | Both children and the flag | `Store::term` |
| 4 | `Surface(TermId)` (:92) | Tag and inner term | `Store::term` |
| 5 | `PackBuiltin(PackBuiltin)` (:93) | `Length` or `Element` (:69-73) | self-contained |
| 6 | `Nominal { symbol: SymbolId, category }` (:94) | Qualified symbol path, declaring file, kind; `Category` (:20-37) | `Core::symbol` (`R/declarations/mod.rs:105`), `Symbol{name, origin, scope, ..}` (`R/declarations/model.rs:188-197`); owner walk over `Core::scope(..).role == ScopeRole::Owned(owner)` (`mod.rs:193`, `model.rs:147-153`), as `R/resolved_graph/build.rs:816-827` does; file via `Core::scope_file` (`mod.rs:293`, `pub(crate)`) |
| 7 | `Bound { symbol, environment: EnvironmentId, category }` (:98) | Symbol path plus the environment: bindings, parent chain, owner, instance | `Store::bindings` (:916), `parent_environment` (:920), `environment_owner` (:832), `environment_instance` (:856) |
| 8 | `Constant { value: ConstantId, ty: TermId }` (:103) | The constant value and its type term | `Session::constant_value` (`R/templates/constants.rs:10`); the `constants` field is `pub(super)` (`resolve.rs:104`) |
| 9 | `Variable { symbol, domain: Domain }` (:107) | Formal's symbol path, and the domain bitset | `Domain` (:41-62) exposes `accepts` and `includes`; the raw bits are private |
| 10 | `FamilyVariable { symbol, signature: SignatureId }` (:111) | Symbol path and the signature | `Store::signature_of` (:987) gives `Signature{formals: Vec<Formal>}` (`R/templates/binding.rs:7-30`). `ConstraintId` has an interning function (:992) and no reader (field private, :543) |
| 11 | `Family { symbol, environment, signature }` (:115) | Rows 6, 7 and 10 | as above |
| 12 | `FamilyView { family: TermId, formal: SymbolId, signature, environment }` (:120) | Family term, formal path, signature, environment | as above |
| 13 | `Application { family: TermId, arguments: PackId, category }` (:126) | Family term, argument list, category. The selected specialization is not in the term; it is in `Session.selected` (`resolve.rs:41`) | `Store::elements` (:771), `len` (:757); `published_application` (`resolve.rs:172`, `pub(crate)`) |
| 14 | `Member { receiver: TermId, name: String }` (:131) | Receiver and name | `Store::term` |
| 15 | `Pack(PackId)` (:135) | Elements in order | `Store::elements`, `element` (:777) |
| 16 | `Sequence { fixed: PackId, tail: Option<TermId> }` (:137) | Fixed elements and the tail | as above |
| 17 | `DependentPack(SymbolId)` (:142) | Formal's symbol path | `Core::symbol` |
| 18 | `PendingApplication { family, segments: Vec<Segment> }` (:143) | Family, and segments in order: `Segment::Known(PackId)` or `Pending(TermId)` (`binding.rs:88-92`) | `Store::term`, `elements` |
| 19 | `PendingReference { syntax: u32, steps: u32, template: TermId }` (:147) | The source position of `syntax`, not the number, plus `steps` and `template` | `syntax` indexes `Session.syntax_nodes: Vec<(&Value, ScopeId)>` (`resolve.rs:37`, `pub(super)`). The index is allocation order (`source_task.rs:64-74`; `constants.rs:23-28`) |
| 20 | `PendingExpansion { syntax, environment }` (:152) | Source position and environment | as 19 and 7 |
| 21 | `PendingValue { syntax, environment }` (:156) | Source position and environment | as 19 and 7 |
| 22 | `PendingIndex { receiver: TermId, index: TermId }` (:160) | Both children | `Store::term` |
| 23 | `PendingPackIndex { syntax, environment }` (:164) | Source position and environment | as 19 and 7 |

Related facts:

- `Term::Bound` is produced whenever a symbol is reached in a non-empty environment, otherwise `Nominal` (`source_task.rs:842-850`).
- `Store::equivalent` (:689) is a second, coarser relation. `R/templates/semantic.rs:56-96` maps `Alias` to its target, `Declared` to target or reference by `transparent`, `FamilyView` to its family, and canonicalises packs. The tests assert both relations.
- The dependent flag is computed at interning (`model.rs:608-637`); `Store::contains_dependent` (:677) reads it.
- Accessors marked `pub(crate)` or `pub(super)` above are not callable from `T/` (a separate crate): `scope_file`, `note` (`mod.rs:302`), `creation_sites`, `syntax_nodes`, `constants`, `published_application`.

**Tests that assert results are distinct or equal as identities**

| Site | Exact assertion |
|---|---|
| scheduler_components.rs:13 | `assert_ne!(east, west);` then `matches!(s.store.term(east), Term::Component { .. })` (:15), `resolve(.., "A") == east` (:17), `counters.instances == 2` (:19). Source: `create Box as east create Box as west` |
| scheduler_components.rs:39-42 | `assert_ne!(resolve(s, scope, "EC").unwrap(), resolve(s, scope, "WC").unwrap());` for `east.child` and `west.child`; `counters.instances == 4` (:43) |
| template_sources.rs:67-72 | For (A,B), (C,D), (E,F): `assert_ne!(a, b); assert!(s.store.equivalent(a, b));` (`Types.Named` against `Integer`, and so on) |
| template_sources.rs:517-518 | `assert_ne!(a, b); assert!(matches!(s.store.term(a), Term::Surface(inner) if *inner == b));` (`Contract.Surface` against `Contract`) |
| template_sources.rs:521-522 | `assert_ne!(c, d); assert!(s.store.equivalent(c, d));` |
| template_sources.rs:41-43 | `matches!(s.store.term(raw), Term::Alias { .. })` and `assert_ne!(raw, s.store.unalias(raw));`, using `support::reference` |
| template_sources.rs:427 | `assert_ne!(a, b);` for `Values[Integer].Items` against `Values[Text].Items` (both an empty list, different list types) |
| template_sources.rs:580-582 | `a == B`, `c == D`, `assert_ne!(a, c);` (unapplied `Store` against `Store[]`) |
| template_sources.rs:742 | `resolve(.., "A") == resolve(.., "B")` across an import: `a.Box[Integer].Item` against `Box[Integer].Item` |
| g6au_decisions.rs:102 | `assert_ne!(yes, no);` |
| scheduler_variadics.rs:575-581 | `assert_ne!(l, r);` and `matches!(s.store.term(l), Term::PendingValue{environment,..} if *environment==left)`: same syntax, two environments |
| review_closeout.rs:112 | `assert!(s.store.equivalent(allowed, wanted));` |
| template_goldens.rs:17-20 | Graph side: `assert_ne!(roots[0].identity(), roots[1].identity());` and the alias targets equal |
| resolved_graph.rs:78-85 | Graph side: equal roots for a repeated request, distinct records and fields, shared declared type |
| resolved_graph.rs:713-714 | Graph side: `assert_eq!(first.path(), second.path()); assert_ne!(first.identity(), second.identity());`. Two specialization formals `F` share a path and differ in identity |

The dominant expectation form in S tests is equality with a second query in the same session, for example `assert_eq!(resolve(s, scope, "A").unwrap(), resolve(s, scope, "B").unwrap())` (template_sources.rs:751-758, with `alias B = Integer`).

**Existing id-free forms of a term at `c9255ad`**

1. **Parity harness JSON** (crate-private, partial, lossy):
   - `identity()` at `R/templates/parity.rs:483-558` emits `[uid, [], surface_flag, env, args, null]`. `uid` is `"{file}:{offset}:{kind}:{name}"` (`parity.rs:91-106`). It follows `Alias` and `Declared` to `reference` and `FamilyView` to `family`. It flattens the environment parent chain, sorted by uid (:452-481). For an `Application` it substitutes the selected specialization from `session.selected` (:535-540). It returns `None` for every other variant.
   - `root_identity` / `term_identity` at `R/templates/parity/retained.rs:26-129` add `PendingValue` (as a source context), `Constant`, `Application`, `PendingApplication`, `Family`/`Bound`, `Pack` and `Member`. Anything else is `{"unavailable": ..}` (:127).
   - Both are bounded by depth 256 and a budget of 100,000 nodes (`parity.rs:492`).
2. **Resolved-graph JSON** (`R/resolved_graph/text.rs`, `json_profile.rs`). Node ids are `n-` plus xxh3-64 hex of a canonical JSON key (`text.rs:372-377`), with a `-k` suffix on collision in insertion order (:379-395).
3. **Test-only string renderer**, not in the commit: `result()` in the probe file (`evidence/gap_probable_defects.rs:44-73`). It prints `Nominal`, `Bound` and `Family` as the bare symbol name and anything else as `<unrenderable {other:?}>`.
4. `prototype.rs:162 render` works on the prototype's own term model, not `templates::Term`.

`tests/data/templates/README.md` says the `.expected` files "are retained historical evidence and are no longer read by acceptance tests". There are 10 `.expected` files and 20 `.resolved.garns.json` files in that directory.

**What the resolved-graph node form contains**

- A declaration node's identity key is `["garns.graph.identity", 2, "declaration", kind, origin file, path]`. When it has a context role, the key adds `"context"`, the role (`family`, `bound`, `application`, `family_view`, `definition`, `formal`), the header token text, the identity owner's id, argument ids, and (formal id, actual id) pairs (`text.rs:306-345`).
- `path` is the owner-walk name path (`build.rs:816-827`). Line and column are in the node body, not in the key (`resolved_graph.rs:255-276` asserts ids survive line changes).
- A node body has `kind, name, path, origin{source,line,column,end_line,end_column}, bindings, arguments, alias_target, constant_value, view` (`text.rs:113-116`).
- Value nodes carry `{kind, integer_value | boolean_value | text_value}` (`text.rs:89-99`). Sequence nodes carry items.
- Diagnostics carry `severity, code, message, origin, related[{message, origin}]` (`text.rs:217-233`). The message text is in the serialized bytes.
- Bindings are flattened over the environment parent chain, nearest first, sorted by formal file, position and name (`build.rs:722-744`).
- `graph_golden::check` asserts that reversing the request order yields byte-identical JSON after reversing `roots` (`T/support/graph_golden.rs:44-62`).

**What it does not cover.** `publish_term` (`build.rs:448-619`) first applies `unalias` (:449), then handles only:

- `Declared` (follows `reference`);
- `Constant`, not lists (:461-463);
- `Pack`;
- `Nominal` of kind BuiltinType, Module or Parameter (:491);
- `Family` and `Bound` of kind Module or BuiltinType (:711-719);
- `Application` whose family is a `Term::Family` and which has a published environment (:537-551);
- `FamilyView`.

Every other variant returns `E_GRAPH_UNSUPPORTED` "alias result is not yet published" (:615). That includes `Component`, `Surface`, `Member`, `Variable`, `Sequence`, `DependentPack` and all six `Pending*` variants. Further limits:

- An unsupported result aborts the whole graph, not one root (`build.rs:191`).
- Alias roots with formals are rejected (:428-430); pack alias roots are rejected (:442-444).
- The program must have no unsupported declaration features (:99-104).
- `Component` is published only by the application entry (`R/resolved_graph/build/application.rs:26, 170`).
- `category`, `domain` and `signature` are not in the key. A family signature enters only as header token text (`build.rs:640-648`).

The 20 goldens in `tests/data/templates` hold 176 roots (167 complete, 9 failed), 269 declaration nodes (name_alias 167, module 48, builtin_type 37, parameter 17), 67 sequence nodes, 29 binding nodes, 9 value nodes and 10 diagnostics.

## 4. Diagnostics

`Diagnostic` (`R/declarations/model.rs:284-298`) derives `Clone` only, so tests cannot compare whole values. Its `Debug` prints six fields (:300-306).

| Field | Type | Visibility |
|---|---|---|
| `code` | `&'static str` | pub |
| `message` | `String` | pub |
| `file` | `String` | pub |
| `line` | `usize` | pub |
| `column` | `usize` | pub |
| `related` | `Vec<Note>`; `Note{file, line, column, declaration}` (:276-282) | pub |
| `source_node` | `Option<usize>` (pointer identity) | pub(crate) |
| `cycle_origin` | `Option<Arc<()>>` | pub(crate) |

`Session::diagnostic` fills `file` from the scope and sets `related` empty (`R/templates/resolve.rs:241-253`).

Field reads in test code, counted as textual `.field` occurrences after stripping strings and comments:

| Scope | code | message | line | column | file | related |
|---|---|---|---|---|---|---|
| 40 support-driven files: occurrences | 220 | 37 | 48 | 18 | 1 | 1 |
| 40 support-driven files: files with at least one | 37 | 18 | 19 | 10 | 1 | 1 |
| All 58 files: occurrences | 240 | 42 | 52 | 24 | 11 | 4 |
| All 58 files: files with at least one | 44 | 22 | 21 | 13 | 4 | 2 |

In the 18 other files these fields are mostly graph `Error`/`Origin` or linker diagnostics, not session diagnostics; `.code()` method calls there number 19.

How the fields are used in the support-driven files:

- **message.** Exact equality at `selection_records.rs:103` (`"Selected has no member Key"`), `:130`, and `containment.rs:90, 96`. Inside a compared (code, message, line, column) tuple at `containment.rs:29-35, 59-66`, `reproductions.rs:36, 133`, `retained_argument_values.rs:30`, `retained_formal_members.rs:29`, `retained_signature_defaults.rs:22`, `retained_written_constructors.rs:31`, `variadic_coverage_reconciliation.rs:54`. Equality of two messages at `template_sources.rs:462`. All others are `.contains(..)` or `.starts_with(..)`, about 22 sites, for example `g6au_retained_requirements.rs:40`.
- **line and column.** Exact triples at `g6au_retained_concept_resources.rs:105-112, 127-144, 177-183`; `error.line == 4` at `g6au_retained_supports_edges.rs:186`.
- **file.** One read: `template_sources.rs:595` (`"/p/main.garns"`).
- **related.** One read: `template_sources.rs:886` (`diagnostic.related.len() == 2`).

Graph goldens also pin diagnostics byte for byte (code, message, origin, related): 10 diagnostics in 6 of the 20 template goldens.

## 5. Pending and dependent outcomes

A pending outcome is not a separate result type. The entry returns `Ok(TermId)` and the term's dependent flag is true. The parity harness names it the same way: `kind = "pending"` iff `contains_dependent(term)` (`R/templates/parity.rs:210-214`).

| Form | Citations | Count in the 40 support-driven files |
|---|---|---|
| `assert!(s.store.contains_dependent(term))` on an `Open` query | scheduler_pending.rs:27; g6au_nested_supports_resources.rs:212-213; g6au_retained_concept_resources.rs:285-286; g6au_decisions.rs:203-204; review_closeout.rs:65 | 36 `contains_dependent` uses in 16 files, including negations |
| `!contains_dependent` for a closed result | g6au_nested_supports_resources.rs:204, 225, 230; g6au_retained_supports_edges.rs:188 | included above |
| A specific pending variant and its shape | template_sources.rs:599 (`Term::PendingPackIndex { .. }`); template_sources.rs:710-713 (`segments` is `[Segment::Pending(_)]`); variadic_closeout.rs:153-159 (three segments: Known of length 1, Pending, Known of length 1) | 5 `Term::Pending*` matches in 3 files |
| Pending identity by environment | scheduler_variadics.rs:575-581 | 1 test |
| Table rows with expectation `"PENDING"` | retained_structural_paths.rs:254; retained_pack_expressions.rs:178; variadic_coverage_reconciliation.rs:44 | 3 helpers |
| Recheck after binding: pending for `Open`, concrete for bound siblings, two orders, two passes | scheduler_pending.rs:15-34; g6au_decisions.rs:199-207 | |
| Parity JSON `outcome.kind == "pending"` | template_parity.rs:195, 328; template_supports_parity.rs:271; template_concept_parity.rs:282, 294 | R tests only |

No committed test compares the content of a pending term across sessions.

## 6. Counters and growth

**`T/support/mod.rs:63-66`, verbatim**

```rust
/// Every work counter, including the Cell counters (omitting those once hid
/// a quadratic), for growth checks.
#[allow(dead_code)]
pub fn counters(s: &Session<'_>) -> Vec<(&'static str, u64)> {
```

- `Counters` has 102 `pub` fields (`R/templates/model.rs:382-504`). Four are `Cell<u64>`: `retained_preflight_nodes`, `reporting_nodes`, `reporting_path_steps`, `environment_steps`.
- `support::counters` returns 105 entries: 99 `Counters` fields plus six from `s.uses` (`mod.rs:78-83`).
- The three `Counters` fields it omits are `source_cache_entries`, `source_syntax_entries`, `source_peak_dependency_keys`; `scheduler_growth.rs:20-32` adds them.

**Metrics outside the 102-field `Counters`**

| Metric | Definition | Visibility | How tests see it |
|---|---|---|---|
| Runtime `Metrics`: `unique_tasks, polls, completed_tasks, requests, join_slot_updates, notifications, stall_passes, stall_graph_visits, blocked_tasks_observed, peak_live_tasks` | `R/templates/execution.rs:43-56`; accessor `Runtime::metrics()` :377 | `pub(super)` inside private `mod execution` (`R/templates/mod.rs:15`). Not public outside the crate | Only as copies in `Counters.retained_{tasks, polls, requests, join_slots, notifications, stall_passes, stall_graph_visits, peak_live_tasks}` (`R/templates/retained_selection.rs:611-632`). `completed_tasks` and `blocked_tasks_observed` are not copied. In-source `execution/tests.rs` reads it directly |
| Set-store `Metrics`: `node_visits, nodes_allocated, unions, lookups, iteration_visits, recipe_conversions` | `R/templates/recipe_sets.rs:49-57` | `pub(super)`, private module | Copied to `Counters.retained_set_{node_visits, nodes, unions, lookups, iterations, conversions}` (`R/templates/guard_proofs.rs:504-509`) |
| `PackWork`: `stored_elements, hashed_elements, hash_ranges, comparisons, traversed_elements, arrays, slices, node_visits, concat_nodes, structural_storage, power_steps` | `R/packs.rs:22-35`; `Packs::work()` :616 | `pub` | `Store::pack_work()` (`model.rs:791`), `semantic_pack_work()` (:794), `pack_comparisons()` (:798), `Uses::pack_work()` (`R/templates/uses.rs:752`) |
| `Uses`: `evidence_steps, environment_steps, pack_evidence_steps, pack_union_steps`; `environment_lookup_state()`, `retained_records()` | `uses.rs:138-141, 462, 758` | `pub` | read directly |
| Declarations `Counters`: `lookups, provenance, files_linked, ancestry, bindings, pack_lookups, specialization_nodes` | `R/declarations/model.rs:376-390` | `pub` via `Core::counters()` (`mod.rs:210`) | read directly |
| Graph `Work`: `record_visits, field_visits, type_requests, published_nodes, retained_transport_bytes` | `R/resolved_graph/mod.rs:134-141` | `pub` via `ResolvedGraph::work()` (:256) | read directly |
| `RouteAudit`: `root, in_task, scheduler, helpers` | `R/templates/resolve.rs:19-26` | `pub` | read directly |

**In-task work visible only through `Counters` today**

| Work | Where counted | Other route |
|---|---|---|
| Projection | `selection_projections`, `projection_path_steps`, `source_alias_projections`, `source_alias_projection_nodes`, `support_rebase_slots` (increments in `retained_projection.rs`, `retained_selection/source_alias.rs`, `retained_support_composition*.rs`) | none |
| Classification and cause handling | `selection_causes`, `selection_paths`, `retained_failure_recipe_visits`, `composition_*` | none |
| Set union | `retained_set_unions`, `retained_set_node_visits`, and the other four set counters | the crate-private set-store metrics they are copied from; causal pack unions also in `Uses::pack_union_steps` |
| Matching | `pattern_steps`, `ordering_pairs`, `normalization_steps` (`matching.rs`) | none |
| Environment steps, semantic | `Counters.environment_steps` (`model.rs:885-886, 906-907`) | none |
| Environment steps, causal | not in `Counters` | `Uses::environment_steps` (pub) |

Runtime `Metrics` counts tasks, requests and polls. A pure function called inside a task changes none of its ten fields.

**Growth tests on the session entry.** Unless noted, the bound is `b*10 <= a*45` (4.5x for 4x input).

| Test (file:line) | Generator | Sizes | Metrics read | Bound |
|---|---|---|---|---|
| scheduler_growth.rs:141 | `work(n, shape)` :83-139; shapes peel, forward, fanout, constructor | 64, 256 | `counts(s)` :15-68: the 105 support counters, 3 `source_*`, 7 core counters, 33 `PackWork` values (value, semantic, causal), plus `reporting_output_nodes` | every entry, with `a.max(1)` |
| scheduler_growth.rs:186 | `mixed_cycle_work(n)` :158-183 (`E_ALIAS_CYCLE`) | 64, 256 | `counts` | 4.5x |
| scheduler_growth.rs:278 | `causal_work(n, shape)` :255-276, source :202-254; shapes x14, x14_failure, x14_projected, x14_projected_failure, x15, x15_fixed; two passes, names reversed on the second | 64, 256 | `counts` | 4.5x |
| scheduler_growth.rs:401 | `reporting_shape_work(n, "x15_fixed")` :372-398 | 64, 256 | delta of `counts` across `report_retained_proofs()` | 4.5x; 6.0x for `composition_map_entries` and `composition_map_hits` |
| scheduler_growth.rs:438 | `reporting_work(n)` (x15) | 64, 128 (printed only), 256 | same delta | same |
| scheduler_growth.rs:490 | `causal_failure_work(n)` :466-488 (`E_NO_SPECIALIZATION`, twice) | 64, 256 | `counts` | 4.5x |
| scheduler_growth.rs:542 | `recursive_family_forwarding_work(n)` :506-539 | 64, 256 | `counts` | 4.5x; 6.0x for the two map counters |
| g6au_nested_supports_growth.rs:205, :252, :315, :324, :403 | `negative_wide` :177; `chain(count, carried, success)` :213; `ambient(count, success)` :265; `cyclic_fanout` :332 | 256, 1024 | `measured()` :10-75, 61 named values, delta from initial | every entry, `linear()` :167-175, no `max(1)` |
| g6au_retained_concept_growth.rs:228, :243, :286, :339, :398 | `chain(count, carried, value, mixed)` :183; `shared` :257; `ambient` :297; `scalar_bridge` :373; `arithmetic(count, nested)` :352 | 256, 1024; nested arithmetic 4, 16 | `measured()` :10-83, 69 named values | every entry, `linear()` :173-181 |
| g6au_retained_requirement_growth.rs:115 | `work(count)` :49-111 | 256, 1024 | `measured()` :12-47, 31 values | every entry |
| g6au_retained_supports_growth.rs:183, :274 | `work(count, one_root)` :68; `positive_work(count)` :198 | 256, 1024 | `measured()` :8-62, 50 values | every entry |
| g6au_retained_selection.rs:258 | local `work(n)`, asserted at :348-358 | 256, 1024 | 16 counters (`retained_growth_work` :237) | every index |
| g6au_retained_packs.rs:333 | `count_work(n)` | 256, 1024 | about 20 named deltas (:286-326) | every entry, `a.max(1)` |
| retained_argument_values.rs:206 | `work(count)` :179-203 | 64, 256 | delta of `support::counters` | every entry |
| retained_formal_members.rs:337 | `chain(size)` :298-321 | 64, 256 | delta of `support::counters` | every entry |
| retained_member_values.rs:326, :331 | `chain(size, sum)` :282-310 | 256, 1024 | file-local `counters` :161 (77 entries) | every entry |
| retained_pack_expressions.rs:463, :468, :473, :482, :508 | `guarded_tail` :408, `last_element`, `expansion_support`, `non_deduced`, `repeated_certification` :489 | 256, 1024; the last 64, 256 | file-local `counters` :257 (72) | every entry |
| retained_structural_paths.rs:535, :546, :557, :689, :703, :720, :725 | `written_support` :487, `captured_module_support`, `nested_tail` :500, `fanout`, `fanout_with(_, true)`, `chain`, `walk` | 256, 1024 for the first three; 64, 256 for the rest | file-local `counters` :345 (74) | every entry |
| retained_written_constructors.rs:167 | `work(n)` :126-161 | 64, 256 | delta of `support::counters` | every entry |
| selection_records.rs:180 | `rejection_work(count)` :140-176 | 64, 256 | `pattern_steps, selection_candidates, selection_causes, selection_paths, selection_projections` | `large <= small*4.5`; each must be nonzero |
| reproductions.rs:89 | `f2_causal_steps(n)` :77-84 | 256, 1024 | `s.uses.environment_steps` | 4.5x |
| environments.rs:667, :673, :683, :769 | `f2_source` :568; `deep_source` :714 | (128,512), (256,1024); deep 64 to 256 and 128 to 512 | `counters.environment_steps`, `uses.environment_steps`, lookup state, core name lookups; :683 also wall clock | 4.5x; clock 6x |
| probe_sources.rs:6, :55, :95, :143 | local `work(n, ..)` | 256, 1024 | one summed number: `frames + source_alias_bodies + source_alias_projections + source_alias_projection_nodes + pattern_steps + pack_elements + causal_value_nodes + uses.*` (:29-37, :69-77, :118-123, :192-197) | 4.5x on the sum, and wall clock at most 6x |
| probe_sources.rs:485, :532, :705, :726 | local `work` | 256, 1024 | `causal_value_nodes + validity_nodes` (:510-511); `uses.environment_steps` or `uses.pack_evidence_steps + pack_elements` (:573-578); `causal_value_nodes` (:716, :740) | 4.5x |
| template_sources.rs:346, :644, :961 | local `work(n)` | 256, 1024 | `validity_nodes`; `pack_elements`; core `lookups` delta | 4.5x |
| template_sources.rs:665, :809 | local `work(n)` | 64, 256 | `pack_elements`; core `specialization_nodes` | 4.5x |
| template_sources.rs:935 | local `work(n)` | 64, 256 | `(normalization_steps, pattern_steps)` | exact: `b == (4*a.0, 4*a.1)` |

**Growth tests off the session entry**

| Test | Sizes | Metrics | Bound |
|---|---|---|---|
| resolved_graph.rs:176 | 64, 256 | `field_visits`, `published_nodes`, scheduler audit sum, JSON length, `retained_transport_bytes` | 4.5x |
| declarations.rs:80, :85, :93 (`assert_linear` :57-77) | 64 to 256, 64 to 256, 1024 to 4096 | every core counter; best wall clock of three | 4.5x; clock 6x |
| name_lookup.rs:268 | 256, 1024 | core lookups | 4.5x |
| packs.rs:128 | (asserted :138) | pack lookups | 4.5x |
| substitution.rs:7, :79, :221 | 256, 1024 | `Uses` steps | 4.5x |
| environments.rs:525, :544 (ignored; 16,384 and 65,536), :902 | 256, 1024 | Store and Uses steps; clock | 4.5x; clock 6x |
| templates.rs:503 | 256, 1024 | `pattern_steps` | `b <= 4*a` |
| templates.rs:525 | 256, 1024 | `bindings, expansion_elements, normalization_steps, instances` | exact 4x |
| templates.rs:597 | 16, 64 | `ordering_pairs` | exactly `n(n-1)/2` |
| templates.rs:489 | depth 100 | `pattern_steps` | `< 500` |

**In-source growth tests under `R/`**

| Test | Sizes | Metrics | Bound |
|---|---|---|---|
| `templates/zip_failures/tests.rs:160` (asserted :251-257) | `work(16, true)`, then 64, 256 | `uses.evidence_steps` delta over projection and classification | 4.5x |
| `templates/zip_failures/tests.rs:261` (asserted :353-358) | 64, 256 | `uses.evidence_steps` delta | 4.5x |
| `templates/matching.rs:1045` | 64, 256 | `(pattern_steps, paths.len(), causes.len())` | 4.5x each |
| `packs.rs:942` | 64, 256 | `stored_elements`, `hashed_elements`; `node_visits` | 4.5x; node_visits 8x |
| `templates/execution/tests.rs:240-242, :309-313` | per size | runtime `Metrics` | exact formulas: tasks = size, polls = 2*size - 1, requests = size - 1 |

Patterns across these tests:

- Every growth test builds a new source per size, so each size is a separate program.
- The usual pair is 64/256 or 256/1024. Three sizes occur once (scheduler_growth.rs:438-441, middle size printed only).
- Whole-counter-set gates use `a.max(1)`; the `linear()` helpers do not, so a counter that is zero at the small size must stay zero.

## 7. The probe file

`/Volumes/projects/limbo/garns-wz/garns/dev-docs/codebase-review-2026-11-14/evidence/gap_probable_defects.rs`: 593 lines, 26 `#[test]`, byte-identical to `gap-oracle/gap_probable_defects.rs`. Results are from `gap-oracle/defects-c9255ad.log` (`:719`: "10 passed; 16 failed"; failure list `:701-717`).

Entries:

- **Session entry (24 tests).** `check` (:99-131) calls `observe` (:77-94), which uses `support::program` and `support::resolve`. `check` runs the queries in declared order, in reverse order, and each alone in a fresh session; each run goes twice, cold then warm. Expectations are strings: a term rendered by `result()` (:44-73), or `error CODE` matched on the code prefix (:111-115).
- **Production graph entry (2 tests).** `graph_state` (:134-152) calls `resolve_program(.., 4096)` and compares `state=.. diagnostics=[codes]`.

| # | Line | Test | Entry | At c9255ad (log line) |
|---|---|---|---|---|
| 1 | 157 | bm4_one_element_expansion_then_written_argument_binds_two_fixed_formals | session | FAILED (461) |
| 2 | 168 | bm4_empty_expansion_then_two_written_arguments_binds_two_fixed_formals | session | FAILED (417) |
| 3 | 179 | bm4_written_expansion_written_binds_three_fixed_formals | session | FAILED (513) |
| 4 | 190 | bm4_value_formals_after_an_expansion | session | FAILED (491) |
| 5 | 201 | bm4_fixed_formal_then_pack_receiver_after_an_empty_expansion | session | FAILED (439) |
| 6 | 212 | bm4_control_neighbouring_shapes_that_do_not_hit_the_cursor_hole | session | ok (395) |
| 7 | 237 | bm4_through_the_production_graph_entry | `resolve_program` | FAILED (469) |
| 8 | 276 | f5_alias_template_dependent_failure_first_must_not_hide_the_fixed_failure | session | FAILED (535) |
| 9 | 288 | f5_control_alias_template_fixed_failure_first_is_hard | session | ok (561) |
| 10 | 300 | f5_control_alias_template_fixed_failure_alone_is_hard | session | ok (548) |
| 11 | 312 | f5_control_alias_template_two_dependent_failures_reject_the_candidate | session | ok (574) |
| 12 | 326 | f5_member_alias_only_as_supplied_dependent_failure_first | session | FAILED (647) |
| 13 | 338 | f5_control_member_alias_only_as_supplied_fixed_failure_first | session | ok (612) |
| 14 | 350 | f5_member_alias_only_bs_supplied_dependent_failure_first | session | FAILED (669) |
| 15 | 362 | f5_control_member_alias_only_bs_supplied_fixed_failure_first | session | ok (625) |
| 16 | 376 | f5_control_inline_fixed_sibling_is_hard_in_both_argument_orders | session | ok (599) |
| 17 | 395 | f5_two_callers_of_one_alias_each_keep_their_own_fixed_failure | session | FAILED (697) |
| 18 | 431 | aa_control_direct_module_argument_to_a_surface_constrained_formal | session | ok (368) |
| 19 | 450 | aa_alias_argument_to_a_surface_constrained_formal | session | FAILED (265) |
| 20 | 466 | aa_alias_argument_answer_does_not_depend_on_query_order | session | FAILED (199) |
| 21 | 487 | aa_alias_template_argument_to_a_surface_constrained_formal | session | FAILED (317) |
| 22 | 508 | aa_control_alias_forwarded_through_a_formal_or_a_pack | session | ok (349) |
| 23 | 531 | aa_closed_alias_argument_inside_a_probe | session | ok (324) |
| 24 | 544 | aa_alias_argument_to_a_signature_constrained_formal_matches_the_direct_answer | session | FAILED (237) |
| 25 | 564 | aa_alias_argument_to_a_record_constrained_formal_matches_the_direct_answer | session | FAILED (218) |
| 26 | 580 | aa_through_the_production_graph_entry | `resolve_program` | FAILED (376) |

- The 16 failures are 6 `bm4_*` (five session, one graph), 4 `f5_*` (session) and 6 `aa_*` (five session, one graph). The 10 passes are the eight `*_control_*` tests plus tests 6 and 23.
- Graph-entry failures: subject `state=failed diagnostics=["E_INTERNAL"]` against control `state=complete diagnostics=[]` (log :369-376, :462-469).
- Test 20 in the reversed order `bad_through, bad_direct, through, direct`: cold pass `bad_through = E_INTERNAL`, `through = E_INTERNAL`; warm pass in the same session `bad_through = E_CONSTRAINT`, `through = Integer` (log :173-180). In the declared order all four are right on both passes (:165-172). Alone, `through` and `bad_through` are `E_INTERNAL` on both passes (:183-184, :187-188).
- `NOTES.txt`: the same 16 fail at `079e9a1`; at `e6f7502` 20 of 24 pass, where the two graph tests do not exist.

## 8. Concurrency of a capture

How the resolver runs under test:

- `support::program_with_depth` runs the whole closure inside `garns_resolver::stack::run(8192, ..)` (`T/support/mod.rs:16-36`).
- `stack::run` spawns one scoped thread named `garns-resolver`, joins it, and turns a panic into `Err("E_INTERNAL: ..")` (`R/stack.rs:48-64`). `program` then unwraps that (`mod.rs:36`). A failed assertion inside the closure unwinds the worker and drops the Session before the test thread panics.
- Each `program` call is synchronous within its test. A test usually makes several calls (per order, per size, per limit).
- Graph entries run their own `stack::run` inside `resolve_document_selection` (`R/resolved_graph/build.rs:89`); `replay_plain` uses `stack::run(65_536, ..)` (`R/templates/parity.rs:44`).
- Other threads: `g6au_retained_concept_resources.rs:327-361` spawns its own 8 MiB thread; `template_sources.rs:731` calls `stack::run(8192)` itself. Neither goes through `support::program`.
- `environments.rs:16-22` serialises its tests with a static `Mutex`.

Processes:

- `scheduler_review_regressions.rs:144-204` re-executes its own test binary: `Command::new(current_exe())` with `--exact increasing_requirement_expansions_hit_a_resource_limit --nocapture` and env `GARNS_REVIEW_DEPTH_CHILD=1` (:179-187). All of that test's sessions run in the child (2 entries x 2 orders, depth 64, :146-177). The parent kills the child after 15 seconds (:188-201).
- `resolved_graph.rs:390-440` spawns a Python process (`GARNS_PYTHON`).
- `run_tests.sh` ran `cargo test -p garns_resolver -p garns_values -p garns_syntax --no-fail-fast`: one process per test binary (58 integration binaries plus the lib tests), each with libtest's own threads.

What a capture writer therefore has to handle:

1. Several test threads per binary and several binaries write, plus one child process that can be killed mid-write.
2. A session can end by panic.
3. At `resolve_scheduled` there is no query name and no source text; a query is a `(node, scope, environment)` triple.
   - 339 tests derive it from an alias name with `after_token(view.origin.node(), "=")` and the empty environment.
   - `scheduler_variadics.rs:573-574` passes test-built environments.
   - Graph and application callers pass arbitrary nodes and environments.
4. Two S tests have no `support::program` call to supply the source.
5. A session is a script, not a set of independent queries:
   - queries are interleaved with `max_depth` mutation (`template_sources.rs:909`), `verify_deferred_composition` changes, `report_retained_proofs()` (`scheduler_growth.rs:356, 359, 378, 384`), and direct `store.intern` / `owned_environment` calls;
   - a repeated query can be served from `source_results` without running (`source_task.rs:110-112`).
6. Growth tests generate one program per size, up to 1,024 elements on the session entry, and repeat per shape.
7. Env `G6AU_VERIFY_COMPOSITION` changes session behaviour for every `program` call (`mod.rs:33`).

## Could not establish
- How many (source, script) cases a capture would produce, and their total size. This needs a run; only static call sites were counted.
- Whether any committed test other than g6au_nested_supports_resources.rs:221-240 yields two different outcomes for one query within one session. The scan matched literal query names only; table-driven tests that loop over names were checked for the limit and cycle files I read, not for all 366.
- What each of the 165 loop-warm tests asserts individually. The per-file line lists come from a script; the assertion kinds are established from the examples cited, not from reading every test.
- Exact assertion counts per diagnostic field. The figures are textual `.field` occurrences after stripping strings and comments; they include non-assert uses such as tuple construction and, in the 18 other files, graph Error and Origin fields.
- Where `source_results` is written and under which conditions an error is cached. Only the read at source_task.rs:110-112 and references at :344 and :492 were located; the cold E_INTERNAL then warm Integer sequence is established from the probe log, not from the code path.
- Whether a rendering built only from the accessors listed in section 3 is injective for all 23 variants. The data locations are established; injectivity was not analysed. Known open points: `ConstraintId` has no reader, `Domain` bits are private, and `Application` does not carry its selected specialization.
- Whether graph golden bytes are independent of interning order in general. The 22 `graph_golden::check` calls assert it for reversed root order only (graph_golden.rs:44-62); collision suffixes depend on insertion order (text.rs:379-395).
- The sizes compared in T/packs.rs:128 (only the assertion at :138 was read) and the exact entry counts of the delta lists in g6au_retained_packs.rs:286-326.

## Corrections to reviews
- Safety P2-7 cites `tests/support/mod.rs:60-61` for 'omitting those once hid a quadratic'. The doc comment is at T/support/mod.rs:63-64 (function signature at :66).
- Consistency (its line 346) says `program_with_depth` 'is used 26 times in 8 support-driven files, with limits from small values to 32,768'. 26 is the count of textual occurrences including five `use support::{..}` import lines. There are 21 call sites in 8 files, as Safety P2-4 says. The limits range from 5 (scheduler_variadics.rs:195) to 65,536 (scheduler_growth.rs:170, 258, 352, 375, 473, 516); 32,768 occurs once (probe_sources.rs:24).
- Safety P2-4 treats the 21 `program_with_depth` sites as the places depth enters. Depth and session parameters are also set at template_sources.rs:909 (`s.store.max_depth = 16` inside a running session), by `Session::new(core, 65_536)` at g6au_retained_concept_resources.rs:347 and `Session::new(core, 4096)` at template_sources.rs:741, and through `verify_deferred_composition` (T/support/mod.rs:33 from an env var; scheduler_growth.rs:260, 353; retained_structural_paths.rs:675).
- Safety P2-5 says '118 references to pending terms in 21 support files'. 118 in 21 files is the count of the substring `[Pp]ending`, which includes comments, alias names and test names. Assertion sites are: 36 `contains_dependent` calls in 16 files, 5 `Term::Pending*` pattern matches in 3 files (scheduler_variadics.rs:577, 580; template_sources.rs:599, 710; variadic_closeout.rs:153), and 3 table helpers with a "PENDING" expectation.
- Safety P2-5 ('no renderer exists at the baseline') and Consistency ('No canonical term rendering exists yet') hold for a text renderer in the tests. They omit that an id-free JSON projection of terms exists in the library at c9255ad: R/templates/parity.rs:483-558 (`identity`) and R/templates/parity/retained.rs:26-129 (`root_identity`, `term_identity`). It is crate-private, partial and lossy, and sits in the parity harness the draft drops. The resolved-graph JSON also uses content-hash node ids (R/resolved_graph/text.rs:257-365, 372-377).
- Safety P2-3's remedy speaks of 'the five local helpers'. Five files are involved, but there are six helper functions (`scheduled` x3, `answer`, `query`, `resolve`) and three inline sites (scheduler_growth.rs:174 and :479; scheduler_variadics.rs:573-574). The last passes non-empty environments built by the test, so it cannot be routed through `support::reference`, which always passes `empty_environment()` (T/support/mod.rs:51).
- Safety P2-3's table (298 / 40 / 19 / 1 / 8) is reproduced exactly. Two details it does not state: two of the 298 build their own Session without `support::program` (template_sources.rs:730-744; g6au_retained_concept_resources.rs:326-362), so a hook in `program` would miss their source; and one of the 298 also calls `replay_plain` (g6au_retained_concept_resources.rs:505).
- Safety 'Single entry' says one capture point exists for all session-driven tests at `resolve_scheduled`. That holds for the 339 support and local-helper tests and for graph entries. The 25 parity tests bypass it and enter at `run_source(Source::RegisteredEntry)` (R/templates/parity.rs:194-198; parity/historical.rs:64-75), and the application entry also uses `apply_scheduled` (R/application.rs:126).
- Safety P2-7 cites the runtime metrics as `execution.rs:45-48`. The struct is at R/templates/execution.rs:43-56 with ten fields, and it is `pub(super)` inside a private module (R/templates/mod.rs:15). The draft's phrase 'the runtime's public metrics' (section 3.5) has no public accessor at c9255ad; tests reach those numbers only through `Counters.retained_*` (R/templates/retained_selection.rs:611-632). The same is true of the set-store metrics (recipe_sets.rs:49-57, copied at guard_proofs.rs:504-509).
- Safety P2-4 describes the order dependence at g6au_nested_supports_resources.rs:221-240 correctly. For precision: the concept analogue does not flip. In g6au_retained_concept_resources.rs:291-298, `Deep` still fails with E_CONCEPT_LIMIT after `Shallow` has completed.
- Safety 'Record mode concurrency' says worker threads behind `stack::run` write one corpus. `stack::run` spawns one scoped thread and joins it (R/stack.rs:48-64), so each `program` call is synchronous within its test. Concurrent writers come from libtest's parallel test threads within a binary, from separate test binaries, and from the child process at scheduler_review_regressions.rs:179-187.
