# Rust resolver Phase 3: takeover and first production template milestone

Status: **in progress, not Gate A acceptance**. Written 31 October 2026 in the
existing `variadic` lane. The operator authorized taking over the stalled Rust
implementation and explicitly put the separate **rust-split tool bug fix** on hold.
The operator clarified that this did not mean Garns source/module splitting.

## State recovered

Member HEAD at takeover: `dd0e87a` (declaration-time pack rules). Phase 2 was
already complete according to RustResolver-Phase2-Log.md. The earlier relocation
and architecture changes were already committed at `1fe3aa1` and `47296db`;
they were not redone or reverted. The informal architecture report remains
advisory, not acceptance authority.

Existing dirty work was preserved:

- `native/Cargo.toml` and `native/Cargo.lock`: the `garns_values` workspace member
  and its dependencies;
- `native/values/`: the unfinished evaluator crate (`lib.rs` is a placeholder;
  value/error/CST/normalization files already exist);
- `tools/generate_nfc_tables.py` and `tools/template_parity.py`.

Those files were read but not edited during this milestone. No other lane,
workspace configuration, global PATH, or tool installation was changed. The
installed `gwz` reports 1.0.18. No commits, pushes, merges or worktree operations
were performed during this takeover.

## Editable boundary and implementation

Changes are confined to `native/resolver`, small additions to its declaration
core, and this progress record. The Python promoted frontend, grammar, graph
API, reports and backends remain reference-only. The CLI still uses Python.

`native/resolver/src/templates/` is production machinery independent of the
Phase 1 prototype:

- **Model:** typed term, pack, environment, instance, creation and signature IDs;
  fixed-key interners; persistent environment/creation chains; shared pack slices.
  A bare family, family contract view, application, component, dependent pack and
  known empty pack remain distinct. Constant IDs are an evaluator integration
  boundary, not a second machine-integer evaluator.
- **Binding:** fixed positional slots and earlier-formal defaults, then one pack
  slot; one argument per primary formal. The same admission callback handles
  defaults and supplied elements. Captured families never auto-apply; authored
  scalar module actuals retain default-based auto-application.
- **Expansion:** the kernel handles forwarding, elementwise substitution, zip,
  index access and unknown lengths. The source adapter handles forwarding,
  elementwise expansion, zip and concatenation by resolving the authored pattern
  with an environment overlay, without reparsing or changing its category.
- **Family matching:** H2 length/kind/constraint checks and reversed nested-family
  matching; formal-side completion precedes application to the supplied family.
  Contract views survive forwarding through another family formal.
- **Deduction/ordering:** sequence prefixes and trailing shared tails; repeated
  captures compare interned identities. Candidates own their captures. Duplicate
  registration hashes alpha-normalized patterns. Ranking checks both directions
  once per unordered matching pair; that quadratic matching-candidate dimension
  is the plan's documented exception. Successful pattern/actual pairs are memoized
  during one match, preventing exponential walks of shared term DAGs.
- **Source registration:** authored specialization nodes acquire their own collected
  scopes/bodies without constructing fake syntax. Registration checks family kind,
  owning file, arity, shape and deducibility. Selection uses those scopes and
  environments. Dependent member paths replay after deduction, while ordering
  compares their first-order structure (P0-1 rule 2). Primary public formals remain
  available after selection (P0-1 rule 3); selected-body failures do not try the
  primary as a fallback.
- **Resolution:** the native CST uses the shared `declarations::references::spine`
  view, lexical bindings, declaration scopes, imports and visibility. Alias,
  query, signature, member and selection state is memoized or cycle guarded;
  active resolution frames also guard re-entry through selection replay.

Two supporting core additions avoid new scans: indexed lexical lookup caches
successful and absent bindings along scope chains, and source-specialization
discovery indexes declaration owners before walking the trees. Cache invalidation
replaces the map on name mutation, releasing its old capacity instead of repeatedly
clearing a large retained allocation. A regression scales defaults which all name
the first formal: it previously required quadratic prefix-chain walks.

The new source adapter exceeds 1,000 physical lines after formatting. The operator's
end-of-development splitting rule applies; this is an interior development milestone,
not the end of the cycle. Do not work on the separately assigned rust-split tool bug.

## Evidence

New Rust tests:

- `native/resolver/tests/templates.rs`: structural identities, binding/defaults,
  unknown lengths and hard excess arity, H1, H2, zip/indexing, repeated captures,
  ordering, normalization, resource errors and matching a shared DAG;
- `native/resolver/tests/template_sources.rs`: authored forwarding/concatenation,
  nested zip, scalar-versus-captured family behavior, defaults/transparent aliases,
  nested lexical captures, imports, visibility after memoization, pending packs,
  source specialization selection/ambiguity, primary public formals, declaration
  errors, P0-1 dependent-path ordering, cycle/budget cleanup and selected-body errors.

Counter checks cover binding/expansion (256/1,024), registration and instance
identity creation, nested terms (256/1,024), source specializations (64/256),
and first-formal default lookup (256/1,024). Peeling 10,000 distinct elements in
the kernel uses zero pack-element interning comparisons. Pairwise ordering checks
its documented `m*(m-1)/2` comparison count separately. These do not establish
all of R2 or production depth acceptance.

Fresh core regression parity:

1. Lane `.venv/Scripts/python.exe -B tools/core_parity.py capture
   target/rust-takeover-01a19126/programs.json`: **1,458 distinct programs**.
2. Reference dumps generated by `tools/core_parity.py dump` (0 raised).
3. The new `native/resolver/examples/core_parity.rs` replays the capture directly
   against this checkout's Rust library, without installing a wheel.
4. `tools/core_parity.py compare`: **1,458 compared, 0 differ**.

Generated evidence stays under the ignored member `target/rust-takeover-01a19126/`.
This is core collection/linking parity, not full template/report/graph parity.

## Required continuation, not yet accepted behavior

This was the first milestone's remaining-work list. The continuation below records
subsequent functional closures; it does not claim Phase 3 or gate completion.

Phase 3 is **not complete** and no entry point should be switched on this evidence.

1. Connect the evaluator's exact constant identities and typed value admission.
   Source literals, arithmetic, value-expression pattern replay, `Pattern...[I]`,
   `pack_length` and `pack_element` are not connected yet. The source adapter raises
   `E_CONSTANT_UNSUPPORTED` for those services; the kernel indexing tests alone
   are not source-language acceptance. Builtin registration/shadowing is pending.
2. Complete candidate transactions and causal substitution evidence. Successful
   dependent-path replay works; failures currently propagate conservatively.
   Full immediate-context rejection, independent-error validation, selected-body
   barriers and all report logs still need the Phase 4 substitution service.
   Matching guarded candidates raises `E_CONSTANT_UNSUPPORTED` until condition
   evaluation is connected.
3. Close H2 constraint proof and surface checks against the exact language contract:
   the kernel currently compares constraint term IDs. Token-identical constraints
   and normalized guard identities must be checked against the reference,
   including differing formal declaration/occurrence order. Complete nested
   family deduction/admission and every templatable declaration kind.
4. Preserve per-use provenance and substitution evidence alongside structural IDs,
   including shared provenance slices for pack tails. Source diagnostics currently
   have positions, but capture-site notes and exact message/report parity have not
   been established. Do not put use-site metadata into semantic term identity.
5. Complete discovery/registration of specializations nested inside selected
   specialization bodies. Recheck concrete applications that were deferred while
   templates were open; an unresolved pack recipe is retained rather than empty,
   but the general rechecking driver is not finished.
6. Wire `tools/template_parity.py` to production answers and measure differences
   per implemented feature set. Its existing capture code was preserved. No
   template semantic parity total or full report parity is claimed here.
7. Measure production stack frames and test all R4 paths through 65,536 and the
   exact positioned budget boundary. Current guards count internal resolution
   frames too; they are not the final public semantic-depth accounting. Kernel
   nested-term tests and small-budget source tests are not the required depth gate.
8. Finish Phases 4–7 (conditions/concepts, composition/checks, lazy graph adapter,
   entry points/depth option, route retirement and docs) under the approved plan.

Gate 0's recorded performance **go** remains distinct from its pending formal
review. P0-1 language decisions are in the updated Phase 0 log. No new Gate 0,
Gate A, B or C verdict was issued here. Use the approved dual review process at
the actual settled gates; this unfinished milestone is not such a gate.

## Continuation: exact values, source indexing and ordered formation

The takeover continued after the initial checkpoint. `garns_values` now exposes
the pre-existing value/error/NFC code and has a new `evaluate.rs` and tests. The
pre-existing `value.rs`, `error.rs`, `syntax.rs`, `nfc.rs`, generated tables and
generator were preserved. The values manifest now uses the workspace's existing
`serde_json` dependency at runtime; the resolver depends on the plan's values
crate. No new third-party package beyond the pre-existing dirty lockfile was added.

The evaluator implements exact arbitrary-sized integers, NFC strings, homogeneous
typed lists, comparisons, supported arithmetic, Boolean precedence/short circuit
and H6 constant list indexing. Hosts supply reference and extension resolution.
An independent-subtree validation pass checks reachable closed siblings after a
dependent failure. Per-evaluation syntax/expected-type memoization prevents that
pass from repeatedly evaluating closed subtrees. This still needs full evaluator
parity and scoped causal-substitution verification before Phase 4 acceptance.

The resolver now interns evaluator constants and uses their exact type identities.
Source `Pattern...[I]`, `pack_length` and `pack_element` are connected, with builtin
shadowing and pending indices/lengths. Indexing forms only the selected element of
an elementwise pattern. Consecutive indices process only their new reference
segments; consumed packs do not re-enter the next index. Builtins consume shared
argument segments without flattening long sequences merely to count or index them.

A regression exposed premature scalar formation: `Values[Integer, []]` could not
use the earlier type formal, and `Next = N + 1` stayed pending after N bound. This
was fixed by one shared binder schedule (`binder.rs`) with structural and source
hosts. Source inputs distinguish written syntax from captured pack slices. Written
fixed arguments/defaults form after earlier slots bind, while captured elements
never re-enter formation. Binding-prefix environments extend one leaf at a time;
they do not copy accumulated bindings. H2 views retain their contract environment.
An empty-list default may defer its element identity until its earlier type formal
binds; a raw empty-list pack capture is `E_PACK_ELEMENT_UNTYPED`.

Dependency metadata on pack terms uses backing-array prefix counts, so testing
each peeled tail for dependence costs O(1), without re-walking all its elements.

Additional evidence at this stage:

- A combined pure-Rust suite run passed **87 tests** at the source-indexing
  checkpoint (29 pre-existing resolver, 28 source, 17 kernel, 12 values, one
  syntax). Subsequent scalar/default and admission tests have also passed in
  focused runs; do not mistake the earlier count for the final suite count.
- Source tests cover typed empty lists and H6 indexing; equivalent identities
  across indexing spellings; family/application distinction; builtin shadowing;
  positioned pack-index failures; pending lengths; scalar/captured value admission;
  dependent default typing; and no retroactive empty-list typing in a capture.
- Recursive peeling with `pack_element` scales materialized-element counts at
  64/256. A 256/1,024-element pattern index forms one element in either case.
- The preserved `tools/template_parity.py` capture ran **788 Python tests, with
  0 failures and 0 errors**, recording **28,460 outermost resolutions** in the
  same 1,458 programs. **25,381** records touch only Phase 3's feature set;
  contextual replay still needs binding/active-frame/speculation reconstruction.
- `prepare-plain` prepares all **1,701 context-free Phase 3 queries** in 778
  programs (out of 1,745 context-free and 28,460 total). The native replay example
  and comparison retain unavailable/error rows in the denominator. A Rust smoke
  test checks bound identity emission and retention of a missing-scope outcome.
  Native semantic mismatch totals are a work-in-progress measurement, not a GO.

Remaining work still includes contextual/report/graph parity, exact diagnostics
and use-site provenance, causal transactions/barriers, guarded concepts and all
composition/entry-point work. This is ongoing functional development. The separate
rust-split tool fix remains outside this task, and no switchover or acceptance
claim has been made.

## Diagnostic hold and finite closure assessment — 1 November 2026 (Sydney)

New implementation is on hold at the operator's request. Preserve the current tree;
do not resume, redesign, discard changes or commit without further direction.

**Assessment: local technical convergence is demonstrated; end-to-end Phase 3
convergence is not established.** The implementation has closed concrete semantic
and complexity failures, but the work had not been controlled by a complete,
phase-specific acceptance ledger. Continuing to discover causal cases is not an
adequate substitute for that ledger. Pausing for assessment is warranted. There is
no demonstrated requirement to abandon the architecture, and no broad redesign is
authorized by this hold.

### Safe state and evidence

- Lane: `D:\projects\limbo\garns-wz-variadic`; member: `garns`; Rust commands ran
  under `garns\native`.
- Root HEAD: `b49b11f9d5de69e60658ecdca8ac6b565bd65242`; member HEAD:
  `dd0e87ab9b744e5c688dda2b33d04b69a5ca505b`. Implementation, tests and the Phase 3/4
  logs are dirty/untracked. They are not represented by those HEADs alone. Nothing
  was staged, committed, pushed, merged, installed or switched over.
- The final hold verification passes **140 Rust test methods**, including the runner
  for **140 intentionally written golden results across ten fixtures**. Clippy
  completes with warnings. Fresh completed replay has **0/1,458 core differences**
  and **1,662/1,701 context-free template-query matches**. All processes launched for
  that verification have completed.
- Read-only `git diff --check` reports whitespace/line-ending findings in modified
  tracked files. No formatting or cleanup was performed during the hold.
- The latest addition was condition-outcome proof reuse for single guarded
  selections, candidate semantic-environment retention, and selection decoration of
  successful name-alias results. It compiles and passes the existing full suite, but
  its new guarded-selection paths have **no dedicated new acceptance cases yet**.
  Passing regression tests is not proof that that feature is complete.
- Ignored evidence: `target/rust-takeover-01a19126/`. `pause-state.json` and the pause
  manifests identify the preserved source state. The 100-file Rust/test/Cargo/grammar
  manifest has SHA-256
  `261e33daa4300aa649bbc3258ec9fb7e816ef85c96f87dfefe5ac99c58d7c545`.
  Full logs are `rust-tests-latest.log`, `clippy-latest.log`, `rust-core-latest.jsonl`,
  `plain-rust.jsonl` and `plain-differences.jsonl`. Generated evidence is not committed.

### Controlling Phase 3 map

The authority is RustResolver-ImplementationPlan-DRAFT.md section 5, Phase 3,
with the retained D/H language rules. Phase 4 explicitly owns evaluator,
conditions and concepts. Phase 5 owns composition/checks; Phase 6 owns the public
graph, entry points, reports and depth option. Gate A covers Phases 2–3.

| Phase 3 requirement / rules | Implemented and exercised | Remaining Phase 3 closure evidence |
|---|---|---|
| Fixed-first/rest binding; D2, H1 | Shared binder schedule; ordered defaults; empty packs; scalar auto-apply versus captured-family non-application; captured elements consumed without re-formation | Audit the complete scalar/captured admission matrix; actual family name and capture-site note in the H1 diagnostic; declaration checks independent of use |
| Syntax-shape classification and receiver dispatch; H3, D7 | Bare/applied families, aliases, ordinary members/brackets, constants, typed empty lists, family views | Union/optional type-expression formation; defined runtime call/list/catalogue rejection diagnostics; a filed per-templatable-kind matrix rather than assuming category mapping proves H5 |
| Direct/elementwise/zipped/concatenated expansion; D3 | Known empty/one/many sequences, shared tails, lexical planning, length errors, indexing consumed segments | General pending-to-concrete rechecking; partial binding/recovery when another expansion or prefix-dependent operand fails; explicit coverage of all required pending receiver/default combinations |
| Registration, deduction and ordering; D2/D4 | Several sequence captures, repeated variables/tails, duplicate normalization, nested source registration, ordinary multi-candidate ordering/ambiguity, dependent-path replay, primary public formals | Complete declaration-time P0-1 rules, including errors with no create/use; audit seven D4 rows and independent empty/one/many bindings; complete template-only speculative-state invariants |
| One family satisfies relation, formal-first completion and ordering; H2 | Reversed nested signatures, exact constraint spelling, defaults, variadic contracts, result surfaces, applied family-formal deduction | File every H2 worked row and pending completion case; close causal admission/result-contract seams needed by Phase 3 consumers; distinguish later ownership/policy semantics from the template contract |
| Explicit pack indexing and builtins; D5 | Ordinary and causal known selection, shadowing, family/application identity, range/type failures, one-element formation and shared-segment counting | Complete cross-form result/diagnostic/pending matrix; all Phase 3 pending rechecks and immediate-substitution cases; later concept/condition contexts remain Phase 4 integration tests |
| Consumption and representation; D6/D8/H1 | Canonical semantic IDs separate from per-use provenance; persistent use environments; virtual pack/list views; shared scalar/captured admission; structural module surfaces | Pending use-pack recipes, exact capture notes, type/constraint/selected-component coverage and fail-closed cases. Public Pack graph views and ownership-dependent services are later-phase integrations, not already accepted here |

D1 grammar is in the recorded Phase 1 checkpoint, and Phase 2 collection/linking
retains zero core differences. Neither substitutes for template acceptance. D7 adds
no qualifier syntax; typed versus untyped empty-list cases exist. H5's final
every-templatable-kind acceptance is not proven by the current source tests.
H6 constant indexing is implemented in the pulled-forward evaluator, but its full
every-constant-context matrix belongs with Phase 4 integration. Public Pack views
belong to Phase 6. The Phase 2 log's `E_PACK_DEFAULT` discrepancy remains recorded:
the approved grammar rejects a pack default during parsing, while the language plan
also lists a semantic code. Do not quietly change the grammar to reconcile that.

### The 39 context-free differences, classified

This is a source/code-based triage, not a feature-completion percentage. The harness
labels records by instrumented Python calls; a Phase 3 label does not prove that a
resource/role/composition dependency is absent. Keep all rows visible.

| Class | Count | Query indices | Finding and owner |
|---|---:|---|---|
| Current-phase classification defect | 1 | 1780 | `optional[X]` is sent to constant evaluation and rejected. H3 type-expression formation is missing |
| Current-phase constraint-constructor representation defect | 2 | 17036, 17056 | `row(R)` cannot be classified. The symbolic constructor representation is a Phase 3 boundary defect; full policy-signature compatibility is Phase 5 |
| Missing replay projection / acceptance artifact | 23 | 1514, 1520, 1632, 1634, 1638, 1646, 1650, 1660, 1667, 1673, 1676, 1683, 1690, 1695, 1703, 1710, 1712, 1748, 1768, 1774, 1783, 17369, 17948 | Open dependent member results are retained, but parity.rs does not emit the reference's dependent identity. This does not prove their later concrete replay correct |
| Replay identity projection defect | 1 | 6431 | Selected world kind and arguments agree; the projection flattens primary plus candidate lookup bindings, while the reference emits only the selected body's identity bindings. Fix/filter the projection and separately verify semantic binding availability |
| Later-phase component/resource/role dependency | 9 | 509, 532, 16930, 16954, 17099, 17117; 16760, 16781, 16800 | Six target results through component/surface constraints and three owner-specific IdentityRole constraints. Requires Phase 5 ownership/resource services; the generic unavailable marker is not evidence of semantic correctness |
| Later-phase universal role dependency | 2 | 21540, 21551 | `resource.IdentityRole` is missing. Phase 5 role/owner semantics |
| Later-phase inheritance/body validation dependency | 1 | 26603 | Source is `specialize module F[Text] inherits Missing {}`. Rust returns the selected argument; Python reports the missing inherited name. This is Phase 5 inheritance validation, distinct from P0-1's Phase 3 declared-kind/arity rule |
| Authorized expected difference | 0 | — | None of these 39 has been justified by an approved R8/P0-1 exception |

Totals: **3 current-phase defects, 24 replay/projection gaps, 12 later-phase
dependencies, zero authorized expected differences**. The projection gaps are
current acceptance blockers, not 24 proven semantic defects. Classification may
change if a projection reveals an underlying mismatch. Also triage the **35
separately retained setup-diagnostic programs**; they have not all been shown to be
approved expected differences. Contextual queries, graph walks and reports are not
covered by this context-free comparison.

### Pulled-forward scope and architectural interaction

Necessary bridges into Phase 4 were exact constants/type admission, D5 index
expressions and H6, and the immediate-context failure seam required by D5 and P0-1.
Those are demonstrated dependencies. Completing all Boolean guard compositions,
recursive concepts, guarded/multiple-candidate provenance and the full evaluator
was **not** a requirement to finish every Phase 3 item first. Treating that entire
Phase 4 service as a precondition for Gate A was an implementation sequencing choice
by the agent, not a new operator requirement. Full graph/report parity and public
65,536-depth CLI acceptance are likewise later gates; production stack remeasurement
before Gate A is explicitly required by the Gate 0 checkpoint.

The plan requires interned identities, separate per-use provenance, causal failure
rules and nonquadratic work. The particular six evidence facets, persistent use
environments, lazy structural links and canonical proof recipes are engineering
choices. They should be reviewed as choices, not promoted into language authority.
Golden source/expected examples and retaining direct identity/position/complexity
tests follow the operator's testing direction.

Observed interactions requiring focused review:

1. `matching.rs` decides deduction/ordering on semantic terms; `capture_patterns.rs`
   follows matching structure again to construct use causes. It does not select a
   different body, but the two traversals can drift. Supported disagreements fail
   closed; equivalence has not been proven over the full input space.
2. Normal condition-result memoization and causal condition/guard recipes are
   separate caches. Canonical marker tokens are abstracted into input paths and
   instantiated against each caller. Same-instance soft/hard reuse and several
   growth regressions pass; all cache/boundary combinations are not accepted yet.
3. Successful interface validity is still too coarse for support under NOT and mixed
   IMPLIES. Those cases are explicitly restricted. This is a known missing proof
   contract, not evidence that all language operators require separate ad hoc rules.
4. Capture/default metadata, result surfaces, body barriers and speculative effects
   cross these interfaces. The newest guarded-selection proof path lacks dedicated
   acceptance tests. It must not be called complete because the regression suite is
   green.

Hypothesis to assess: repeated edge-case work is partly caused by an incomplete
semantic-outcome/use-proof interface and duplicated matching traversal. This is a
design-review question, not a demonstrated architectural failure or permission to
rewrite it.

### Ordered closure path, if the operator elects to resume

1. Freeze this snapshot and file a requirement-to-test ledger for the Phase 3 rows
   above. Mark Phase 4/5/6 integrations separately; do not silently enlarge Gate A.
2. Close H3 type/constraint/runtime classification and P0-1 definition-time
   kind/arity/type-cycle validation, including programs with no create/use and exact
   source diagnostics.
3. Close pending expansion/application/index/family-default rechecking and D6 use
   representation, including independent sibling failures. Preserve form-once
   consumption and shared slices.
4. Complete the Phase 3 H2/D8/H1 admission and diagnostic matrix, and the D2/D4
   registration/ordering matrix. Record explicit Phase 5 service dependencies rather
   than implementing all composition during this step.
5. Repair the 24 replay projections, resolve the three current-phase rows, classify
   all setup diagnostics, and require zero **unexplained Phase 3** differences while
   preserving the original denominator and later-phase rows. Add contextual
   template-only replay where required; defer full graph/report comparison to its
   planned gate.
6. Collect reachable R1/R2 work evidence, remeasure production template stack use and
   boundary diagnostics, freeze the review tree, and run the required Gate A dual
   review. The full all-path/public-option R4, full-suite R5/R6 and Phase 7 switch
   remain later acceptance work.

The causal/proof service has a finite proposed endpoint: exact formation/admission
outcomes, all required selection outcomes, correct Boolean propagation, body/resource
barriers, pending replay, and rollback of observable speculative effects. It is
**not yet demonstrated closed**. It should have a separate Phase 4 ledger instead of
being an unlimited prerequisite for the Phase 3 ledger.

What is shrinking: concrete unsupported source/index/family/capture cases and
specific measured growth failures have been removed; the earlier context-free
checkpoint moved from 42 differences to 39. What is not shown shrinking: the last
several refreshes remain at 39, full current-phase acceptance holes were not counted
against a fixed ledger, and production depth/report/graph coverage has not been
established. More passing tests alone does not establish convergence.

Gate status: Phase 2 is recorded complete; Gate 0 has a performance GO with formal
dual review still pending. Gate A has not been opened or accepted. No B/C verdict,
release or switchover exists for this implementation.

Options for the operator: keep the hold for a focused proof-interface review; resume
only the finite Phase 3 closure list with explicit Phase 4 seams; or deliberately
reprioritize Phase 4 against its own ledger. None authorizes a broad redesign by
default. Await the operator's direction.

## Continuation: reference identity and family deduction

Named `type` declarations now retain their authored declaration/application
reference, separately from the canonical comparison identity used by deduction.
The canonical interner stores child IDs and shared pack slices; repeated capture
and non-deduced replay compare canonical IDs. The phase-scoped reference adapter
projects the authored reference. Tests distinguish `Named = Integer` from its
underlying type while matching both, including nested applications. Applied name
aliases and the full graph facade still need their separate reference projection.

H2 constraint proof now interns exact token sequences. Semantically identical
aliases with different constraint spelling no longer pass the conservative proof.
Family pattern variables retain their nested signatures, use `satisfies` during
matching and ordering, and normalize signatures without formal-name identities.
Source tests cover incompatible signatures, family-versus-application capture,
signature ordering, and exact constraint proof. Guard duplicate keys use pattern
occurrence order rather than the specialization header's declaration order.

Specialization registration now discovers nested candidates in their own lexical
body scopes. Each body indexes only its newly collected declarations. A 64/256
body work-counter test checks linear discovery, and an authored nested pack-peeling
test checks separate enclosing bindings. Open applications defer selection and
dependent member lookup until their arguments bind. Deduced values use the shared
admission service without re-formation; missing candidate defaults form in order.

Verification at this checkpoint:

- The full pure Rust suite (`garns_resolver`, `garns_values`, `garns_syntax`) passed
  **105 tests**: 29 earlier resolver, 44 source templates, 17 kernel, two query
  replay, 12 values and one syntax test. No ignored/failing tests in this run.
- Fresh core replay after these changes: **1,458 programs, 0 differences**.
- The unchanged context-free template denominator remains **1,701 queries**:
  **1,659 match, 42 differ** (35 unavailable projections, six diagnostics, one
  identity/outcome). Setup diagnostics are separately retained for 37 programs;
  these are not a global-report comparison. The tool also counts unexpected query
  rows as differences without reducing the count of matched expected queries.
- Clippy completed. Existing prototype/value warnings remain, along with argument
  count and return-type complexity suggestions in new code; no compile errors.

This remains an implementation checkpoint, not Phase 3 completion or a review
gate. Full causal substitution, condition/concept evaluation, module-surface
admission, per-use provenance, contextual/report/graph parity, production depth
measurements and later plan phases remain required.
