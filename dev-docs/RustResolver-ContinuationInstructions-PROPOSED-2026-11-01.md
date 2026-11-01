# Proposed Rust resolver continuation instructions

Date: 1 November 2026, Australia/Sydney.

Status: **PROPOSED for operator adoption.** Creating this document does not lift the implementation hold. Once adopted with authorization to resume, it supplies the work order and completion criteria for the continuation. It does not change the language, reduce the approved feature scope, or substitute for a formal review gate.

## Objective and controlling documents

Complete the approved Rust resolver and full variadic implementation while preserving its external contracts and satisfying R1–R8. First repair the demonstrated causal-correctness and environment-growth defects, establish finite Phase 3 acceptance, and reach Gate A. Then complete the remaining approved phases and gates.

Keep the existing interned semantic identities, separate per-use provenance, shared pack slices, reusable evaluator, pure Rust resolver boundary and ordinary recursion unless a concrete experiment demonstrates a necessary change. The current evidence does not justify restarting the resolver.

Apply the following authority order:

1. The operator's explicit instructions, including any decision adopting or amending this proposal, and applicable repository rules.
2. [RustResolver implementation plan](RustResolver-ImplementationPlan-DRAFT.md), its retained language authorities, and the approved [Phase 0 decisions](RustResolver-Phase0-Log.md#L159).
3. This continuation's work order and acceptance controls, once adopted, within those requirements.
4. Review recommendations and observed reference behavior as evidence, not as independent authority to change the language or scope.

This proposal combines the [targeted repair review](RustResolver-ConvergenceReview-2026-11-01.md) with the [second convergence review](RustResolver-ConvergenceReview-20261101.md). It adopts the former's reproduced defects and interface/environment repair direction, and the latter's proposal for a concrete causal-rule table and contextual measurement. It does not adopt a completion-date prediction, infer that all remaining work is small, or reopen the approved requirement for full variadics because older exploration documents omit packs.

Python observations are the compatibility reference subject to approved differences. They are not a complete specification of new variadic behavior. Preserve direct semantic, identity, diagnostic and complexity tests alongside replay.

## Scope and operating rules

The implementation worktree is `D:\projects\limbo\garns-wz-variadic`, member `garns`; Rust commands run in `garns\native`. Read the current root/member instructions before resuming. Use `gwz` for workspace-wide status and structural operations.

When this continuation is adopted, the immediate repair and Gate A packages may change:

- `native/resolver`, including its declarations/template interfaces, source tests, invariant tests, examples and synthetic golden fixtures;
- narrowly required `native/values` outcome/validity adapters and `native/syntax` borrowed-CST interfaces for existing approved behavior, with a concrete failing case and an existing-interface feasibility check before expanding into those components;
- `tools/template_parity.py`, narrowly scoped additional capture/replay/comparison helpers, and tests for that tooling;
- the relevant development logs, acceptance ledgers and documentation under `dev-docs`.

The immediate packages treat the Python semantic implementation, grammar, parser/PyO3 boundary, public graph API, backends and third-party dependencies as reference-only. Exercise their existing supported interfaces first. If a demonstrated defect there blocks a current requirement, file the failing example, impact and smallest necessary scope change before changing that component. State the exact files/components being changed at the start of each package. Later approved phases have their own implementation boundaries under the original plan; state each boundary before starting that phase.

Do not install or upgrade tools, repair the separately assigned `rust-split` tool, change workspace structure, add dependencies, revise public contracts or silently weaken a language requirement as part of these packages. A preference for an internal representation does not establish a prerequisite for those changes.

Preserve unrelated dirty and untracked work. Do not stage, commit, push, merge or install a replacement wheel merely to make the review state easier to describe. A later explicit authorization may permit those operations. The original plan's eventual local route switch remains in Phase 7, after the preceding gates and integration work.

Use synthetic examples. Store generated captures, benchmark output and snapshot manifests in the existing ignored evidence area. Commit-worthy content consists of reviewed tests, intentional expected results, implementation and documentation; do not import private schemas, old repository history or generated output into the tracked tree.

For new and modified C-style code, every control-flow body uses braces. Rust conditional sections use `cfg_if::cfg_if!` or enclosing platform modules; conditional attributes must not attach to isolated unbraced imports/declarations. Move attributes with their declarations. Prefer syntax-aware checks that also inspect disabled branches. Apply the established end-of-development file-splitting rule at the end of the cycle, not as an unrelated prerequisite in the middle of a repair.

Proceed autonomously within the adopted scope. Ask for a decision only when an actual requirement ambiguity, necessary scope expansion or gate blocker prevents progress; continue independent authorized work meanwhile.

## Work order and parallel work

| Stage | Deliverable | Dependency and permitted parallelism |
|---|---|---|
| 0 | Current snapshot inventory and fixed acceptance ledgers | First; reconcile the actual worktree before relying on review line numbers |
| 1 | Reproduced F1/F2/F3 tests and bounded causal decision table | Starts after inventory; table and reproduction work may proceed together |
| 2 | Correctness containment and exhaustive facet projection | F1/F3 reproduce first; does not wait for exhaustive Python tracing |
| 3 | One authoritative selection result and its causal projection | Uses the bounded table; first prove a small vertical slice |
| 4 | Indexed binding-prefix repair | Independent of most selection work once F2 reproduces; coordinate edits to shared environment code |
| 5 | Contextual capture and replay for the current-phase causal cases | A small feasibility slice can run alongside stages 3–4; full replay is not a prerequisite for containing confirmed defects |
| 6 | Complete Phase 3 requirements and explain all current-phase differences | Depends on the necessary repaired services and current-phase evidence |
| 7 | Production Windows measurements, outstanding Gate 0 review and Gate A | Freeze a reproducible review object after the relevant checks pass |
| 8 | Remaining Phases 4–7 and Gates B/C | Follow the original plan; retain separate phase ledgers and the repaired contracts |

Do not turn full Phase 4 Boolean/proof completion or replay of all 28,460 historical records into an unstated Gate A prerequisite. Conversely, a current Phase 3 requirement is not passed merely because its dependency is labeled Phase 4. Implement the necessary seam, or keep that Phase 3 requirement and Gate A open.

## Stage 0 Establish a stable starting point and finite ledgers

1. Inspect the current worktree and preserve its contents. Record HEADs, dirty/untracked files, and content hashes for the actual reviewed source. A commit ID alone is insufficient for this WIP.
2. Compare it with the held state in [Phase 3 closure assessment](RustResolver-Phase3-Log.md#L226). Review-era member HEAD was `dd0e87ab9b744e5c688dda2b33d04b69a5ca505b`; do not assume that the surrounding dirty tree is still identical.
3. Create `dev-docs/RustResolver-Phase3-Acceptance.md` and `dev-docs/RustResolver-Phase4-Acceptance.md`, unless an equivalent ledger already exists, in which case update that one. Use stable case IDs and keep completed rows visible.
4. Create `dev-docs/RustResolver-CausalContract.md` for the bounded decision table and its agreed vocabulary. Keep engineering choices separate from language requirements.

Each acceptance row records: controlling rule/decision; owning phase; concrete source shape; expected value or exact diagnostic and position; required pending/recheck behavior; named test or replay record; state; evidence location; and closure condition. Valid states are passed, failing, unimplemented, unverified, or blocked by a specifically named service. A blocked row is not a passed row.

Include all Phase 3 rows from the closure assessment: fixed/rest binding and admission; H3 classification; expansions; declaration-time registration/deduction/ordering; H2 family completion; D5 indexing; D6/D8/H1 use representation; and the applicable R1/R2 requirements. Include programs with no create/use where declaration-time validation is required.

Preserve the replay totals and categories: 1,701 context-free queries, the recorded 39 differences and 35 setup-diagnostic programs. Record new review failures separately. Do not shrink denominators, remove unsupported rows, regenerate expected output to match Rust, or change a requirement to make a row pass. New cases should cite a requirement or the invariant they expose.

## Stage 1 Reproduce defects and define the causal cases

Add the complete synthetic sources from the targeted review to direct tests before changing the implementation. Use the existing source/session helper where appropriate.

| Case | Baseline defect | Required final behavior |
|---|---|---|
| F1 | Adding a second provably inapplicable specialization changes an independent missing-member error into successful outer fallback | Both variants, and candidate-order permutations, produce the same hard `E_MEMBER` at the authored missing-member access |
| F2 | Two groups of distinct earlier defaults produce 16× causal lookup work for 4× input | Correct result and bounded construction, semantic lookup, causal lookup and retained-state growth under R1/R2 |
| F3 | A family-signature proof uses general value evidence instead of type evidence | The fixed-signature missing-member example stays hard; each evidence facet is projected to its matching property |

Use both source-level and direct invariant assertions. A temporary unsupported-service result may contain F1 safely while the complete proof is being built, but it does not satisfy F1's final behavior or complete multi-candidate support.

The causal table must describe the Phase 3-reachable operations first. For each row, identify:

- the operation and property actually inspected: kind, type/signature, value/equality, sequence shape, interface validity or member selection;
- the semantic outcome: success, candidate rejection, pending obligation or hard failure;
- the permitted source of dependence and a contrasting closed/independent case;
- the immediate-interface or selected-body boundary and diagnostic origin;
- the expected effect of repeated calls, caller changes and pending-to-concrete binding;
- the controlling approved rule and a concrete example/test.

Distinguish type from payload, length from element value, and successful validity from failure. The existing six facets are an implementation vocabulary, not six language axioms. Keep a distinction if the semantics requires it; do not remove it because a finite Python recording lacks a case that uses it.

Use the approved causal principle as the starting point: only an actual-argument-dependent failure in an allowed immediate context may reject a candidate. Independent errors, reached selected-body errors, ambiguity, cycles, resource failures and unsupported semantic services retain their hard behavior. Mandatory independent-sibling validation still applies after a dependent failure.

Record broader NOT, mixed IMPLIES, recursive concepts and other Phase 4 compositions in the Phase 4 ledger. Do not claim them complete from a few positive examples, and do not require their entire cross-product before correcting the already demonstrated Phase 3 seams.

## Stage 2 Contain incorrect behavior and unify facet projection

In `templates/argument_uses.rs`, remove the assumption that aggregate evidence from all actual arguments is a valid explanation for primary fallback when several candidates exist. Use the actual rejection decisions. Where those decisions are not yet representable, report the existing explicit unsupported condition and keep the capability open in the ledger.

Centralize projection of an argument-use facet and use an exhaustive match in every consumer:

| Facet | Property |
|---|---|
| Value | `evidence` |
| Kind | `kind_evidence` |
| Type | `type_evidence` |
| Validity | `validity_evidence` |
| Shape | `shape_evidence` |
| Member | `member_evidence` |

Replace the catch-all mapping in `capture_uses.rs`; keep guard and capture consumers consistent. Test each property using distinct evidence tokens, then run F3's source case. Do not fix hard/soft behavior by widening a diagnostic-code whitelist or tagging every supplied argument as causal.

Exit evidence: F3's intended diagnostic passes; F1 no longer silently succeeds; existing boundary tests pass; any remaining unsupported F1 path is explicitly marked incomplete and proceeds to stage 3.

## Stage 3 Make causal explanations follow authoritative decisions

Use a shared semantic outcome and canonical cause recipe as the working design. Prototype the smallest supported slice before extending it: the current single-candidate behavior, the F1 multiple-rejection fallback, and F3's fixed family-signature decision.

The authoritative operations should retain their explanations where they make their decisions. This includes deduction, ordered defaults, admission, non-deduced replay, guard evaluation and ranking. Recording only `Store::deduce` is insufficient. Re-running those operations later to infer their causes recreates the current drift.

The internal record must make these distinctions available without prescribing a particular public API or Rust enum:

| Part | Required information |
|---|---|
| Selection outcome | Primary, selected specialization, pending, no implementation, ambiguity or hard failure |
| Bindings | Selected semantic environment, captures and the input paths supplying them |
| Decision causes | Sufficient facts responsible for this outcome, including candidate rejection and relevant admission/guard/ranking decisions |
| Failure boundary | Argument formation, immediate interface or reached body; intrinsically hard failures retain that classification |
| Diagnostic origin | Stable definition/source anchor and any per-use positioning requirement |
| Deferred work | The obligation and semantic inputs required for concrete rechecking |

For primary fallback, justify every rejected candidate. Within a rejected candidate, retain its decisive sufficient failure, not every successful or unused operand visited beforehand. Continue required independent-sibling validation separately; choosing a rejection witness is not permission to skip a hard error.

Reuse the existing interned `InputPath`, recipe interner, evidence DAG, shared binder schedule, capture slices and lazy projection machinery. Record capture paths while deduction succeeds. Make `selected_context_use` consume the retained result rather than independently rededuce selection. Migrate one supported subset at a time; the old proof walk can temporarily serve as a comparison oracle, but must not override the authoritative semantic result.

Canonical recipes may contain semantic identities, property paths and shared recipe IDs. They must not contain a previous caller's token, `UseId` or fully positioned caller diagnostic. Instantiate them through the current caller's use environment and boundary. Include semantically significant modes in semantic cache keys only where those modes affect the result; keep caller-specific interpretation in the use layer. Preserve authored-reference identity separately from canonical comparison identity.

Count recipe construction, projection, cache work and retained storage. Do not copy full environments or prior causes at each recursion level, expand a shared DAG into a tree, or replace a shared pack tail with a fresh array.

If this vertical slice cannot preserve semantics, caller separation and measured growth, record the counterexample and revise the contract before adding more syntax adapters. An alternative structure is acceptable if it satisfies the same invariants and requirements; a preferred representation must not become an invented language requirement.

Required closure cases for the current-phase subset:

1. No candidates, one rejection, several rejections, one viable specialization, several viable candidates with a unique winner, ambiguity and no implementation.
2. Decisive supplied input versus decisive closed input with an unused supplied sibling; fixed declared type/signature versus varying value.
3. Add/remove/reorder a candidate provably inapplicable to the call; replace an argument unused by the decisive failure with another valid argument. Neither transformation may change unrelated hard/soft classification.
4. Written scalar/default versus already formed captured element; empty, one-element and many-element packs; shared tails and nested constructor captures.
5. Non-deduced success, mismatch, pending result and hard body failure; deferred applications/expansions/family completion/indexing rechecked when concrete.
6. Same semantic instance through distinct callers, soft then hard and hard then soft, repeated warm/cold calls, distinct capture sites and nested immediate contexts. Preserve caller positions and cleanup.
7. Selected-body error, ambiguity, cycle, budget exhaustion and unsupported service remain hard; failed work does not become a successful cached answer.

Full Phase 4 Boolean composition uses the same contract but closes against its own ledger. A required Phase 3 interaction must still be implemented and tested before Gate A.

## Stage 4 Repair first lookup of binding prefixes

Use the F2 source generator in the targeted review. Preserve its two groups of defaults so each second-group default first looks up a different earlier formal. Test direct application and application inside a probe.

Inspect these existing seams before selecting a replacement:

- `binder.rs` already accumulates earlier bindings in a hash map;
- `SourceBinding::default` resolves source through `self.bound` instead of that map;
- `SourceBinding::assigned` appends one-binding semantic and causal prefix nodes;
- formal constraints and nested family signatures also consume those prefixes;
- `Store::binding`, `Uses::binding` and lazy causal projection determine actual lookup behavior.

Run a small feasibility experiment for indexed lookup of the evolving immutable prefix. A binder-local index is sufficient only if recursive source/default/constraint resolution consistently sees the correct prefix and cache identity. A persistent index beside existing parent/owner/local-layer metadata is another option. Choose the smaller route supported by the experiment; do not add a dependency or implement a repository-wide environment redesign without demonstrating necessity and obtaining any required scope authorization.

Preserve earlier-only visibility, caller scope for written actuals, shadowing, local-layer meaning of `Store::bindings`, immutable environment IDs, separate use provenance, explicit-use precedence over projected fallback, and binding-specific lazy decoration. Do not collapse equal terms' uses, mutate a published environment ID, flatten every prefix, eagerly decorate all bindings, or re-form captured elements.

Add semantic lookup accounting equivalent to causal `environment_steps`. Count index updates/node visits, cache/index entries and copying/decoration work, not only logical lookups. Retain the repeated-symbol test and add distinct present/absent symbols, oldest/nearest bindings, nested shadowing, and decoration before/after extension.

Run the plan's 256/1,024 total-formal sizes and the reproduced 512/2,048 total-formal case. A fourfold increase in a linear dimension must stay within the existing 4.5× work and 6× coarse timing bounds. If a chosen permitted complexity model has a different expected growth, document it explicitly under the plan; do not silently change the test threshold. The present quadratic behavior has no output-driven justification.

Exit evidence: F2 keeps the correct result; the observed sixteenfold lookup/state growth disappears in both routes without moving equivalent work into construction; visibility, identity and provenance tests remain green.

## Stage 5 Measure causal behavior with contextual replay

Extend the existing parity tooling or add a narrowly scoped companion. Keep the Python semantic source and approved baseline unchanged. Instrument through wrappers or supported hooks, restoring them after capture. Record the exact reference revision and approved expected differences; do not silently make a new recording the baseline.

First prove feasibility on a small synthetic set: one permitted dependent rejection, one independent hard failure with an unused dependent sibling, the same semantic instance under different caller contexts, and one nested boundary. Use existing-language examples supported by Python for this pilot; new variadic reproducers retain their separate language-rule acceptance tests. Prefer replay from the source operation that establishes the context. If direct contextual reconstruction is needed, demonstrate that it preserves binding uses and boundaries rather than reconstructing only semantic term identities.

Capture enough information to explain and reproduce each relevant rejection decision:

- stable source/construct location and enclosing root request;
- candidate identity and the permitted lexical/semantic bindings;
- relevant per-use input origins and immediate/body boundary nesting;
- the facts/operands consulted and the observed rejection permission;
- resulting semantic outcome, diagnostic origin and relevant observable effects;
- stable correlation between events in nested requests.

Normalize process-local tokens, identities and ordering deterministically. Do not compare a Rust proof DAG byte-for-byte with Python's internal sets. Compare representation-independent outcomes, hard/soft/pending behavior, relevant source diagnostics and the dependencies required by the approved rule. Keep reference observations separate from normative expected behavior; investigate disagreements rather than treating every Python detail as a new requirement.

Use these observations to fill and test the causal decision table. Trace success and failure where needed to explain behavior; recording only calls that return false may miss successful-validity causes required by negation. New variadic combinations still require synthetic acceptance and invariant tests because the pre-variadic reference does not supply their full oracle.

Before implementing broader replay, record the selected current-phase record IDs, required context categories and reasons for excluding or assigning other records to a later phase. Do not select only cases the first implementation can already replay. For Gate A, replay and classify the Phase 3-owned contextual cases. Keep unsupported/missing/error outcomes in the denominator, retain setup diagnostics, and assign genuinely later-phase records to named ledgers. Do not demand completion of every historical contextual record before Gate A, or claim that passing the current 1,701-query subset establishes the causal service.

Validate the instrument itself: the reference's semantic results must be unchanged by instrumentation, repeated recordings must be deterministic, and a deliberately changed synthetic comparison row or dropped record must make comparison fail. Do this in a focused tooling test without altering the real baseline or reference semantics. Keep the wider Phase 4 contextual corpus visible as its own completion measure.

Exit evidence for the current-phase replay package: every selected record has a retained outcome; its required semantic/diagnostic behavior matches the approved expectation or an explicitly approved difference; the chosen context categories include caller changes, nested boundaries and pending rechecks where the ledger requires them; and determinism/sensitivity checks pass. A selected case still marked unsupported or unverified leaves its requirement open. Expansion beyond that fixed inventory must name the additional requirement it serves.

## Stage 6 Close Phase 3 against the fixed ledger

Close the existing gaps using their actual rule and source evidence, not by treating a successful kernel test as source-language acceptance:

- H3 union/optional type expressions, constraint constructors such as `row(R)`, runtime call/list/catalogue rejection and exact diagnostic behavior;
- definition-time kind/arity/type-cycle and specialization validation, including programs without a create/use;
- all specified expansion forms and independent failure recovery; pending applications, packs, indices and family defaults rechecked when concrete;
- H2 signature/admission/result contracts and formal-first completion, plus H1/D8 scalar-versus-captured behavior and capture-site diagnostics;
- D2/D4 registration, deduction and ordering examples, with independent empty/one/many sequence cases and no declaration-order tiebreak;
- D5 cross-form result/identity/diagnostic behavior, builtin shadowing and immediate-context cases;
- D6 use representation and the reachable nonquadratic work requirements.

Map the specified worked examples to existing equivalent tests before declaring them absent based on spelling or variable-name searches. Add missing cases intentionally. Routine observable examples may use the existing golden runner; exact causes, identities, positions, cleanup and complexity remain direct tests. Do not add a bless mode that turns current Rust output into expected truth.

Repair the replay projections and distinguish an adapter gap from an underlying semantic defect. The hold's accounting is **23 missing dependent projections plus one identity projection**, totalling 24 projection gaps, alongside three current-phase defects and 12 later-phase dependencies. Classify all 35 setup-diagnostic programs against approved behavior. Preserve every row and any new mismatch revealed by a projection repair.

Keep the `E_PACK_DEFAULT` grammar/diagnostic discrepancy filed. The approved grammar currently rejects that form during parsing; do not change grammar to manufacture the semantic diagnostic without a language decision.

Exit evidence: every Phase 3-owned behavior has passing evidence; all current-phase differences are resolved or are explicitly approved expected differences; only explicitly later-phase integrations remain open, with the relevant Phase 3 contracts tested. A named dependency is not an exemption from a current requirement.

## Stage 7 Establish production feasibility and complete Gate A

Keep prototype measurements, the review's one Mac production-alias probe and final production acceptance distinct. The current helper's fixed stack reservation and a higher configured semantic budget do not establish a safe relationship between the two.

Measure reachable production template paths on Windows using the intended stack-sizing rule and supported build configuration: scalar and parameterized aliases/member references, pack peeling, non-deduced replay and implemented guarded/proof paths. Include success, rejection and cleanup. Record input depth, the semantic-budget convention, internal frame counts, stack growth, work, time and diagnostics.

Use isolated child processes for potentially aborting boundary probes. Exercise the plan's required depth sizes and over-limit behavior as each path becomes available. Ensure the budget diagnostic occurs before stack exhaustion. Account for recipe construction/projection and nested services in the stack measurement. If a production path exceeds the margin, reduce frame cost or adjust and remeasure the factor within the approved recursive approach; do not claim prototype evidence covers it.

Run the appropriate complete Rust tests and phase-scoped comparisons after focused repairs pass. Broaden or repeat testing when changed interfaces, failures or unresolved risks justify it; avoid repeated full runs whose only purpose is increasing the milestone count.

Complete the outstanding formal Gate 0 dual review under the approved process. Its recorded performance GO and this continuation do not substitute for it. Then freeze a reproducible Gate A object, including the exact uncommitted content if no commit is authorized, and run the planned peer-blind Consistency and Safety reviews.

Apply the plan's P0–P2 blocking policy and maximum two remediation rounds per gate. If blockers remain after those rounds, stop broad implementation, report the exact blocking requirements and evidence, and propose the smallest plan/scope correction. Do not begin an unlimited third sequence of fixes under a renamed milestone.

Gate A closure requires its actual Phase 2/3 obligations, not full public CLI/report/graph acceptance or all future Phase 5 recursion paths. Keep those later obligations explicit.

## Stage 8 Complete the remaining approved phases

After Gate A, continue within the original approved plan and stated phase boundaries:

1. **Remaining Phase 4:** finish the causal table and contextual corpus for evaluator/conditions/concepts, including successful interface validity, NOT, mixed IMPLIES, recursive concepts and remaining admission/result proofs. Apply the same shared decision contract and measured-growth checks.
2. **Phase 5:** implement composition, ownership/creation, inheritance and the remaining promoted checks. Before publishing observable speculative effects, classify which effects commit, roll back or remain harmless immutable memoized facts. Implement and test the plan's required transactional behavior at the point those effects are introduced; do not defer actual leakage until reports exist.
3. **Phase 6:** complete the lazy graph adapter, expression views, Python facades, validator/analyzer/CLI/report compatibility and public depth option. Run full baseline report, graph and analyzer comparisons with only the approved differences. Complete all applicable depth paths and per-path diagnostics. Submit Gate B over Phases 4–6.
4. **Phase 7:** perform the approved local switch-over and documentation/test updates, retaining the Python promoted resolver as a test oracle through Gate C. Complete Gate C against the full acceptance section, then remove that oracle and the retired candidate implementation as specified by the plan. Recheck affected acceptance after removal. Do not describe the resolver as complete or release-ready before the gate evidence and authorized retirement are complete.

If a phase needs a component change outside its stated boundary, first test the supported route and demonstrate why the requirement cannot be met there. Keep unrelated discoveries in a findings record with evidence, impact, suggested change and whether they actually block the current deliverable.

## Progress reporting and completion discipline

Update dated, append-only log sections after meaningful closures or discoveries. Correct summaries without erasing historical evidence; do not insert an old checkpoint after a newer closure statement without clearly dating it. Report test methods, golden query results, replay queries and setup-diagnostic programs as separate quantities.

Each checkpoint should answer:

- Which fixed requirement/case IDs changed state, and what evidence closed them?
- What remains failing, unsupported, pending or unverified in the current package?
- Did any scope, assumption, reference version or acceptance criterion change, and under whose authority?
- What is the next bounded deliverable and its observable exit condition?

Do not estimate completion from lines written, green test counts or time between test runs. Do not call an unsupported-service result a passed feature. Do not hide a failing current-phase row by moving it to a later ledger. If a new case reveals a missing distinction, connect it to an existing requirement and revise the contract deliberately before extending adapters.

The continuation is complete only when the original plan's final acceptance and Gate C are satisfied. The immediate evidence of convergence is narrower and measurable: the reproduced defects close, the fixed Phase 3 ledger shrinks without weakened criteria, contextual checks observe the relevant causal behavior, and production cost/depth measurements meet the approved bounds.
