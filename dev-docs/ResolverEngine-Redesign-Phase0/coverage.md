# Phase 0 coverage of the oracle's tests (step 0.3)

How each test of the frozen oracle (`native/oracle`, a copy of `native/resolver` at `c9255ad`) is carried into the conformance cases, per plan §3.4. Produced in step 0.3 from the capture run, the classification run and the oracle's test sources. The method and commands are in the step 0.3 section of `../ResolverEngine-Redesign-Phase0-Record.md`.

## Integration tests (`native/oracle/tests/*.rs`)

- **Tests**: `#[test]` functions in the file.
- **Captured tests**: tests with at least one case under `native/conformance/cases/captured/<file stem>/`.
- **Cases**: case files written for the file, one per captured session.
- **Growth tests (sessions)**: tests in `native/conformance/cases/growth-tests.txt` and the number of their captured sessions, which are not kept. §3.4 says growth tests are not captured literally; their generators are ported at step 0.7 (§3.7, `test-capture-inventory.md` §6).
- **Not captured**: tests that create no session step. Each has the disposition given.

| File | Tests | Captured tests | Cases | Growth tests (sessions) | Not captured | Disposition of tests not captured |
|---|---|---|---|---|---|---|
| `application_graph.rs` | 12 | 12 | 17 | 0 | 0 | — |
| `containment.rs` | 5 | 5 | 13 | 0 | 0 | — |
| `declarations.rs` | 8 | 0 | 0 | 0 | 8 | 8 declaration-level (`link_program`, `Core::new`): move with `garns_decl` (§3.4) |
| `environments.rs` | 11 | 0 | 0 | 4 (112) | 7 | 7 Store-level (`:136, :277, :291, :341`, and the off-entry growth tests `:525`, `:544` (ignored) and `:902`): kernel where the subject is carried, otherwise dropped (§3.4) |
| `g6au_admission.rs` | 6 | 6 | 7 | 0 | 0 | — |
| `g6au_decisions.rs` | 13 | 13 | 28 | 0 | 0 | — |
| `g6au_nested_supports.rs` | 6 | 6 | 20 | 0 | 0 | — |
| `g6au_nested_supports_growth.rs` | 5 | 0 | 0 | 5 (16) | 0 | — |
| `g6au_nested_supports_resources.rs` | 8 | 8 | 17 | 0 | 0 | — |
| `g6au_retained_boundaries.rs` | 5 | 5 | 10 | 0 | 0 | — |
| `g6au_retained_concept_growth.rs` | 5 | 0 | 0 | 5 (34) | 0 | — |
| `g6au_retained_concept_permissions.rs` | 5 | 5 | 16 | 0 | 0 | — |
| `g6au_retained_concept_resources.rs` | 13 | 13 | 34 | 0 | 0 | — |
| `g6au_retained_concepts.rs` | 8 | 8 | 27 | 0 | 0 | — |
| `g6au_retained_packs.rs` | 6 | 5 | 34 | 1 (2) | 0 | — |
| `g6au_retained_requirement_growth.rs` | 1 | 0 | 0 | 1 (2) | 0 | — |
| `g6au_retained_requirements.rs` | 11 | 11 | 46 | 0 | 0 | — |
| `g6au_retained_selection.rs` | 11 | 10 | 26 | 1 (2) | 0 | — |
| `g6au_retained_supports.rs` | 10 | 10 | 22 | 0 | 0 | — |
| `g6au_retained_supports_edges.rs` | 5 | 5 | 12 | 0 | 0 | — |
| `g6au_retained_supports_growth.rs` | 2 | 0 | 0 | 2 (6) | 0 | — |
| `import_paths.rs` | 2 | 0 | 0 | 0 | 2 | 2 declaration-level: move with `garns_decl` (§3.4) |
| `library_entry.rs` | 5 | 4 | 5 | 0 | 1 | 1 (`:82`): `resolve_library_program` fails `E_GRAPH_UNSUPPORTED` before any session query, so the session has no step and no file; stays a graph-entry test of the product crate |
| `name_lookup.rs` | 3 | 0 | 0 | 0 | 3 | 3 declaration-level (column D), no session: follow declaration linking to `garns_decl`; the growth one (`:268`) is off the session entry |
| `packs.rs` | 7 | 0 | 0 | 0 | 7 | 7 declaration-level (column D), no session: follow declaration linking to `garns_decl`; `:128` is an off-entry growth test |
| `probe_sources.rs` | 20 | 12 | 77 | 8 (30) | 0 | — |
| `prototype.rs` | 8 | 0 | 0 | 0 | 8 | 8 through `prototype::resolve`, not a session: `prototype.rs` is kept unchanged (§0, §2.9) |
| `reproductions.rs` | 9 | 8 | 10 | 1 (2) | 0 | — |
| `resolved_graph.rs` | 18 | 17 | 30 | 1 (2) | 0 | — |
| `resolved_graph_direct_rules_probe.rs` | 5 | 5 | 5 | 0 | 0 | — |
| `resolved_graph_oneof.rs` | 4 | 1 | 1 | 0 | 3 | 3 records API only (column N): stay with `resolved_graph/**` in the product crate |
| `resolved_graph_rules_probe.rs` | 4 | 4 | 4 | 0 | 0 | — |
| `retained_argument_values.rs` | 5 | 4 | 21 | 1 (2) | 0 | — |
| `retained_formal_members.rs` | 6 | 5 | 23 | 1 (2) | 0 | — |
| `retained_member_values.rs` | 4 | 2 | 27 | 2 (4) | 0 | — |
| `retained_pack_expressions.rs` | 8 | 3 | 25 | 5 (10) | 0 | — |
| `retained_signature_defaults.rs` | 2 | 2 | 4 | 0 | 0 | — |
| `retained_structural_paths.rs` | 10 | 3 | 30 | 7 (14) | 0 | — |
| `retained_written_constructors.rs` | 5 | 4 | 10 | 1 (2) | 0 | — |
| `review_closeout.rs` | 9 | 9 | 22 | 0 | 0 | — |
| `route_audit.rs` | 2 | 2 | 2 | 0 | 0 | — |
| `scheduler_aliases.rs` | 6 | 6 | 10 | 0 | 0 | — |
| `scheduler_components.rs` | 22 | 22 | 48 | 0 | 0 | — |
| `scheduler_growth.rs` | 10 | 3 | 6 | 7 (31) | 0 | — |
| `scheduler_pending.rs` | 4 | 4 | 6 | 0 | 0 | — |
| `scheduler_review_regressions.rs` | 12 | 12 | 137 | 0 | 0 | — |
| `scheduler_variadics.rs` | 28 | 28 | 54 | 0 | 0 | — |
| `selection_records.rs` | 5 | 4 | 19 | 1 (2) | 0 | — |
| `substitution.rs` | 5 | 0 | 0 | 0 | 5 | 5 Store-level (`Uses`; 3 off-entry growth): kernel where the subject is carried, otherwise dropped (§3.4) |
| `template_concept_parity.rs` | 3 | 0 | 0 | 0 | 3 | 3 parity (`replay_plain`): dropped with the parity harness (§3.4) |
| `template_goldens.rs` | 1 | 1 | 2 | 0 | 0 | — |
| `template_historical_parity.rs` | 4 | 0 | 0 | 0 | 4 | 4 parity: dropped with the parity harness (§3.4) |
| `template_parity.rs` | 12 | 0 | 0 | 0 | 12 | 12 parity: dropped with the parity harness (§3.4) |
| `template_sources.rs` | 52 | 46 | 60 | 6 (12) | 0 | — |
| `template_supports_parity.rs` | 5 | 0 | 0 | 0 | 5 | 5 parity: dropped with the parity harness (§3.4) |
| `templates.rs` | 17 | 0 | 0 | 0 | 17 | 17 Store-level: kernel where the subject is carried, otherwise dropped (§3.4) |
| `variadic_closeout.rs` | 9 | 9 | 16 | 0 | 0 | — |
| `variadic_coverage_reconciliation.rs` | 2 | 1 | 3 | 0 | 1 | 1 parser-only (`:142`), no resolver entry: not a resolver case |
| **Total** | 489 | 343 | 986 | 60 (287) | 86 | |

Reconciliation with `test-capture-inventory.md` §1:
- The 339 tests that reach `resolve_scheduled` through `support` or file-local helpers (columns S and H): 280 are captured and 59 are growth tests.
- The 65 tests that reach a session only through a graph entry (columns G and P outside S and H): `application_graph.rs` 12, `library_entry.rs` 5, `resolved_graph.rs` 18, `resolved_graph_direct_rules_probe.rs` 5, `resolved_graph_oneof.rs` 1, `resolved_graph_rules_probe.rs` 4, `template_goldens.rs` 1, and the 19 graph-golden-only tests of `scheduler_variadics.rs`. Of these, 63 are captured, one is a growth test (`resolved_graph.rs:176`), and one, `library_entry.rs:82`, makes no query.
- 280 + 63 = 343 captured tests and 59 + 1 = 60 growth tests, so 403 tests create session steps, the figure of step 0.2b.
- The 86 tests that are not captured are the 20 declaration-level tests (column D), 29 Store-level tests (St), 24 parity-only tests (R; the 25th, `g6au_retained_concept_resources.rs:459`, is also an S test and is captured, though its `replay_plain` call is not), 8 prototype tests (X), 4 tests with no resolver entry (N), and `library_entry.rs:82`.
- No file has an unexplained zero. The files with no case are the declaration-level, Store-level, prototype and parity files, and the five files whose every session test is a growth test (`environments.rs`, the four `*_growth.rs` files).

### Order classes

Of the 986 cases, 970 are `Independent` and 16 are `OracleOrderDependent`. Every case reproduces against the oracle through the runner: `Independent` cases in all three orders, cold and warm, and `OracleOrderDependent` cases in recorded order, cold.

| Cases | Orders that disagree with the recording | Cause |
|---|---|---|
| 10 `application_graph.rs` sessions | reverse and one session per query, cold | A later step's environment is a component or owned environment built from an earlier step's result. Without that step first, the replay cannot build it and answers `E_REPLAY_ENVIRONMENT` at those positions only. Order-dependent by construction. The other 7 `application_graph.rs` sessions are `Independent`. |
| `g6au_nested_supports_resources.rs` `contextual_depth_failure_does_not_poison_a_shallow_suffix`, sessions 0 and 1 | session 0: recorded warm, reverse and one session per query; session 1: reverse and one session per query | The depth limit (`E_ALIAS_LIMIT` at 64) depends on what the session has already resolved: `Deep` fails cold and succeeds once `Shallow` has run, and the reverse runs move the failure to the other `Deep` positions. This is the order dependence of `g6au_nested_supports_resources.rs:221-234`. |
| `g6au_nested_supports_resources.rs` `structured_edge_keeps_the_whole_cyclic_dependency_closure`, sessions 0 and 1 | reverse and one session per query, cold | The `E_ALIAS_CYCLE` diagnostic is reported at the cycle member the first query enters (line 2 in recorded order, line 4 in reverse). Code and column agree; the line differs. The test asserts the code only. |
| `retained_formal_members.rs` `signature_sites_and_depth_limits_follow_the_contract`, sessions 6 and 7 | recorded warm, reverse | Depth limits 32 and 40: query `A` fails `E_ALIAS_LIMIT` cold and succeeds warm, after the session has resolved its parts. |

## In-source unit tests (`native/oracle/src`, 74)

None is captured: the library's unit-test binary registers no sources (permitted edit 5 covers `tests/support/mod.rs` and two tests only). This includes the six that call the session entry (`guard_proofs.rs:739`, `retained_candidate.rs:70`, `retained_requirements.rs:83, 97`, `retained_selection/source_uses/scalar.rs:605`, `zip_failures/tests.rs:246`). Their dispositions are those of §3.4, with the module list from `ResolverEngine-Redesign-evidence/surface-and-crates.md` §7.

| Tests | Modules | Disposition (§3.4) |
|---|---|---|
| 40 | `templates::execution::tests` 21, `templates::execution::graph::tests` 4, `packs::tests` 8, `stack::tests` 2, `declarations::files::tests` 5 | Carried with their files |
| 5 | `templates::matching` (recorder tests, `matching.rs:911, 952, 986, 1044, 1089`) | Carried, because the recorder is kept |
| 5 | `application::tests` 4, `resolved_graph::text` 1 | Kept in product files; the 4 in `application.rs` are adjusted at step 5.2 |
| 17 | `templates::rules::tests` 4, `templates::guard_proofs::regional_tests` 3, `templates::uses::tests` 1, `templates::zip_failures::tests` 4, `templates::retained_candidate` 2, `templates::retained_value_eval::tests` 1, `templates::retained_support_composition::exact::tests` 1, `templates::retained_selection::source_uses::scalar::tests` 1 | Re-expressed as cases or kernel tests in the step that ports their subject |
| 4 | `templates::retained_value_operator::tests` | Carried with the operator shim (DR-6) |
| 3 | listed below | Unassigned files |

The 3 tests in unassigned files:

| Test | File | Note from `surface-and-crates.md` §7 |
|---|---|---|
| `support_failure_keeps_the_nested_permission_boundary_and_original_child_error` | `src/templates/retained_support/tests.rs:4` | Its subject, `retained_support.rs`, is in review set (b); the test file is in no review set. |
| `scheduled_requirements_retain_outcomes_and_restore_the_caller_token` | `src/templates/retained_requirements.rs:66` | The file is in no review set. It calls the session entry (`:83, :97`) and reads `route_audit` (`:99`). |
| `value_and_failure_proofs_preserve_both_contexts_without_tainting_fixed_types` | `src/templates/value_uses.rs:110` | The file is in review set (c), not carried. |

Assigning them is left to the step that ports or drops their files; step 0.3 only lists them.

## Not tests

`native/oracle/examples/` holds examples, not tests. They are not captured, and §2.9 keeps `gate0`, `core_parity` and `resolved_graph` unchanged.
