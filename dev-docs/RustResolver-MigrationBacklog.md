# Rust resolver migration backlog (D-31)

Date: 1 November 2026. Status: **authoritative backlog for D-31 / ARCH-1 to ARCH-6.** Each item is unfinished migration until it closes; no item authorizes a permanent fallback. Sizes are estimates from file sizes, not measurements. Steps follow the user's planning rule: phases are milestones, steps aim at under 500 LOC, and the order is foundational first and parallel-friendly.

## Scheduler migration accepted — 3 November 2026

The operator's phase two implements the normal Rust scheduler entry and retires the recursive plain/use evaluator, route switches and duplicate caches. The historical review stopped on insufficient canonical zip evidence after closing depth and sibling recovery. A separately authorized design and implementation now preserve complete length/Shape constraints and separate mandatory failures through shared aliases. Both final reviewers report GO with zero open findings at GARNS `23c5bc19`. See [phase two](Resolver-Scheduler-Phase2.md) and [follow-up acceptance](Resolver-ZipFailure-Implementation-ReviewVerdict.md).

Verification is explicitly incremental: 54 final-source affected tests pass; the broad representation checkpoint completed with 517 unique passes, one declaration timing failure and one existing ignore, followed by a passing isolated rerun of the unchanged clock test. The only final production delta was failed-index required-check retention, verified by current-source tests and both reviewers. The original 503-test and ABI3-wheel checks remain historical evidence, not newly rerun claims. No graph goldens were regenerated.

This dated record supersedes older statements below about live legacy routes and exclusions. The old stopped review is preserved as history, not rewritten. Phase-three Python application/CLI integration, release and formal acceptance rows beyond this implementation boundary remain separate.

## Zip-failure design reviewed — 3 November 2026

The operator authorized a new design-only review after the implementation stop.
Consistency and Safety both reported GO with zero findings on the retained
length/shape-constraint design. See [design acceptance](Resolver-ZipFailure-Design-ReviewVerdict.md).
That design-only checkpoint did not itself authorize source changes. The operator subsequently supplied implementation authority; the accepted follow-up now closes the failure-evidence finding and preserves the original regression as a passing hard-error test. The historical design verdict remains unchanged. No push or release is included.

## Current outcome-one coverage disposition — 2 November 2026

The finite scheduler closeout is implemented: the four held semantic obligations,
family-result/default cases and recursive formed-family forwarding now have
active strict scheduler tests. See [coverage evidence and remaining work](RustResolver-Outcome1-Coverage-Closeout.md).
The requested independent review is complete. Its three coverage findings have
bounded, affected-reviewed corrections on the resolver-unification lane; see
[repair evidence](ResolverUnification-Review-Repairs.md). Formal acceptance and
ARCH rows are unchanged. Outcome two (production migration and
retirement) and outcome three (graph/application integration) remain open. The
historical inventory below is retained as migration history, not current evidence
that the strict scheduler entry falls back.

## Graph-first sequencing direction — 2 November 2026

The operator challenged postponing production graph output while testing a
separate result projection. The remaining delivery sequence is therefore
reframed around the production graph API. Keep the reviewed variadic/scheduler
work; do not replace the execution model or discard focused term tests.

1. Define the public Rust graph/result boundary and produce a first real graph
   from representative parsed programs. Acceptance observes that production API
   and its text writer; a test-only graph or serializer-side resolution is not
   sufficient. Include the operator-requested serializer/deserializer step:
   export that graph, import it into the same Rust-owned read-only graph API,
   and verify round-trip semantics, identity sharing and cycles. Start with the
   first supported vertical slice and expand coverage with that API; neither
   direction may invoke resolution or legacy fallback.
   Include Python bindings for live/imported graph access and both text
   operations, with Python round-trip, ownership/lifetime and read-only checks.
   Taut is the selected common record/codec basis. Also provide Python flat-record
   read/write for synthetic fixtures, with Python-written/Rust-imported and
   Rust-written/Python-read JSON checks. Production graph reconstruction stays
   in Rust; fixture records are not a second Python graph implementation.
   Check in generated source/runtime artifacts so normal builds require no Taut;
   pin Taut for explicit regeneration and development/CI drift checks.
2. Expand remaining semantic coverage through the same interface, switch the
   normal Rust resolver entry, and retire the old evaluator and duplicate caches.
3. Complete application integration and end-to-end acceptance on that graph.

The detailed M/G tasks remain the dependency checklist, not a requirement to
finish all M-series work before any graph can be produced. Reassess actual
prerequisites for the first vertical graph slice; document unsupported roots and
capabilities explicitly instead of substituting legacy resolution. Historical
"outcome one" in prior checkpoints means the variadic foundation, not the first
remaining milestone above.

The requested [text specification](ResolvedGraphText-DRAFT.md) proposes JSON v1
as an observation of the existing graph contract. The operator selected Taut and
JSON, while exact projection details, additive library-root/result access and
other reconciliations remain draft recommendations. This documentation task
does not implement those choices. No
production migration started while this specification was written.

The operator subsequently requested the formal flat-record definition in Taut.
[resolved_graph.taut.py](../native/resolver/src/resolved_graph/resolved_graph.taut.py) is the authored structural
contract, with its [JSON mapping and validation obligations](schemas/ResolvedGraphTaut-DRAFT.md).
Generated transport records do not replace Rust graph ownership or Python views.
Taut remains reference-only for this schema task; no dependency or infrastructure
change is a prerequisite silently introduced by the definition.

**Serializer/deserializer delivery step (operator requested):** section 13 of
the text draft specifies writing shared nodes once, a private allocate/link/
validate/publish reader, malformed-input checks and source-to-graph round-trip
acceptance. Imported pending/failed results retain their states. The live Python
interface remains a view over Rust ownership; JSON reload is not required for
normal live access. This amendment records the implementation task, not a claim
that the complete contract is implemented. The bounded implementation below
now supplies both directions for plain records.

## Delivery and review policy — operator-approved, 1 November 2026

Current graph-first implementation: [first graph/transport slice](ResolvedGraph-FirstSlice.md)
delivers a real plain-record graph, fixed source-to-JSON golden, Rust import and
Python generated-record I/O. The [native Python view slice](ResolvedGraph-PythonViews.md)
adds frozen live/imported graph, root, type and field handles without a Python
graph copy or a JSON reload for live access. This is bounded coverage, not full graph/AST,
normal-entry migration, old-route retirement or ARCH acceptance. The next graph
features must extend this same API/transport path rather than another test model.

**Authority and scope.** The operator approved coherent delivery batches with an
early architecture check where warranted and one final batch review, replacing
routine complete reviews and operator handoffs after every small task. This
amendment changes execution policy only. It does not broaden the active M4 scope,
change language semantics, remove dependencies or weaken acceptance requirements.
This documentation edit changes this backlog only; implementation, examples,
grammar, parser, dependencies and the active continuation log are reference-only.

The original three-outcome map below is retained for historical checkpoint
references. The graph-first direction above supersedes its remaining ordering;
the detailed steps remain the implementation checklist:

1. Complete variadic semantic coverage and its performance obligations.
2. Complete migration to one scheduler-driven Rust resolver and retire duplicate
   production routes.
3. Complete Rust-owned graph production, application integration and end-to-end
   acceptance.

These are outcomes, not a promise of only three implementation batches or three
reviews. Their dependencies may overlap. Report variadic gaps separately from
the broader resolver migration; neither passing tests nor completed migration
steps automatically close acceptance rows.

**Batch boundaries.** At a normal handoff, group related, authorized tasks into
the next coherent deliverable. Record the observable behavior, editable
components, reference-only dependencies, known exclusions and required evidence
before editing. The small steps and rough LOC estimates are planning aids, not
individual approval gates. Proceed through internal tasks without repeated
operator approval. Scope changes still follow the repository's authorization
rules. Finish the current M4 increment under its recorded boundary; apply the
new grouping at its handoff rather than silently enlarging it mid-flight.

**Review and verification.** Use one implementer and one independent reviewer.

- For a new mechanism or a change to semantics, context identity, failure
  boundaries, shared-proof invariants or the execution model, have that reviewer
  inspect the first working representative path early enough to prevent the
  same mistake spreading through the batch. Keep this an architecture check,
  not a repeated full acceptance review.
- Skip that early check when extending an established, reviewed pattern without
  changing those invariants. Run focused tests during implementation.
- Review the completed batch once for correctness, scope authorization, reuse
  of the existing mechanisms and measured work, including hidden scans, proof
  processing, projection and storage. The final review builds on the early
  findings rather than repeating the same assessment from scratch.
- After fixes, review the affected changes and rerun relevant checks. Repeat a
  full review only when a material design change or evidence of wider risk
  justifies it. Run the appropriate broader regression checks on the final
  corrected tree; do not duplicate equivalent verification without a reason.
- Record unrelated findings separately. They block the deliverable only when
  evidence shows that they prevent its required outcome.

**Exit and continuation.** Finish when the agreed cases and growth checks pass,
serious correctness findings are resolved, and other findings have explicit
dispositions and remaining limitations. Record a concise evidence-backed handoff
and commit the reviewed checkpoint when authorized. Continue within the agreed
batch; request operator input for real semantic decisions, scope changes or
blockers rather than each checklist item. Pushes require their existing
authorization. Explicit formal acceptance reviews, including any required dual
review, remain in force; this policy removes redundant routine cycles, not those
gates. Do not treat the three outcomes as authorization for unbounded work.

**Provenance.**
- The inventory below was prepared read-only by the lane's single reviewer against the uncommitted I7 working tree. Line numbers drift as files change.
- The implementer spot-checked these citations:
  - the eligibility decision in `select_body_uncached` (`specializations.rs`, about line 616);
  - `Session::resolve` (`resolve.rs`, about line 254);
  - the nested escape through `form_actual_use` (`argument_uses.rs`), seen while implementing X-12.
- Its Python claim agrees with the repository's own instructions: `python -m garns check` is the supported semantic validator.

**Headline.** The retained scheduler is a *leaf* of the legacy recursive resolver: only root selections and concepts that pass preflight run on it. Alias, member, bracket, constant, signature and body resolution are legacy recursion, and so is a parallel causal "use" evaluator. So ARCH-1 is open for nearly every entry point, not only for the forms an increment excluded. The production CLI path (`python -m garns check` and `analyze`) runs the Python frontend; Rust provides parsing and the separate Gate 0 prototype. Reaching ARCH-6 therefore includes porting the Python frontend's remaining semantic areas and building a Rust resolved-graph producer.

**Decisions needed before G-series work:** D-32 (the ARCH-6 output contract and what "explicit generic dependencies" means) and D-33 (porting scope and order for Python-only semantic areas). Both are filed in RustResolver-DecisionRequests.md.

**Corrections from implementation (M0/M1, 1 November 2026):**
- **M0 done** for the counted entries (`RouteAudit`). The uncounted entries (`bracket`, `constant`, `bracket_use`, `constant_use`, `complete_application_use`, `condition_proof_use`, guard-failure replay and cache, admission, `register_specializations`) are listed in X-18.
- **M1 started.** Constant-valued module member values and their nested member calls are scheduler nodes in one graph (`Operation::Member`).
- **M1b next.** Make the root bracket's selection a graph request. Also make member reads of formal-bound module applications (`Head.Key`) and type-valued members graph requests.
- **E1 confirmed** as a per-level in-graph escape (`slot_for` constraint resolution) and pinned in `tests/retained_member_values.rs`.

**M3 (1 November 2026):** slots and callee signatures are graph nodes (`Operation::Slot`/`Signature`). Bare builtin constraints use the shared bounded lookup `resolve_constraint` on both routes, and admission is a counted bounded helper. E1 and E3 no longer appear inside member graphs. Callee defaults are still evaluated by the legacy constant evaluator inside the signature algorithm, now pinned as a visible escape that moves to M4 with argument formation.

**M4 (1 November 2026, uncommitted handoff G6AU-D31-M4-C):**
- Value-domain written arguments and required value defaults are graph value requests driving one resumable binder; in-graph `use-argument` is gone from the pinned maps (102 → 0 on TargetOptions).
- Still open, folded into M4b: the signature-time default evaluation (the escape above), and written-constructor arguments in guards.
- E5 remains for type and module arguments, formal-dependent constraints and pack segments.

**M4b (1 November 2026, uncommitted handoff M4B-C):**
- Value defaults are no longer evaluated at signature time; a supplied formal never evaluates its default (matches the Python reference). The signature-default escape is gone from the pins.
- Written constructor arguments of `supports` guards are retained and bound in the graph (graph signature node, resumable binder, graph pack elements); application completion stays visible for M5b. Member/concept positions stay excluded (quadratic composition there).
- The variadic coverage reconciliation is recorded in the M4B-C checkpoint.

**Progress against this backlog:**
- The X-12 structural-proof sharing repair is in flight in I7 (A2's prerequisite).
- I6, I6b and I7 migrated selection forms (packs, nested constructors, pack expressions) behind preflight; their exclusions are listed in section 2.

---

Tree: /Volumes/projects/limbo/garns-wz-G6AU/garns (uncommitted lane state at read time; line numbers are `native/resolver/src/templates/` unless stated and drift as the implementer edits). Nothing in the lane was changed. One scratch-only experiment (below) used an instrumented copy.

## 0. Headline
The scheduler (`execution.rs` `Runtime`) is not the resolver's driver. The driver is the legacy recursive resolver (`resolve` -> `resolve_at` -> `resolve_view` -> `bracket`/`member`/`alias`...). The scheduler is entered only as a *leaf*: `select_body` (specializations.rs:551) and `concept_value`/`instantiate_application` call `retained_selection_eligible` (retained_eligibility.rs:36); when true, `run_retained_job` (retained_selection.rs:464) builds a **new `Runtime` per root selection or concept** and runs candidate matching, defaults, admission, replay and guards inside it. Everything above selection (alias/member/type/constant/bracket resolution, signatures, bodies after selection) and a parallel "use" evaluator (causal mirror of the whole resolver) is recursive. So ARCH-1 is open for essentially every entry point, not only for the excluded source forms.

## 1. Entry-point table

Route legend: R = retained scheduler, L = legacy recursive, R/L = decided per call.

| # | Entry point (file:line) | Route and where decided | Source forms still legacy | Caches owned |
|---|---|---|---|---|
| 1 | `Session::resolve` resolve.rs:254 (public) -> `register_specializations` specializations.rs:15 -> `resolve_at` :264 | L always. Calls `register_specializations` (L: patterns via `pattern()` specializations.rs:333 using `resolve_at`/`member`/`constant`) | all | `queries` (resolve_at :264), `registered`, `registries` |
| 2 | `resolve_uncached` :295 / `resolve_view` indexing.rs:84 / `reference_step` indexing.rs:52 / `head` :17 | L always | all reference spines, pack index `Xs...[i]` (indexing.rs:155, 175 `pack_builtin`) | `queries` |
| 3 | `symbol_term` :316, `declared_type` :437, `declaration_environment` :456 | L always | all declared kinds (type, enum, record, trait, world, build, ...) | `lexical_environments` |
| 4 | `signature_for` :487 / `make_signature` :519 | L always (called from R tasks too, see 2.x) | formal constraints and defaults resolved with `resolve_at`/`constant` (:550-558) | `signatures` |
| 5 | `alias` :598 / `alias_target` :633 | L always | all alias chains | `aliases` |
| 6 | `member` :717 | L always | all member lookups, incl. members of selected bodies | `members` |
| 7 | `bracket` :857 -> `instantiate_application` :1003 -> `apply_completed_family` :1048; `argument_segments` :1155, `arguments` :1277, `expansion_*` :1312-1443 | L spine, with R leaf: concept applications go to `ensure_retained_concept` (:1024), then `select_body` (:1037) | the body of every selected family is resolved by L after selection (`alias`/`concept_value`, :990-994, :1139-1146) | `application_environments`, `selected`, `selection_decisions`, `candidate_environments` |
| 8 | `select_body` specializations.rs:551 -> `select_body_uncached` :602 | **R/L, decided at** specializations.rs:616 `retained_selection_eligible(primary, term, environment)` (retained_eligibility.rs:36); if false falls through to the legacy loop :640-760 (`deduce_recorded`, `bind_captures` :856, `replay_term` :903, `clauses` conditions.rs:177) | see section 3 | `selected`, `selecting`, `selection_decisions`, `candidate_environments`, `retained_selections`, `retained_failure_proofs` |
| 9 | `concept_value` conditions.rs:214 | R/L: retained record if `retained_concepts` has one or `retained_selection_eligible` (conditions.rs:264); else L (`condition` :71 + `concepts` cache) | non-eligible concepts | `concepts`, `retained_concepts`, `retained_concept_inputs` |
| 10 | `condition` conditions.rs:71 / `condition_uncached` :100 / `clauses` :177 / `require_clause` :191 / `guard_expression` :144 | L (value-mode evaluator host `ConditionHost`/`ConstantHost`). Consumers: legacy selection, legacy concept body, `primary_guard_failure_replay` guard_uses.rs:311 | all guards on non-eligible families | `condition_results` (conditions.rs:83), `guard_syntax` |
| 11 | `constant` constants.rs:79, `constant_index` :219, `intern_constant`/`defer_constant` :138/:120 | L (host calls back to `resolve_at`/`bracket`, constants.rs:22, 39, 245) | every constant expression outside retained scalar plans | `constants` interner |
| 12 | `admit`/`compatible`/`structural`/`check_family_result` admission.rs:66/166/29; `slot_for` source_binding.rs:585; `admit_source` :645 | L (uses `resolve_at` :51, :297, `member` :196, `application_context` resolve.rs:650 -> `select_body`) | structural module contracts, family signatures | `compatibility`, `pending_compatibility`, `admitting` |
| 13 | Probe/support evaluation in guards (value mode): `ConditionHost` extension conditions.rs:18 | L; supports on R families consume retained child through `select_body` | `supports` with non-retained callee | `condition_results` |
| 14 | **Use evaluator** (causal parallel resolver): `reference_use` reference_uses.rs:251, `reference_segment_use` :322, `alias_use` :699, `probe_expression(_use)` :825/843; `form_actual_use` argument_uses.rs:12, `bracket_use` :82, `complete_application_use` :219; `evaluated_condition_use` guard_uses.rs:168; `condition_proof_use` condition_proofs.rs:13; `primary_guard_failure_use` guard_uses.rs:233 and `_replay` :257; `cached_guard_failure_use` guard_proofs.rs:293; `selected_context_use` capture_uses.rs:51 | L (recursive); calls `instantiate_application` -> `select_body` (R/L) from `complete_application_use` argument_uses.rs:264 | everything the plain resolver does is duplicated here (see 3.1) | `alias_uses`, `active_alias_uses`, `use_queries`, `guard_proofs.{cache,condition_proofs,projected_inputs,fallback_arguments,...}` |
| 15 | `bind_source_use(_with_origins)` source_binding.rs:284/:310 (shared binder `binder.rs`, `binding.rs`) | L, but invoked from R prepare (retained_support.rs:185) | n/a (bounded helper) | none |
| 16 | Retained entry: `select_body_retained` retained_selection.rs:368, `ensure_retained_concept` :433, `run_retained_job` :464 (new `Runtime` per root, `run_closed_selective` execution.rs:484) | R | Only families passing preflight (section 2) | `retained_selections`, `retained_concepts`, `retained_family_eligibility`, `retained_expression_plans`, `retained_interface_proofs`, `retained_pack_certificates` |
| 17 | `replay_plain` parity.rs:32 (public), `Session::route_selections` :250 | test/oracle drivers | n/a | n/a |
| 18 | `prototype::resolve` prototype.rs:799 and PyO3 `prototype_resolve`/`core_dump` (native/parser/src/prototype.rs:155,188) | A **separate Gate 0 prototype resolver** (own `Term`, own recursion), not `Session`; not a production path but a third implementation | most forms: E_UNSUPPORTED | its own interners |

## 2. Source forms that still take the legacy branch (preflight exclusions)
`retained_selection_eligible` (retained_eligibility.rs:36) returns false, so `select_body` falls to the legacy loop, when any of:
- Primary kind not Module/Concept (all Type, Record, Enum, Trait, World, Build ... families); plain module with no candidates and no guards (:47-56); root argument not `retained_argument_term` (:485): only atomic scalars/builtin types, one formed pack of atomic elements, or lexical-module-family applications (nested constructors) recursively, no pack inside pack.
- Family header (`retained_family_dependencies_leaf` :167): formal roles other than Tagged, unconstrained undefaulted Pack, unconstrained undefaulted Module (Family-role formals, constrained module formals rejected); defaulted non-value formals; constraints other than a bare builtin type name; defaults not `retained_scalar_syntax` (:696); candidate patterns other than Variable, Nominal/Constant atomic, PendingValue scalar, Sequence with trailing pack formal, Application of a lexical module family (:333-368).
- Expressions (`retained_expression_draft` retained_expression_plan.rs:187, `retained_scalar_syntax`): guards that are not scalar/boolean/not/`supports`/concept call; `supports` with a non-Module/Concept callee (`retained_call_spec` :272); bare generic family in `supports`; support/concept call arguments not scalar-syntax or admitted pack expansion (:306); scalar syntax with member/bracket steps other than the I7 pack forms (`retained_pack_reference` :578), list/set/object literals, `evaluate`/`supports` inside scalar operands, `...` outside admitted pack expansion, names that are not formals/builtins, outer bindings that are not atomic; unbound outer pack/scalar indices (I7 review fixes).
- Callee owned by the family's own candidate (`forbidden_owner`, :376-400), and any family whose dependency SCC contains an ineligible member (propagation :104-124).
- Known fail-closed legacy results reachable today (my probes, not retained-vs-legacy diffs): `E_CONSTANT_UNSUPPORTED` "non-deduced selected checks need replay-use recipes" (capture_uses.rs:168-181) for structural patterns with a deferred check; "selected successful support guards need exact interface proofs" for `supports(Box)` and `not supports(...)` guards.

## 3. Duplicate implementations and restart risk (item 3)

3.1 Dual implementations (same semantic operation computed by two production routes):
- Plain resolver vs use evaluator: `resolve_at`/`resolve_view` vs `reference_use`; `alias` vs `alias_use`; `bracket` vs `bracket_use`/`complete_application_use`; `constant` vs `constant_use`; `condition` vs `evaluated_condition_use`. The retained route consumes the use evaluator (form_actual_use, evaluated_condition_use); the legacy selection consumes both (value-mode decide, use-mode explain).
- Legacy selection projection vs retained projection: `capture_uses.rs` `selected_context_use` (:51, `retained_selection_reusable` branch at :62 delegates) vs `retained_projection.rs` `retained_context_use` :117.
- Selection decided in value mode then explained by a second evaluation: `select_body_uncached` -> `clauses`, then `condition_proof_use` (capture_uses.rs:308) re-evaluates the same guard in use mode, and `primary_guard_failure_replay` (guard_uses.rs:257) replays the guard to attribute a failure. These violate ARCH-4 (explanations replay).
- Caches that exist twice: `condition_results` (value) vs `condition_proofs` (use) vs `guard_proofs.cache` (primary guard failure) vs retained requirement results; `concepts` vs `retained_concepts`; `selection_decisions` written by both routes.
- `prototype.rs` (Gate 0) is a third resolver, reachable from the Python binding, not from `Session`.

3.2 Restart / legacy-consuming-retained:
- D-29 route: a legacy support probe consumes a retained child decision (`complete_application_use` -> `instantiate_application` -> `select_body` -> R root run -> `retained_context_use`). Not a restart; a dual boundary (legacy parent, retained child).
- `ensure_retained_concept` re-runs a concept job when the stored record is not `reusable` (conditions.rs:230-245): a re-run inside the retained world, not a legacy restart, but it is a full second job per non-reusable read.
- No case found where a retained run starts and the same operation is then redone by `select_body_uncached`: eligibility is decided before `retained_job`, and `select_body_retained` has no fallback arm. `instantiate_application` calls `ensure_retained_concept` then `select_body` (resolve.rs:1024-1037); `select_body` finds `selected` set by the first. Treat as designed reuse, not restart.
- Scratch experiment (instrumented copy, not the lane): counter in `run_retained_job` for nested `Runtime`s. Zero nested runs across 9 test binaries (g6au_retained_supports/concepts/packs/boundaries/selection, g6au_nested_supports, g6au_admission, retained_structural_paths, retained_pack_expressions). Nesting is prevented only by preflight, not by structure.

## 4. Nested escapes from retained tasks (item 2)

| # | Call site | What it calls | Class | Evidence |
|---|---|---|---|---|
| E1 | retained_candidate.rs:495 `slot_for` | source_binding.rs:585 -> `resolve_at` on formal constraint syntax (:601) | (b) latent; practically bounded to a builtin type name by preflight | preflight forces bare builtin constraint (retained_eligibility.rs:~215-235) |
| E2 | retained_candidate.rs:534 `form_actual_use` (defaults) | use evaluator `reference_use`/`constant_use` (argument_uses.rs:12): general recursion that can reach `bracket_use` -> `instantiate_application` -> `select_body` (a nested R root or L) | (b) migration debt, latent; preflight limits defaults to scalar syntax | argument_uses.rs:264; zero nested runs observed |
| E3 | retained_candidate.rs:562 `admit_source` | admission.rs (`resolve_at` :51/:297, `member` :196, `application_context` -> `select_body`) | (b) latent; module formals admitted by kind only so it is a bounded check in practice | admission.rs:133-226 |
| E4 | retained_candidate.rs:742 and retained_requirements.rs:95 `evaluated_condition_use` | general use evaluator on scalar expressions | (a)/(c): arithmetic/comparison is the shared `garns_values::Evaluator` (single implementation); name lookup goes through legacy `reference_use` | guard_uses.rs:168-231 |
| E5 | retained_support.rs:175 `signature_for` and :185 `bind_source_use_with_origins` | `make_signature` (`resolve_at` on formal constraints/defaults of the callee), `form_actual_use` per written argument | (b): callee signature and written arguments are resolved by legacy recursion outside the graph | resolve.rs:519-598; source_binding.rs:310 |
| E6 | Support finish (`retained_support_finish` :267/:279) | No `select_body`; child selection is a graph node (call_task.rs / support_task.rs) | (a) good: single implementation, in-graph | grep: no `select_body` in retained_* |
| E7 | After selection: `instantiate_application` result -> `alias`/`member`/`concept_value` for the body (resolve.rs:990-994, :1139-1146) | legacy body resolution | (b) migration debt: body/member resolution is not graph nodes | resolve.rs |
| E8 | retained_selection/completion.rs:139, retained_selection.rs:313/331 `guard_expression` | guard syntax lookup (cached parse) | (a) bounded helper | conditions.rs:144 |
| E9 | `retained_eligibility.rs` preflight calling `declaration_environment` (retained_proof_environment :~420) | legacy environment helper | (a)/(c) bounded, unclear whether it can trigger resolution | resolve.rs:456 (not traced) |

## 5. Python / application integration (item 4)
- Production path today is Python. `python -m garns check` (garns/__main__.py:14) -> `garns/validator.py` -> `garns.frontend.Resolver` (garns/frontend/resolver.py, 864 lines; frontend package about 10.6k lines of Python semantics: semantics.py 1262, creation_binding.py 692, templates.py 628, collection_types.py 531, module_*.py ...). `analyze` uses `garns/frontend/analysis.py`; `garns/resolved_graph` (adapter.py 483, api.py 312) builds the public graph from the Python frontend.
- Rust is used in production-adjacent code only for parsing: `garns/parser.py` selects `native_parser.py` (PyO3 `NativeParser`, native/parser/src/lib.rs:84-171). The same extension exports the Gate 0 prototype (`prototype_resolve`, `core_dump`), used by tools and tests (tools/core_parity.py, tests/test_gate0_handoff.py), not by `check`/`analyze`.
- `garns_resolver::templates::Session` is not called from any binding or CLI; it is exercised by Rust tests, `parity::replay_plain` and tools/template_*.py parity scripts (reference comparison).
- Existing graph output contract: `garns/resolved_graph/api.py` ABCs (`ResolvedGraph.worlds/world`, `World.declarations/find/resources/callables`, `Declaration` {identity, name, kind, path, bindings, template_requirements, target_scopes, arguments, constant_value, alias_target, origin}, `Requirement`, `Concept`, `Type`, `Callable`, `Resource`, `Field`, expression ABCs incl. `ConceptApplicationExpression`). It has no Rust implementation. Rust has `declarations::Core` (collect/link, `core_dump`) and `Session::resolve` for single reference expressions, but no builder that walks worlds/creations/instances/resources/targets/builds, no template-requirement/obligation output, and no diagnostics aggregate beyond `Session` errors and `registration_diagnostics`.
- "Generic dependencies": no symbol with that name exists in the Rust tree or Python (`grep` found only the work-order text). Closest existing concepts: semantic pending outcomes (`PendingApplication`/`PendingValue` terms, `retained_selection_pending`), retained obligations and recipes, and Python `--require-complete` ("unresolved dependent template obligations", garns/validator.py). The ARCH-6 output type and its definition are unspecified and need a decision.
- End-to-end needs: (1) a Rust document loader and world/creation driver over `Core` that requests every graph root through the scheduler; (2) a resolved-graph data model (Rust) mirroring `resolved_graph/api.py` plus expressions; (3) a diagnostics collector with the Python text/code/position contract; (4) the semantic areas now only in Python frontend (creations, instance/target naming, module policies and structures, collections, associations, composition, inheritance, renamers, protocols, concepts outside templates); (5) PyO3 `resolve_documents` returning a graph handle + diagnostics + dependency list; (6) switching `validator.py`, `analyzer.py`, `resolved_graph/__init__.py` to it; Python frontend retained only as test oracle.

## 6. Cache disposition
| Cache | Owner | Used by | Fate |
|---|---|---|---|
| `queries`, `aliases`, `members`, `signatures` (resolve.rs:25-34) | legacy resolver | plain route only | become scheduler node results (or are retired with step M9) |
| `alias_uses`, `use_queries`, `active_alias_uses` | use evaluator | use route only | retired when plain/use unify (M5) |
| `condition_results`, `concepts` | legacy value mode | conditions.rs | retire with legacy selection/concept (M8); X-13 subsumed |
| `guard_proofs.condition_proofs`, `.cache` | legacy proofs | capture_uses, guard_uses | retire with M8 |
| `selected`, `selection_decisions`, `candidate_environments`, `selecting` | both routes | selection | keep as scheduler-owned result store (M10), `selecting` retires |
| `retained_*` plan/eligibility/proof caches | retained | retained | keep; eligibility cache retires when preflight is replaced by total coverage (M10) |
| `compatibility`, `pending_compatibility`, `admitting` | admission | L admission | become admission nodes (M3) |

## 7. Proposed backlog (ordered; sizes are rough estimates, not measured; "dep" = must land first)
Foundational
- **M0 Route audit** (about 250 LOC): per-entry route counters plus a `strict_scheduler` Session option that turns every legacy branch (`select_body_uncached` legacy loop, `concept_value` legacy arm, `condition`, `resolve_at` outside a task) into a counted `E_ROUTE_LEGACY` (test only). Files: resolve.rs, specializations.rs, conditions.rs, model.rs; test `route_audit.rs`. Gives the inventory a mechanical ARCH-1/ARCH-3 check. dep: none.
- **M1 One driver, nested requests as nodes** (about 450): replace per-root `Runtime` creation (`run_retained_job`) with a session-level scheduler; define node kinds Query, Alias, Member, Selection, Concept, Signature; make a nested root request join the running graph. Files: execution.rs, retained_selection.rs, resolve.rs. dep: M0.
- **M2 Total trivial selection** (about 150): admit plain modules without candidates/guards, remove the exclusion at retained_eligibility.rs:47-56 so `select_body` never takes the legacy loop for them. dep: M1.
Close the nested escapes
- **M3 Signature/slot/admission nodes** (about 450): `signature_for`, `slot_for`, `admit_source`, admission.rs as graph nodes; retires E1, E3, E5(part), `compatibility` caches. Files: resolve.rs:487-598, source_binding.rs:585-700, admission.rs. dep: M1.
- **M4 Argument formation as nodes** (about 450): `bind_source_use_with_origins`/`form_actual_use` requests; written-constructor arguments in guards (removes "written constructor keeps existing route"). Files: source_binding.rs, argument_uses.rs, retained_support.rs, retained_candidate.rs. dep: M1, M3.
Unify plain and use resolution (ARCH-2/4 core; each step also deletes the plain or use twin)
- **M5a Alias/member nodes with causes** (about 450): `alias`+`alias_use`, `member` as one evaluation. dep: M1. **M5b Bracket/application/body after selection** (`bracket`, `bracket_use`, `instantiate_application`, `apply_completed_family`, `complete_application_use`; retires E7) (about 500). dep: M5a, M4. **M5c Reference spines/pack index** (`resolve_view`, `reference_use`, indexing.rs) (about 450). dep: M5a. **M5d Constants** (`constant`/`constant_use`/`constants.rs` hosts) (about 450). dep: M5c.
Cover the excluded source forms (each deletes an eligibility exclusion)
- **M6 Formals and defaults**: Family-role formals, constrained module/type formals, structural/type defaults (about 500). dep: M3, M5a.
- **M7 Patterns**: nested packs, family-variable applications, typed packs (about 400). dep: M5b.
- **M8a Expression forms**: member/bracket calls, list/set/object, alias/enum names in guards (about 450). dep: M5d. **M8b Interface proofs**: `supports` under NOT/IMPLIES and non-module callees, replay-use recipes for structural patterns (retires the two E_CONSTANT_UNSUPPORTED families) (about 500). dep: M7, structural-proof sharing repair (X-12, in flight).
- **M8c Other family kinds** selection for Type/Record/Enum/Trait/World/Build families (about 400). dep: M6.
Retire legacy
- **M9 Retire legacy selection**: delete the legacy loop in `select_body_uncached`, `selecting`, `capture_uses.rs`, legacy `selected_context_use`, `primary_guard_failure_replay`, `cached_guard_failure_use`, `condition_proofs.rs`, `condition_results`, `concepts` (about 500 deleted). dep: M2, M6, M7, M8a-c.
- **M10 Retire plain/use twins and caches**: `queries`, `aliases`, `members`, `signatures`, `alias_uses`, `use_queries`; shrink eligibility to an assertion (about 400 deleted). dep: M5a-d, M9.
Production entry and graph (ARCH-6)
- **G1 Graph data model in Rust** mirroring resolved_graph/api.py (about 450). dep: none (parallel to M-series). **G2 Declaration/alias/type/constant output** (about 450). dep: G1, M5d. **G3 Worlds/creations/instances/targets/resources** from `Core` through the scheduler (about 500, probably two steps). dep: G2, M5b. **G4 Requirements, inheritance, collections, associations, composition** (size unknown; Python frontend modules listed in section 5; plan as one step per module group). dep: G3. **G5 Diagnostics aggregate + explicit generic dependencies** (needs a definition decision first). dep: G1.
- **P1 PyO3 `resolve_documents`** returning graph handle/diagnostics/dependencies (about 300) dep: G2; **P2 switch `check`/`analyze`/`resolved_graph` to native**, Python frontend kept as test oracle only (about 300) dep: P1, G4; **P3 oracle isolation**: move the old route and `garns/frontend` behind a test-only feature/crate unreachable from production (ARCH-2/3) dep: M9, M10, P2.
Acceptance
- **A1 End-to-end suite** (ARCH-6) dep: P2. **A2 Growth generators** for fan-out/chain/shared-tail on every counter including projection and reporting (ARCH-5) dep: X-12 repair, M10. **A3 Route-audit test** in strict mode over the full suite (ARCH-1/3) dep: M9, M10.

ARCH mapping: ARCH-1 M1-M8, A3; ARCH-2 M9, M10, P3; ARCH-3 M0, M9, A3, P3; ARCH-4 M5, M9; ARCH-5 X-12 repair, A2; ARCH-6 G1-G5, P1-P2, A1.

### 7a. G4 inheritance: acceptance scaffold (integrated at the M4 handoff, 1 November 2026)

Folded in from the TargetMembers inheritance acceptance addendum, which is now
a pointer to this section. Nothing here is implemented, scheduled or accepted;
no acceptance row changes. M4 did not add inheritance, assertions or typed nulls.

**Control and fixture.** [TargetMembers.garns](examples/target-metadata/TargetMembers.garns)
stays unchanged as the passing control (concepts and named members; fields
declared locally, so it does not exercise inheritance). The
[example guide](examples/target-metadata/README.md) records its verified
behaviour and the historical minimal inherited-member failure (evidence of a gap
when probed, not a result for the current tree). The authorized inheritance
increment adds a separate synthetic fixture beside the control, provisionally
`TargetMembersInherited.garns`. It composes option contributions through
parameterized inheritance (recursive pack composition where the language
contract supports it) and exposes the metadata fields directly, without a
`.Result` hop or local re-declaration. Metadata vocabulary and validation stay
in library code; no schema-, naming- or migration-specific compiler rules. It
keeps the control's field contract (`Schema`, `Prefix`, `Postfix`, `Name`,
`RenameFrom`, `IsMigration`) and illustrative defaults. Missing, typed nulls and
static assertions are not prerequisites; their drafts authorize nothing here.

**Required evidence** (per area; a passing subset is evidence for that subset only):

| Area | Evidence |
|---|---|
| Basic lookup | A public base member readable on a derived module; a multi-level base chain. |
| Parameterized bases | Instantiated bases keep the right bindings; different instantiations share no wrong values or failures. |
| Metadata composition | A subset of options, all six fields and a multi-field bundle resolve through inherited members; values agree with the control for equivalent inputs. |
| Defaults and presence | Omitted options take the control's defaults; explicit empty text and `false` stay supplied; defaults never mask a supplied inherited value. |
| Reordering | Equivalent valid permutations give equal public values (application identity may differ). |
| Duplicates | Duplicate contributions (equal values, a bundle overlapping an option) fail with a diagnostic naming the field; member merging keeps contribution provenance. |
| Invalid input | Wrong payload types and a module with no recognized member fail; the control's tolerance of unrelated extra members is preserved. |
| Failure context | Missing inherited members, invalid bases and base failures carry the requesting site and instantiation context; shared failures do not keep the first caller's location. |
| Scheduling | Base selection, inherited lookup and their nested demands are nodes of the existing scheduler graph with its canonical context, outcomes and causes; no inheritance evaluator, explanation replay or hidden legacy restart (ARCH-1..6). |
| Sharing and growth | Deep base chains and fan-out through shared bases, warm reads and failure reuse, under the 4.5x gate for 4x input, counting base discovery, preflight, member lookup, proof composition, projection/reporting and storage (Cell counters included). Both deep and shared-base shapes, so a per-request scan of one inherited proof cannot pass. Unavoidable output size is accounted separately. |

Duplicate metadata validation and general lookup ambiguity are distinct
obligations. Reuse the established inheritance rules (local-member precedence,
multiple bases, shared/diamond bases, visibility, cycles) from the reference
implementation `garns/frontend/inheritance.py` and
[NamedInheritancePaths.md](NamedInheritancePaths.md), citing them with focused
cases at that increment. An unspecified or contradictory rule is filed as a
decision request before behaviour is chosen.

**Proposed first bounded increment (G4i-1, not started; needs authorization).**
Inherited-member lookup on native source entries. Measured dependency state on
this tree: `declarations/link.rs` parses `shared_inherit` but records deeper
member access through inheritance as `unsupported`, and the templates layer has
no base resolution. So G4i-1 needs (a) base clauses resolved as module
applications through the scheduler, reusing M1 `Operation::Member` nodes and
the M4 graph argument formation for parameterized bases, and (b) member lookup
that falls through to bases as graph requests. It does not need G1–G3 for
native source-entry tests; final acceptance still requires parsed sources
through the production scheduler to the Rust-owned resolved graph (G3/G4, P2)
without Python semantic fallback. Its placement relative to M5 to M10 is the
operator's call; the order above is unchanged.

## 8. Unclear / unverified
- E9 `declaration_environment` inside preflight: not traced.
- Whether any production-mode path still reaches `prototype.rs`: only through the PyO3 prototype functions, not through `check`/`analyze`.
- LOC figures are guesses from file sizes; none were measured.


## Outcome-one continuation status — 2 November 2026

Operator continuation authorizes resolver implementation and continuation/backlog
updates under the existing one-implementer/one-reviewer delivery policy. This does
not authorize grammar/parser/dependency changes, general resolver switchover,
commits or pushes.

Candidate ZT-Magenta object .4 adds scheduler-only coverage of all six remaining
fixture groups. All ten original source/expected groups (140 unchanged expected
rows) are active; both orders/warm repeats assert root and nested routing. The
strict entry now drives alias/type patterns, replay, probes, typed operands,
index/list dependencies, required candidate defaults and family forwarding through
the existing scheduler. Plain graph scalar/application duplicate drivers are
retired. Existing non-scheduler production routes remain under outcome two.

This is **not outcome-one acceptance**. Keep X-14, X-15 and X-17 open. Named
semantic/storage/proof growth passes 64 -> 256 at <=4.5x per counter, including
shared failures, but exact expanded reporting still grows quadratically
(12,288 -> 196,608 materialized atoms). A newly added ignored scheduler-only
reporting gate records that failure rather than hiding it. Four existing Stage 6
semantic ignores (P3-046, two P3-089 cases, P3-175) and the load-sensitive timing
ignore are unchanged; their inventory is in the continuation draft.

Final .4 review is in progress. Its canonical-flat-suffix AVL imbalance and two
structural-work instrumentation regression assertions require remediation before
checkpoint acceptance. No acceptance row/denominator is closed by this entry.
See `ZT-Magenta-Outcome1-Draft.md`, `ZT-Magenta-ReviewObject-4.json`,
`ZT-Magenta-Validation-4.json` and the continuation log for evidence and limits.
M4C-W1 stash stays untouched; no commit/push.

## ZT-Magenta corrected outcome-one checkpoint — 2 November 2026 (.6)

Supersedes the pending .4 remediation status above. All ten original fixture
source/expected groups pass strictly through the scheduler: 140 unchanged rows,
both caller orders and warm repeats, empty root AND nested legacy-route audits.
All six previously pending groups are active. No new old-evaluator test was added.
The final scheduler acceptance target has 25 active tests.

F3 structural-work accounting is corrected and the three unchanged regressions
pass. F4 canonical-content / AVL-structure interference is corrected by distinct
physical-node interning and public content publication; all eight storage
primitives, including seeded prefix/suffix/slice/mirror histories, pass. No
segment cap or unchecked usize index narrowing was reused. Store term cloning
and backing-array Vec copies were removed from the affected consumers.

Exact reporting now maps reusable element-only set subtrees; root/slice/nested
causes remain exact and outside global cached images. Length, changed-context,
decoration, empty and excluded-child validity controls pass. Raw child validity,
opaque projected formation validity, payload and shape remain separate, with
scheduler hard/soft prefix-formation tests. No permission result is cached.
Descriptor hashing/comparisons, segment search, map traversal/hits and all retained
cache descriptor/segment/image storage are measured.

Validation: frozen .6 66 library + 25 scheduler acceptance + 7 growth = 98 pass,
0 fail/ignore. Release growth 7 pass,0 fail/ignore. Broader regression 432 pass,
0 fail,5 existing ignored across 47 target result records. That broader run
spanned the correction window; final affected targets were rerun against the
frozen .6 tree. No duplicate full verification is claimed. See
ZT-Magenta-Validation-6.json and ZT-Magenta-Outcome1-Draft-6.md.

Named source evaluation counters retain the 4.5x bound at 64->256. Exact reporting
actual atom work 508->1020->2044, map steps 24903->52110->108597, emitted DAG
nodes 6830->13932->28394 and set nodes 41757->86638->178465. The original all-field
4.5x reporting gate failed and is preserved as evidence. The now-active gate
explicitly allows 6x for NEW cache image storage 752->1647->3566 and cache-hit
counts 555->1258->2793; all other measured fields retain 4.5x. Cache hits are also
charged in map steps. This is measured progress, not all-storage 4.5x or a global
asymptotic proof. Seeded AVL primitive structural work uses its explicit 8x bound.

No new scheduler test is ignored. Five existing ignored checks remain: P3-046
known zip mismatch before a pending source; two P3-089 pending-index decisions;
P3-175 typed candidate keys; and the load-sensitive environment clock check.
Family result constraints still decline; omitted family defaults in alias
specialization-pattern bodies and recursive formed-family forwarding growth
remain unproved. Mixed/unsupported proof transforms can still use exact eager
work. General production switchover/retirement remains outcome two.

**Outcome one, X-14, X-15 and X-17 remain OPEN.** Full old-evaluator removal,
general migration, grammar/parser/dependencies, Python and graph/application
production were not added to this batch. The storage/projection/report changes
are documented variadic prerequisites, not unrelated scope expansion.

Frozen object ZT-Magenta-ReviewObject-6.json SHA256
2c452d9115887dbe68bc5352832f8353b49d4e9bd75418057d9d7bee9db1783b:
48 Rust files, 20 unchanged fixture hashes. Independent affected-remediation
review: GO for this incomplete uncommitted checkpoint; F3/F4 closed, no new blocking findings (ZT-Magenta-ReviewCode-6.md). Outcome-one/full completion remains NO-GO. Original stash stash_unix_ms_1793532795602,
member 2ec29ccf17701a60a1d959c9bd6862c63145416c, remains untouched. Committed heads
remain workspace c7d5eab / GARNS eb38b3f. Nothing staged, committed or pushed.

## Operator approval and local remediation handoff - 2 November 2026

The operator approved the explicit 6x bound for the two exact-reporting cache
counters (composition_map_entries and composition_map_hits) at 64 -> 256 inputs.
All other named reporting fields retain their existing 4.5x gates. This approval
does not approve the separate 8x primitive structural-work bound, establish a
global complexity guarantee, or close outcome one / X-14 / X-15 / X-17.

Authorized delivery: commit and push the reviewed .6 checkpoint, pull both repos
into the Mac root workspace, then remedy remaining outcome-one issues locally.
Editable for remediation: native/resolver and its tests, continuation/backlog and
focused evidence. Grammar/parser, syntax/values, Python and other dependencies
remain reference-only; general production switchover stays outcome two. Preserve
existing golden sources/answers and strict root/nested scheduler route assertions.
The original M4C-W1 stash remains untouched.

## Local X-14/X-15/X-17 remediation - 2 November 2026

The reviewed Magenta checkpoint is committed/pushed at workspace `1f8bc4a`,
GARNS `029d8c0`, and has been pulled into the Mac root workspace. The operator
approved the two named 6x report-cache bounds. Subsequent local, uncommitted
repairs cover captured-module member-probe fan-out and fixed-parameter pack
reporting, with context, cache, diagnostic and observation controls.

See `RustResolver-Local-Proof-Remediation.md` for failing-before evidence, exact
measured improvements, validation provenance and scope limits. Final affected
debug checks: 103 passed, zero failed/ignored; release growth: nine passed.
Original fixture sources/answers are unchanged. These local changes have not
received a new independent review and do not close global findings, ARCH rows
or production retirement. Legacy consumers and other recorded semantic gaps
remain separate migration work. No grammar/parser/dependency changes.

## Operator checkpoint instruction: review deferred

The operator explicitly directed committing the tested local X-14/X-15/X-17
repairs now, without starting independent review. The pending review is a TODO,
not a prerequisite for this checkpoint commit. See the checklist in
`RustResolver-Local-Proof-Remediation.md`. No final acceptance, global finding
closure or production retirement is claimed. No push of this local checkpoint
was requested. This supersedes the previous uncommitted status for the repairs.
