# Resolver application graph v2: consolidated architecture review

Status: read-only review of the saved working tree on 2026-11-03. No source, golden, design document or dependency was changed; this file is the only write. Findings are recommendations; nothing here is acceptance.

## 1. Executive judgement

**Coherent direction requiring bounded structural repairs.** No architectural redesign is necessary.

Basis:

- The intended architecture is present in code and the boundaries hold where it matters: the scheduler (`native/resolver/src/templates`) owns every semantic decision; the native checker (`native/resolver/src/application_report`) drives the scheduler and retains typed facts; the publisher (`native/resolver/src/resolved_graph/build`) consumes those facts and records; the importer (`native/resolver/src/resolved_graph/import.rs`, `import_v2.rs`, `components/*`, `references/*`) links and validates structurally without resolving; Rust views and PyO3 wrappers read one immutable arena. Import never re-resolves. Portable identities are content-derived and coordinate-free (verified by test). The accepted v2 schema (`native/resolver/src/resolved_graph/resolved_graph.taut.py`) expresses the required distinctions without field overloading.
- The implementation is unfinished in the areas the handoff lists (ConceptApplication/occurrence publication, IdentityRole encoding, authored-versus-computed builtin bindings, 0/22 goldens, no wheel) and has four integration defects that cut across component boundaries. Each is bounded (a few hundred lines at most) and none touches the schema or the scheduler's task model:
  1. the publisher asks the checker for facts through a fresh per-declaration `State`, which loses the selection context that the analyze path establishes, so no inherited or shared world can be published today (F1);
  2. the producer still emits bare value references for scalar actuals while the importer enforces the contract's declaration-view rule, so any program with a value argument fails its own round trip (F2);
  3. library roots never set field ownership, so the v2 validator rejects every library graph and blocks golden migration (F3);
  4. lookup outcomes are mapped from diagnostic strings and the "pending" reason is inferred from the context view rather than taken from the typed scheduler outcome (F5).
- The scheduler's performance invariants are intact for resolution (growth gate 10/10 passed in this review). The publisher itself is quadratic in node count because of a full-arena resync after almost every insertion (F6). That is a local repair, not an architectural one.

Confidence: high for the reproduced defects (every one was reproduced by a bounded test run recorded in section 6); moderate for the absence of further defects in the 13.3k-line native checker, which was sampled rather than read in full.

What the evidence does not support: neither "sound because design reviews passed" (the design is sound; this tree does not yet implement it) nor "wrong because of churn" (the ~38k untracked lines are the checker, the composition/role producers, the metadata layer and tests the accepted design required, not a parallel resolver).

## 2. Component responsibilities and actual data flow

| Stage | Component | Owns | Consumes | Notes |
| --- | --- | --- | --- | --- |
| CST | `garns_syntax` `Value`; PyO3 decoder `native/parser/src/application_reports.rs:92-218` | Loaded snapshot decoding (no reparse) | CST JSON | Rejects schema/depth/symbol errors as `E_CST_FORMAT`. |
| Declaration core | `native/resolver/src/declarations` | Symbols, scopes, visibility, formals; implicit extern `key` field (`collect.rs:198-220`, new); synthetic query/structural rows (`synthetic_rows.rs`, new) | CST | The core is now extended during checking (synthetic rows); identities of those symbols are not used for portable IDs (query rows key on CST occurrence paths, `build/query_views.rs:24-50`). |
| Scheduler | `native/resolver/src/templates` (`Session`) | Resolution, binding, selection, composition and inheritance lookup (`retained_selection/source_composition/*`, new), member selection with owner retention (`Term::ContextualField`, `Term::IdentityRole`, `source_roles.rs`, new), namespace status (`source_namespaces.rs`), Surface, occurrence frames (`report_events.rs`, new), condition observations (`definition_condition.rs`, new), publication lookups (`source_task.rs:239-270`, `1358-1421`) | Core | All publisher lookups go through `Source::Publication`, the same `source_composition::lookup` producer that member resolution uses. No graph-side name resolution exists except the legacy field fallback in `components/lookup.rs:168-180` for types without a namespace view. |
| Checker | `native/resolver/src/application_report` (`State`, `CheckedFacts`) | Declaration checking, diagnostics, obligations, report JSON; typed facts for callables, fields, types, relations, resources, concepts, requirements, attachments, query rows | Scheduler | Drives the scheduler; does not re-resolve. `check_for_publication` (`application_report.rs:443-475`) builds a fresh `State` per request. Report `describe()` (`observations.rs:213-286`) serializes terms; it does not reinterpret them. |
| Publisher | `native/resolver/src/resolved_graph/build.rs`, `build/application_v2.rs` (+ `member_views.rs`, `relation_namespaces.rs`, `surface_views.rs`), `build/expressions.rs`, `type_views.rs`, `relation_views.rs`, `interface_views.rs`, `query_views.rs`, `declaration_facets.rs`, `expression_prune.rs`, `occurrences.rs` | Node/expression/syntax arenas; component views, edges, lexical snapshots, lookup rows, contextual facades, Surface projections; world inventory | `CheckedFacts`, scheduler observers | Owner, referent, role owner and semantic links are assigned here from scheduler terms, never guessed, with the exceptions in F5 and F14. |
| Immutable data | `resolved_graph/mod.rs` (`Data`, `ResolvedGraph`, `Declaration`), `components.rs` (`Metadata`), `expression.rs`, `type_views.rs`, `literals.rs` | Read-only views; metadata lookup (`components/lookup.rs`) | arena | `Declaration::identity` maps occurrence/constant views to canonical identity (`mod.rs:426-438`). |
| Writer | `text.rs`, `text_v2.rs`, `json_profile.rs` | Content-hashed portable IDs (`text.rs:575-674`), JSON v2 projection over Taut-generated records, writer-side validation (`text_v2.rs:19`) | `Data` | One format, version 2 only (`json_profile.rs:752-757`). |
| Importer | `import.rs`, `import_v2.rs`, `components/{validation,relationships,projections,lookup_validation,locals,inventory}.rs`, `references/*`, `type_views::validate_facet` | Linking by ID, category checks, closure checks over all records including unused ones | records | Rejects version != 2 before linking (`import.rs:16-21`). Validates structure; never evaluates. |
| Bindings | `native/parser/src/resolved_graph.rs` (graph views), `application_reports.rs` (check/analyze JSON) | Python wrappers; `find` maps `LookupError` to `LookupError`/`NotImplementedError` with `code` | views | `RESOLVED_GRAPH_API_VERSION` 2, `NATIVE_REPORT_API_VERSION` 1. |
| Python | `garns/resolved_graph/native.py` (registers native classes with `api` ABCs), `garns/native_services.py` (snapshot handoff to native check/analyze, no fallback), `garns/validator.py`, `garns/analyzer.py`, `garns/resolved_graph/__init__.py` | Production entry points | bindings | Production still uses the Python frontend: `validator.py:812-814`, `analyzer.py:14-18`, `resolved_graph/__init__.py:24-25` (`adapter.from_documents`). No silent fallback exists; the switch simply has not happened. |

Who decides what:

- Name/member/visibility/ambiguity/pending: scheduler (`source_composition/lookup.rs:16-250`, `source_task.rs:1573-1655`).
- Field role owner and canonical referent: scheduler (`Term::ContextualField` from member selection, `member_selections.rs:85-90`); checker retains `own_fields`/`selectable_fields`/`forwarded_fields` by re-requesting member resolution per field name (`resource_fields.rs:18-89`); publisher pairs them (`member_views.rs:6-78`).
- Namespace completeness: scheduler `namespace_status` (`source_namespaces.rs:35-44`) from retained composition dependencies; publisher copies it (`application_v2.rs:408-412`) and propagates through base edges (`application_v2.rs:122-138`).
- Surface eligibility: scheduler symbol visibility and edge eligibility (`member_selections.rs:66-83`); publisher snapshots candidates (`surface_views.rs:76-219`).
- Expression types, references, literal payloads: checker facts (`application_report/expressions.rs` `ExpressionFact`), published 1:1 (`build/expressions.rs:216-459`), with literal payloads parsed from the admitted token (`build/expressions.rs:460-496`).
- Identity: writer (`text.rs:575-674`) from semantic context, never from coordinates or traversal order.

## 3. Ranked findings

Classification key: **D** architectural-boundary defect, **B** implementation bug, **S** explicit unfinished scaffolding, **R** unproven risk, **X** expectation drift or decision needed.

### F1 (B, blocks inherited and shared worlds). The publisher drives the checker with a fresh `State` per declaration and loses selection context

- Where: `native/resolver/src/resolved_graph/build/application_v2.rs:49` requests `checked_publication_facts(symbol, environment)` for the selected world before any composition is validated; `build/type_views.rs:100-118` calls `application_report::check_for_publication` (`application_report.rs:443-475`), which constructs `State::new` with empty `composition_validated` and `requirements_validated` sets and calls `state.check`.
- Invariant violated: the checker's supported-form gates assume the analyze driver. `application_report/checking.rs:119-129` records `E_NATIVE_REPORT_UNSUPPORTED` for any `base_spec` unless the key is in `composition_validated`; `checking.rs:172-189` rejects `shared_inherit` clauses unless validated or deferred. The analyze path sets those sets only in `selected.rs:172-187` (`check_selected_component`) after `composition_scheduled`. The publisher validates composition itself later (`application_v2.rs:403-407`) but the checker never learns it.
- Counterexample: `world Child inherits Base {} create Child as child build mainBuild {world child}` and `world App {public shared inherit provider}` both fail publication with `E_NATIVE_REPORT_UNSUPPORTED`.
- Reproduced: `application_components_v2` 1 passed, 7 failed, all with "unselected inheritance ... not yet supported" or "native report does not check module clause shared_inherit"; `component_import::pending_creation_descriptors_require_the_uncreated_definition_context` fails at publication with the same message. The handoff's "Native components: 40 passed" refers to `scheduler_components`, not this suite.
- Impact: none of the contract's named-base, provider-ambiguity, diamond or pending-Surface probes can be exercised through the graph route; the metadata layer's own unit tests pass only on hand-built fixtures.
- Smallest correction: publish component facts through the same entry the analyze path uses. Add `check_for_publication_component(session, term)` that runs `check_selected_component(term)` (which performs `composition_scheduled` and fills the validated sets) and returns `CheckedFacts`; call it from `application_v2.rs:49` with the world term. Preferably keep one `State` per selection and serve all later `(symbol, environment)` fact requests from it, which also removes the duplicated checking and duplicated diagnostics that a fresh `State` per request produces.
- Closure: `application_components_v2` 8/8 and `component_import` 24/24; add one source-to-live-to-import test with `inherits ... as base` plus `shared inherit`.

### F2 (D, blocks round trip for any value-bound program). Producer and importer disagree on scalar actuals

- Where: writer `text.rs:144-148` (`target_ref`) and `text.rs:292-304` emit `Target::Value` actuals as references to value nodes; producer binding paths `application_v2.rs:341-392` (`v2_bindings`, `v2_binding_target`: `Term::Constant` -> `publish_term` -> `Target::Value`), `build.rs:782-786, 816-818` (`contextual`), `build/application.rs:153-193` (`component_node`). Importer `import.rs:1301-1317` (`import_target`) rejects a value reference in an actual slot ("scalar actual must reference its value declaration"); `import_v2.rs:516-626` expects `<constant>` declarations there.
- Invariant: the contract's "Scalar actuals in Declaration.arguments/bindings must be actual declaration views, not a bare typed Value" is implemented on the import side only.
- Counterexample: `world App[value N:Integer] {...} create App[1] as app` publishes, `to_json` succeeds, `from_json` fails with `E_GRAPH_FORMAT`.
- Reproduced: `application_checked_views::checked_condition_name_retains_the_actual_bound_constant_declaration`, `...constant_reference_public_identity_is_value_semantic_and_origins_are_occurrences`, `resolved_graph::specialization_formals_with_the_same_path_keep_distinct_identity`.
- Impact: every generic world with a value argument is unpublishable as a round-trippable document; the importer's constant-descriptor validation cannot be exercised against real output.
- Smallest correction: in `v2_binding_target`, `contextual` and `component_node`, map `Term::Constant` to the already interned scalar facade declaration (`application_v2.rs:955-979`, kind `value`, `View::Constant`) and return `Target::Declaration(facade)`. `Declaration::identity` (`mod.rs:426-438`) already yields value identity for that view and `components/relationships.rs:349-366` already dereferences scalar facades, so no importer change is needed. Decide and record whether `ArgumentView::value()` remains a convenience over `constant_value`.
- Closure: the three tests above plus a Python view assertion that a binding actual is a `Declaration` of kind `value` with `constant_value`.

### F3 (B, blocks library roots and golden migration). Library-root fields have no owner under the v2 validator

- Where: `build.rs:433-488` (`record`) and `build.rs:833-885` (`field`) insert nodes with `Context::default()`; `finish` (`build.rs:274-339`) runs `v2_sync`, so `owners[field]` is `None`. `components/validation.rs:269-296` requires `owners[child] == Some(owner)` for every field of a canonical `View::Type` node; this validator runs on every write (`text_v2.rs:19`) and import (`import.rs:710`).
- Counterexample: any `resolve_documents` library root with a record field.
- Reproduced: `resolved_graph` 8 passed, 10 failed, including `source_graph_round_trips_through_taut_records_and_json_without_resolution`, `declaration_hash_ids_survive_unrelated_declarations_and_line_changes`, `python_generated_records_write_a_fixture_that_rust_loads`, all with "invalid field/runtime parameter ownership"; `template_goldens` 0/1.
- Impact: the 22 goldens cannot be migrated until library publication passes the v2 validator; the contract explicitly keeps library/scalar roots on the same representation without inventing a world.
- Smallest correction: give library record fields `identity_owner: Some(record)` as `owned_record_at` does (`build/application.rs:108-113`), then `v2_sync`. Do not relax the validator.
- Closure: `resolved_graph` 18/18 (after F13 decisions), then regenerate the 22 goldens as version 2 and freeze them.

### F4 (S, explicit). ConceptApplication expressions and occurrence declarations are not produced

- Where: `build/expressions.rs:262-427` maps facts to Name, Call, Literal, ValidationInput and Structural only; a fact with `view_role == ConceptApplication` and a reference falls into the Name branch (`expressions.rs:345-372, 420-422`) and is published as a Name to the Concept declaration. `build/occurrences.rs:16-49` returns `E_GRAPH_UNSUPPORTED` for any nonempty argument or binding pack and has no callers. No producer sets `semantic_reference` (only `references/tests.rs` does); the importer and validators for it exist and pass (`components/projections.rs:37-51`, `references.rs:61-67`, `import_v2.rs:41-46`, 8 reference unit tests).
- Reproduced: `application_checked_views::concept_application_exposes_actual_bound_declarations_including_defaults` (0 applications found) and `...concept_argument_values_share_identity_while_application_occurrences_stay_distinct`.
- Impact: the settled semantic-reference contract has its consumer side and its scheduler evidence (`templates/report_events.rs:569-733`, four provenance proofs) but no producer; `.concept.arguments` per-use observations are unavailable.
- Smallest correction: implement the producer as specified: canonical Concept node keyed by `published_application`, occurrence declaration records with `semantic_reference`, argument records from `source_application_argument_in_context` and `source_application_binding_in_context`, and `ExpressionDetails::ConceptApplication { concept: occurrence, arguments: occurrence refs }`. Delete the uncalled `publish_application_occurrences` or make it the entry point.
- Closure: the two tests above, the nested `Box` probe from the contract, and `checked_facet_import` fixtures regenerated from real output.

### F5 (D). Lookup outcomes are derived from diagnostic strings and the pending reason is inferred from the context view

- Where: `application_v2.rs:1097-1127`: a scheduler success whose target the publisher cannot represent becomes `unavailable` with `unavailable_reason` chosen from `views[view].member_lookup_status` (lines 1104, 1120, 1173). `application_v2.rs:1159-1175`: failure codes are mapped with `matches!(code, "E_VISIBILITY" | "E_PRIVATE" | "E_PROTECTED")`, `== "E_MEMBER" || == "E_NAME"`, `code.contains("AMBIGU")`, else `unavailable` with the inferred reason.
- Invariant violated: the contract requires that `pending` come from a typed same-session fact, "not inferred from an unbound formal, empty members or an arbitrary diagnostic". The scheduler has the typed outcome: a pending remainder is an `Ok(Term::Member)` carrying `frame.pending` (`source_composition/lookup.rs:204-227`), a private hit is `E_VISIBILITY` with `hidden` evidence (`lookup.rs:228-247`), ambiguity comes from `choose` (`lookup.rs:346-360`); `lookup_for_publication` (`source_task.rs:239-270`, `1358-1421`) flattens all of this into `PublicationLookup { source, target }` or a `Diagnostic`.
- Counterexample: for an unknown name in a pending universe the scheduler returns `Ok(Term::Member)`; `v2_target` fails with "lookup target is not a declaration" (`application_v2.rs:1001-1003`); the row is labelled `pending` only because the view's own status is pending. The same path labels a genuine publisher coverage gap `pending` on a pending view, and labels a real pending remainder `unsupported` on a view whose own status is complete, which `lookup.rs:105-127` allows when the only pending dependency is a protected edge visible under protected access.
- Impact: `E_GRAPH_PENDING` versus `E_GRAPH_UNSUPPORTED` reaching Python consumers (`components/lookup.rs:102-111`) is not trustworthy; the importer validates payload shape, not the reason's provenance, so a wrong reason survives round trips.
- Smallest correction: make `PublicationLookup` an enum produced in `source_task::publication`: `Found { source, target }`, `Pending { dependencies }`, `Absent`, `Inaccessible { hidden }`, `Ambiguous { candidates }`, `Unsupported { code }`; map it 1:1 in `v2_lookups` and reserve `unsupported` for publisher coverage gaps only. Remove the string matching.
- Closure: a test with a complete context view over a protected pending dependency and a coverage-gap target on a pending view, asserting both reasons.

### F6 (B, performance invariant). The publisher is quadratic in arena size

- Where: `application_v2.rs:148-187` (`v2_sync`) resizes and rescans every node; it is called at 12 sites including once per member symbol (`application_v2.rs:885`), per view (`486`), per contextual facade (`member_views.rs:68`), per projection (`surface_views.rs:71`), per scalar facade (`application_v2.rs:977`). Linear scans of `v2_state.contexts` per call at `application_v2.rs:510-516`, `709-718`, `1010-1025`. `surface_views.rs:92-101` rebuilds a map over all declarations per projection. `build/expressions.rs:187-192` filters all `facts.expressions` per published root.
- Invariant violated: RustResolver plan R1 ("no linear scan of a growing collection; every search uses hash sets or hash maps"). The scheduler growth gate does not exercise publication.
- Evidence: static; no publisher growth test exists.
- Impact: O(N^2) publication for large worlds, with N the number of published declarations; this will dominate once the Python consumers switch.
- Smallest correction: make `v2_sync` incremental over the appended node range (owners and declaration views are append-only apart from the explicit overrides at `application_v2.rs:178-186`, which can be applied once in `finish`); index `contexts` by `(symbol, environment)`; build `source_symbols` once per publication; index annotations per `(owner, environment)`.
- Closure: a publisher growth test modelled on `tests/scheduler_growth.rs` using the existing `Work` counters (`mod.rs:180-186`).

### F7 (X, decision needed). Surface projection status versus a pending underlying namespace

- Where: producer `surface_views.rs:102-129, 212-216` marks a projection pending only when an eligible (public) pending dependency exists on the chain; the underlying view can be pending through a private shared dependency (`application_v2.rs:408-412`, propagation `122-138`). Importer `components/projections.rs:107-108` rejects only "underlying complete, projection not complete". Test `tests/component_import.rs:1491-1526` expects rejection when the projection is marked complete over a pending underlying (corruption 5, the only corruption in that loop without a matching validator rule; corruptions 0-4 hit `projections.rs:101-117, 137-141, 160-183` and `validation.rs:109`).
- Reproduced: `component_import::projection_partition_and_status_cannot_hide_missing_known_rows` fails (`unwrap_err` on an accepted document).
- Impact: this is the handoff's "importer/producer disagreement". It is a one-rule decision, not a design problem: either "projection status equals underlying status" (importer can verify it; producer drops the eligibility filter) or "projection pending iff an eligible dependency is pending" (importer cannot verify eligibility and the test must change).
- Smallest correction: adopt "projection status equals underlying status" in `surface_views.rs:212` and `projections.rs:107`; record the rule in the contract's Surface section.
- Closure: the test above and a live case `Left[component C]{public shared inherit C}` versus a private shared dependency.

### F8 (R). Use-provenance links are only guarded against self edges

- Where: `templates/uses.rs:449-477` (`record_base`) skips `argument == base` and otherwise records `decorated_base[argument] = base` when payloads match; `uses.rs:487-492` (`undecorated`) walks the chain without a bound; `report_events.rs:188-200, 271-282` bound their walks by `max_depth`.
- Risk: a two-cycle `record_base(x, y)` then `record_base(y, x)` is possible wherever a decorated use can alias an existing ID (`decorate_argument` returns the input for closed evidence and memoizes otherwise, `uses.rs:400-406`; recording sites: `source_uses.rs` member paths, `source_roles.rs:143, 257, 273, 349, 434`). The earlier hang was fixed by the self-edge guard alone; the acyclicity invariant is not asserted.
- Smallest correction: bound `undecorated` by `max_depth` (internal error on overflow), refuse a `record_base` whose `base` chain reaches `argument`, and add a unit test that attempts the two-cycle.

### F9 (X, resolver semantics by token comparison). Requirement and identity-clause admission compare source tokens

- Where: `templates/admission.rs:184-211` (`structural_requirement_complete`) now returns true when the token sequence after `requires` in the provided declaration equals the required one; previously the case failed with `E_CONSTANT_UNSUPPORTED`. `templates/retained_selection/source_contract.rs:412-426` (`identity_contract_matches`) compares identity-clause tokens for Target overrides.
- Why it matters: token equality is neither necessary nor sufficient for semantic equivalence (equal spellings under different bindings; equivalent conditions spelled differently). These are admission decisions in the scheduler, not serialization, and they widen what the resolver accepts.
- Classification: ad hoc adaptation. Not a graph defect, but it needs either a recorded language-contract decision ("member requirement clauses compare by normalized syntax") or a revert to the explicit unsupported outcome.
- Closure: tests with `requires evaluate(T.ok)` under two different `T` bindings (must not be accepted by spelling) and with equivalent reordered conditions.

### F10 (S, explicit). IdentityRole has no graph encoding; authored versus computed builtin bindings are not distinguished

- Where: `Term::IdentityRole` (`templates/model.rs`) reaches `v2_target` with no arm and fails as "lookup target is not a declaration" (`application_v2.rs:1001-1003`); `Kind::RoleConstraint` was added (`declarations/kinds.rs`) but no publisher or importer path uses it. Builtin applications are published as `contextual()` "application" nodes keyed by binder environment (`build.rs:757-831`, `application_v2.rs:914-953`); the report distinguishes authored bindings via source events (`observations.rs:94-173`) but the graph does not.
- Impact: any callable or field whose checked type is a role constraint is unpublishable; the IdentityRole acceptance matrix in the contract cannot be run.
- Smallest correction: represent the role constraint as a declaration record of kind `role_constraint` whose single binding is the owner reference (existing `BindingRecord`), published from the retained `IdentityRole` term; for builtin bindings, publish the actual binder-formed arguments (already available through `source_application_frame`) and let identity keys include them. Both are wire-neutral.

### F11 (S, contract gap). Pending roots and generic dependencies are never published

- Where: `text.rs:534, 550` always write `generic_dependencies: []` and root states complete or failed; `mod.rs:350-361` has no pending state; `import.rs:1082` rejects `ResultState::Pending`; the schema's `PendingRecord`, `GenericDependencyRecord`, `SymbolicInputRecord`, `CauseRecord` are unused.
- Impact: the outcome "pending results survive JSON round trips" holds only at namespace and lookup level. The analyze report carries `dependent_obligations`, so consumers are not misled, but the intended-outcome statement and the schema are wider than the implementation.
- Smallest correction: either narrow the stated outcome to namespace-level pending, or publish the retained obligations as the existing records. Decide before cutover; do not leave unused records in the accepted schema without a note.

### F12 (B, integrity). The live construction path skips most validators

- Where: `application_v2.rs:94` runs `metadata.validate` only. `references::validate`, `validate_contextual_fields`, `validate_expression_locals`, `validate_field_expressions` and `type_views::validate_facet` run only on write (`text.rs:53`, `text_v2.rs:19`) and import (`import.rs:706-713, 1161-1173`).
- Impact: a live graph handed to Python (`native.py:124-141` -> PyO3 `resolve_application_documents`) can expose relationships that its own export would reject; the tests catch this only because they always round trip.
- Smallest correction: run the full validator set at the end of `finish` for application graphs (all are linear) or make `to_records` validation part of publication.

### F13 (X). Library-root tests now pass where rejection was asserted

- Where: `resolved_graph::unsupported_shapes_fail_instead_of_publishing_missing_semantics` (`tests/resolved_graph.rs:133`) and `scalar_alias_roots_preserve_targets_and_reject_unpublished_results` (`tests/resolved_graph.rs:488`) fail with `unwrap_err` on an accepted graph: the v2 publisher admits shapes the old slice refused (builtin applications with bindings via `build.rs:782-786`, `application_v2.rs:914-953`).
- Impact: each widened shape is either a legitimate coverage gain needing a recorded decision and updated expectation, or an accidental bypass of an explicit unsupported gate. Not individually reproduced beyond the test outcome.
- Smallest correction: list the shapes those two tests feed, decide per shape, update expectations with the decision noted.

### F14 (B, minor). Lexical creation resolution errors are swallowed into descriptors

- Where: `application_v2.rs:760-773`: `Err(_) if !body` converts any resolution diagnostic for a lexical `Instance` into a `lexical_descriptor`, later published as an `unavailable(unsupported)` lookup row (`application_v2.rs:1138-1149`).
- Impact: a real semantic error in a captured creation is hidden from graph consumers; the checker would report it, so this is a graph-only inconsistency.
- Smallest correction: degrade only `E_SCHEDULER_UNSUPPORTED` and pending outcomes; propagate other diagnostics.

### F15 (positive observations, no action)

- Identity and sharing: declaration IDs derive from kind, file, path, context role, header tokens, owner, arguments, bindings, anchor and reference links (`text.rs:575-594`); syntax IDs from body/facet/child ordinals (`text.rs:154-179`); expression IDs from owner and syntax; `checked_constant_occurrences_are_distinct_and_ignore_source_coordinate_shifts` passes. Contextual facades keep their own identity while delegating metadata (verified at import by `references.rs:47-60`); `Declaration::identity` folds constant views to value identity. Owner, alias/carrier, owned-edge and reference-link cycles are rejected (`components/relationships.rs:151-220`, `projections.rs:26-33`); writer identity contexts detect cycles (`text.rs:603-608`).
- Context copies are per facade, bounded, and checked for equality at import (`member_views.rs:55-63`, `surface_views.rs:43-50`, `references.rs:47-60`); shared binding tables are not duplicated per field (`mod.rs:279-308`).
- Report generation consumes retained records (`observations.rs:291-353`) and source events; it does not re-resolve.
- The scheduler changes beyond serialization are the producer hooks the accepted design demanded (owner-retaining member terms, composition lookup, namespace status, occurrence frames, condition observations, publication lookups, module-formal projection `binding.rs:126-141`), plus the two token-comparison adaptations in F9 and the effect-mode alias cache (`source_alias.rs` diff). The retained-selection task model, memoization keys and the growth gate are intact (10/10, 6.19 s).

## 4. Disposition table

| Area | Disposition | Reason |
| --- | --- | --- |
| v2 Taut schema and generated Rust/Python records | KEEP | Expresses relation, contextual pair, semantic reference, projection, status and absent outcome without overloading; single version. |
| `components::Metadata` model, domain, inventory, lookup and validators | KEEP | Metadata-only; 41 unit tests pass; closure and corruption rules match the contract. |
| Importer (`import.rs`, `import_v2.rs`, `references/*`, `validate_facet`) | KEEP | Structural, strict over unused records, no resolution. One rule change under F7. |
| Writer and identity scheme (`text.rs`, `text_v2.rs`, `json_profile.rs`) | KEEP | Coordinate-free, collision-suffixed, round-trip validated. |
| Scheduler producer hooks (contextual/role terms, composition lookup, namespace status, report events, publication lookups, module projection) | KEEP | Necessary for the contract; tested (`scheduler_composition` 15/15, provenance proofs). |
| Native checker as fact producer (`application_report`) | KEEP (entry REPAIR) | Right owner of checking; its publication entry must carry selection context (F1). |
| Publisher: checker driving contract | REPAIR (F1) | One `State` per selection via `check_selected_component`. |
| Publisher: scalar actuals | REPAIR (F2) | Emit scalar facade declarations in actual slots. |
| Publisher: library roots | REPAIR (F3) | Set field ownership. |
| Publisher: lookup outcome mapping | REPAIR (F5) | Typed outcome enum from the scheduler. |
| Publisher: `v2_sync` and linear scans | REPAIR (F6) | Incremental sync and indexes. |
| Publisher: live validation | REPAIR (F12) | Run full validators in `finish`. |
| Publisher: lexical error swallowing | REPAIR (F14) | Degrade only unsupported/pending. |
| Surface status rule | REPAIR after decision (F7) | One rule in producer, importer and test. |
| ConceptApplication and occurrence producer | REPAIR (F4, unfinished) | Implement to the settled contract; delete dead stub. |
| IdentityRole encoding; authored/computed bindings | REPAIR (F10, unfinished) | Wire-neutral additions. |
| Pending roots and generic dependency records | REPAIR or narrow (F11) | Decide before cutover. |
| Token-comparison admissions (`structural_requirement_complete`, `identity_contract_matches`) | REVERT unless a contract decision is recorded (F9) | Semantic widening by spelling. |
| Widened library shapes versus old expectations | REVERT or record (F13) | Per-shape decision. |
| Use-provenance acyclicity | UNPROVEN (F8) | Add bound and test. |
| Publisher growth | UNPROVEN (F6) | No gate exists. |
| Native checker coverage parity with the Python frontend | UNPROVEN | 13.3k lines sampled; `tests/test_native_consumer_parity.py` and the schema acceptance test cannot run without a wheel. |
| Python production cutover | UNPROVEN | Entry points still route to the Python frontend; no fallback exists, only no switch. |
| Any component | REDESIGN | None. |

## 5. Minimum evidence before the production switch

1. A rebuilt ABI3 wheel from this source installed in `.venv` (today `_garns_native` is not importable there at all; see section 6), then `tests/test_native_schema_acceptance.py` positive and negative cases passing with the Python frontend import blocked, as that test already does.
2. Rust: `application_checked_views` 20/20, `application_components_v2` 8/8, `component_import` 24/24, `checked_facet_import` green, `resolved_graph` 18/18, `resolved_graph_v2_profile` 10/10 (passes now), `scheduler_composition` 15/15 (passes now), `scheduler_growth` 10/10 (passes now).
3. The 22 goldens regenerated to version 2 after F3, with a reviewed diff of their semantic assertions (root outcomes, sharing and identity equalities, ordering) rather than byte comparison, then frozen.
4. One source-to-live-to-import suite covering the contract's probe table: cross-owner `Data[Text]` fixture, rowless extern key, `Data` versus `Data.Surface`, `Left`/`Left.Surface` pending universe, distinct providers with equal actuals, same-provider diamond, named base plus alias, nested `Box` Concept occurrences, two IdentityRole owners over one row. Each case asserts identities on both the live and the imported graph.
5. A publisher growth gate (F6) and the F5 reason tests.
6. Python consumer parity with `validator.py`, `analyzer.py` and `resolved_graph.from_documents` switched to `native_services` and `resolve_application_documents`, with `garns.frontend` imports blocked.

Another redesign is not necessary. The schema, the metadata model, the importer and the scheduler hooks are the accepted design. What remains is finishing two producers (F4, F10), four bounded cross-boundary repairs (F1, F2, F3, F5), one performance repair (F6), two one-line rule decisions (F7, F11), and two decisions about resolver widening (F9, F13).

## 6. Inspection record

### Tree state

- GARNS repository: `/Volumes/projects/limbo/garns-wz-resolver-unification/garns`, branch `codex/resolver-unification`, HEAD `c9255ad5e2ee0a01e610a49c9dee29b932d5c471`. Workspace root HEAD `a5dd5e21a836174c03c293e3771728e8378519cd`, same branch, clean.
- Baseline `c340bfc7f0d11026401b8ac0f0e48559b99a5f5d` is an ancestor of HEAD. The 12 commits between them change only dev-docs, the schema draft note and codegen tooling (37 files, +2927/-26; no Rust or Python source).
- Working tree: 62 modified tracked files (+7565/-1362) and 145 untracked files. Untracked Rust/Python: about 38.4k lines (native checker 13.3k, scheduler modules 5.0k, graph modules 9.6k, tests 11.8k). All implementation under review is uncommitted.
- Goldens: 22 `*.resolved.garns.json` files (20 template fixtures, `shared_type`, `application`); the two inspected carry `"version": 1`.
- Installed Taut: `taut-proto` 0.11.1 in `.venv` (python3.14). `_garns_native` is not importable from `.venv`; no native wheel is installed there, so neither the stale wheel nor a fresh one was used for any claim.

### Files inspected (read in full unless noted)

Design: `Resolver-Application-Phase3.md`, `Resolver-Application-NamespaceReferenceTransport-DRAFT.md`, its OperatorDecision and ReviewVerdict, `Resolver-Scheduler-Phase2-ReviewVerdict.md` (head), `RustResolver-ImplementationPlan-DRAFT.md` (invariant sections), `Resolver-Application-GraphV2-Implementation.md`, `Resolver-Application-TypedView-EnumHints-FINDING.md`, `Resolver-Application-ArchitectureReview-PROMPT.md` (head).

Graph: `resolved_graph.taut.py`, `mod.rs`, `build.rs`, `build/application.rs`, `build/application_v2.rs`, `build/application_v2/{member_views,relation_namespaces,surface_views}.rs`, `build/{expressions,type_views,relation_views,query_views,interface_views,declaration_facets,expression_prune,occurrences}.rs`, `components.rs`, `components/{domain,lookup,lookup_validation,validation,relationships,projections,inventory,locals}.rs`, `references.rs`, `references/{comparison,declaration_facets,expressions,formal_contexts}.rs`, `import.rs`, `import_v2.rs`, `json_profile.rs`, `text.rs`, `text_v2.rs`, `expression.rs`, `type_views.rs`.

Scheduler: full `git diff HEAD` of `templates/` (3926 lines) and `declarations/`; untracked `report_events.rs`, `source_namespaces.rs`, `member_selections.rs`, `retained_selection/source_composition.rs`, `source_composition/{lookup,edges}.rs`, `retained_selection/source_roles.rs`, `retained_selection/definition_condition.rs`, `declarations/synthetic_rows.rs`, `uses.rs` (record_base, undecorated, decorate_argument).

Checker (sampled): `application_report.rs`, `application_report/{checking,observations,selected}.rs`, `resource_checks.rs` (lines 1-260 and fact structs), `resource_checks/{relations,resource_fields}.rs`, `expressions.rs` (struct and role sites only).

Bindings and Python: `git diff HEAD` of `native/parser/src/`, `native/parser/src/application_reports.rs`, `garns/native_services.py`, diffs of `garns/analyzer.py`, `garns/validator.py`, `garns/frontend/__init__.py`, `garns/resolved_graph/native.py`, `garns/resolved_graph/records.py` (partial), `generated/api.py` (partial); `garns/resolved_graph/__init__.py` and `adapter.py` entry points by grep.

Tests: `tests/application_checked_views.rs`, `tests/test_native_schema_acceptance.py`, `tests/component_import.rs` (helper and two failing tests), test-name inventories of `application_components_v2.rs`, `component_import.rs`, `checked_facet_import.rs`, `scheduler_components.rs` (diff), Python native test modules.

Not read: `application_report/{usage,naming,generic,callable_checks,concept_checks,field_checks,record_checks,representation_checks,events,attachments,condition_observations,definitions}` and most of `resource_checks/*`; `templates/retained_selection/source_roles/{selection,admission}.rs`, `source_composition/{contracts,lexical,storage,validate,collection_contract}.rs`, `source_contract/{constructors,nominal}.rs`, `source_uses/{constructors,structural,type_reference}.rs`, `source_attachments.rs`; `components/tests/*`, `references/tests.rs`; generated `api.rs`; `garns/renamers/native.py`; `literals.rs`.

### Checks run (bounded, nothing installed, nothing regenerated)

All Rust runs: `cargo test -p garns_resolver --test <name>` from `native/`, incremental debug build, wall clock from `/usr/bin/time -p`, 2026-11-03 14:58:11 to 14:59:04 local (53 s total).

| Suite | Result | Wall (s) |
| --- | --- | --- |
| `application_checked_views` | 16 passed, 4 failed (F2 x2, F4 x2) | 11.05 (includes compilation) |
| `resolved_graph` | 8 passed, 10 failed (F3 x7, F2 x1, F13 x2) | 5.12 |
| `template_goldens` | 0 passed, 1 failed (v1 goldens) | 2.43 |
| `resolved_graph_v2_profile` | 10 passed | 2.87 |
| `application_components_v2` | 1 passed, 7 failed (F1) | 3.35 |
| `component_import` | 22 passed, 2 failed (F1, F7) | 3.36 |
| `scheduler_composition` | 15 passed | 5.61 |
| `scheduler_growth` | 10 passed (6.19 s test time) | 8.39 |
| `--lib resolved_graph` (components, references, literals unit tests) | 41 passed, 106 filtered | 10.25 |

The build emitted 19 compiler warnings, mostly dead code in `application_report` (for example `usage_callback`), consistent with unfinished report coverage.

Python: one import probe in `.venv` (`_garns_native` absent; `taut` 0.11.1 present). No Python test was run because no extension is installed and building one is outside this review's write boundary.

Git: `rev-parse`, `log`, `status`, `diff --stat`, `merge-base`, `diff HEAD` on the listed paths only.

Handoff numbers versus this run: the handoff's "checked source views 13 passed, 7 failed" is now 16/4; "native components 40 passed" refers to `scheduler_components` (not rerun); "composition 15 passed" and "original-bound growth 10 passed" reproduced. The golden count (0/22 migrated) reproduced.

### Model and reasoning

Session metadata names the model `claude-fable-5-1`. The configured reasoning-effort setting is not exposed to this session and is unverified.
