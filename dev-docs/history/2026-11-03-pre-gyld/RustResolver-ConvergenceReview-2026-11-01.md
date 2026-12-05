# Rust resolver convergence review and targeted repair proposal

Review date: 1 November 2026, Australia/Sydney.

Status: detailed feedback on the held implementation. This is an informal architecture review, not Gate A acceptance. The requested change is this document only; implementation remains on hold.

## Assessment

Retain the Rust resolver foundation, but revise the selection/proof boundary and environment lookup strategy before continuing broad feature work. Interned semantic identities, separate argument-use provenance, shared pack tails, the pure Rust crate boundary and ordinary recursion remain useful foundations. The review found no demonstrated need to discard them.

The strongest architectural concern is that ordinary matching makes a semantic decision and a second traversal reconstructs the causes of that decision. The two paths support different cases. A reproduced primary-fallback defect shows that their disagreement can silently accept an invalid program. A second defect shows inconsistent interpretation of type evidence. These are concrete reasons to tighten the interface rather than continue adding isolated proof adapters.

A separate source-level probe demonstrates quadratic environment lookup on a valid, flat template header. The current memoization strategy does not satisfy the approved complexity requirement for first lookups of many distinct earlier bindings.

Convergence is plausible after these bounded corrections and a fixed acceptance ledger. It is not established by the current test totals or context-free parity figure. The remaining work includes substantial authorized resolver redevelopment, not only variadic syntax and binding.

## Scope and requirement provenance

The reviewed worktree is `D:\projects\limbo\garns-wz-variadic`, member `garns`, on `gianni@ZT-Magenta`. Source references below are relative to that member. Line numbers describe the reviewed snapshot and can move during later edits.

The review covers `native/resolver`, its interactions with `native/values` and `native/syntax`, relevant tests, and the resolver/variadic plans and logs. Python behavior, graph contracts, backends and external dependencies are reference-only. No source changes, dependency changes, commits, installations or route switchovers were performed on the Windows worktree. Synthetic probes and a temporary source copy were used outside the workspaces.

| Basis | What it authorizes or establishes |
|---|---|
| [RustResolver implementation plan](RustResolver-ImplementationPlan-DRAFT.md), sections 1–3 | Operator-approved resolver redevelopment, retained external contracts, R1/R2 complexity requirements, R3 parity, R4 depth, R5 determinism and variadic acceptance |
| [Phase 0 decisions](RustResolver-Phase0-Log.md#L159) | Only failures depending on actual arguments may become a false probe; declared kind/arity failures are hard; other listed language decisions remain controlling |
| [Variadic implementation plan](VariadicTemplates-ImplementationPlan-DRAFT.md), retained D/H rules | Language behavior and acceptance cases, subject to the Rust plan's explicit replacements |
| [Gate 0 checkpoint](RustResolver-Gate0-Checkpoint.md#L105) | Production stack remeasurement is required before Gate A; prototype measurements do not settle production stack cost |
| [Phase 3 closure assessment](RustResolver-Phase3-Log.md#L226) | Current hold, incomplete acceptance, phase ownership and the retained replay denominator |
| This review | Reproduced findings and recommended engineering changes. A decision record, persistent index or any particular internal type is a design proposal, not a new language requirement or authorization to implement |

The requested deliverable is this feedback document in `garns/dev-docs`. A later implementation brief should identify the exact resolver components it will change. Discovery of an issue in another repository or infrastructure component does not authorize changing it.

## Reviewed state and verification

The member HEAD is `dd0e87ab9b744e5c688dda2b33d04b69a5ca505b`; workspace HEAD is `b49b11f9d5de69e60658ecdca8ac6b565bd65242`. Substantial Phase 3 and Phase 4 implementation and tests are modified or untracked, so those commits alone do not identify the reviewed source. The hold's source manifest identifies 100 Rust/test/Cargo/grammar files with SHA-256 `261e33daa4300aa649bbc3258ec9fb7e816ef85c96f87dfefe5ac99c58d7c545`.

The independent review copied 140 selected source, test and documentation files to a temporary directory. Their bytes were checked against the Windows worktree again after verification; none had changed. The temporary source snapshot also remained unchanged. The proof reproduction copy was restored and checked against the same reviewed files after its isolated diagnostic experiment.

Verification performed during this review:

- `cargo test --locked -p garns_resolver -p garns_values -p garns_syntax` passed all **140 test methods** on the Mac source copy. This includes one runner over the **140 intentionally authored golden query results**; those are separate counts.
- Two source programs differing only by one inapplicable specialization reproduced finding F1 below.
- A generated valid source program at three sizes reproduced finding F2 with operation counters.
- A family-signature example reproduced the current result in F3. An isolated one-arm change confirmed that the facet mismatch changes its outcome; that experiment was reverted in the temporary copy.
- A production `Session` resolved a chain of 65,535 scalar aliases on the Mac; a larger chain returned a clean depth-limit diagnostic.

The hold records **0/1,458 core differences**, **1,662/1,701 context-free template-query matches**, and **35 separately retained setup-diagnostic programs**. Those full replay comparisons were not independently rerun in this review. The 39 template differences are classified in the closure assessment as three current-phase defects, 24 projection gaps and 12 later-phase dependencies. None is an approved expected difference. The new review probes are additional evidence, not a reduction of that denominator.

## Confirmed findings

### F1 Primary fallback can hide an independent error

Priority: **P1 correctness**. Status: reproduced on the unmodified reviewed implementation.

[argument_uses.rs:250](../native/resolver/src/templates/argument_uses.rs#L250) joins the evidence of all supplied arguments. At [line 278](../native/resolver/src/templates/argument_uses.rs#L278), the code obtains a selection-specific proof if a specialization wins or there is exactly one registered specialization. When multiple candidates exist and the primary wins, lines 291–295 use the aggregate argument evidence instead.

The following complete synthetic program is accepted, and `Test.A` resolves to `Integer`:

```garns
module Present {}
module Selected[...Xs] {}
specialize[module Head, ...Tail] module Selected[Head, Tail...] {}
specialize[value Head:Integer, ...Tail] module Selected[Head, Tail...] {}

module Choose[module M] {public alias Result = Integer}
specialize[module M] module Choose[M]
    requires supports(Selected[Integer, M].Key)
    {public alias Result = Text}

module Test {
    public alias A = Choose[Present].Result
    public alias B = Integer
}
```

Remove only the `specialize[value Head:Integer, ...Tail]` declaration. The same query then reports `E_MEMBER`, with message `Selected has no member Key`, positioned at the missing member.

Both specializations are inapplicable regardless of `M`: the first actual is the **type** `Integer`, while the candidates require a module and a value respectively. The primary is therefore selected independently of `M`, and it has no `Key`. Adding the second impossible candidate must not turn that hard error into a false probe and successful outer fallback.

The implementation currently borrows `M`'s substitution evidence, even though `M` cannot affect this selection. This contradicts the approved causal-failure rule and the invariant exercised by the existing unused-argument boundary tests in [probe_sources.rs](../native/resolver/tests/probe_sources.rs#L277).

Precise repair direction:

1. Remove the use of aggregate argument evidence as a substitute for an unavailable primary-fallback proof.
2. Obtain the primary-fallback cause from the same decisions that rejected every candidate. For this example, those causes are fixed kind mismatches at the first argument; the second argument is irrelevant.
3. If a decision's cause is not yet representable, retain an explicit unsupported-service error. That is temporary containment, not completion of multi-candidate semantics, and must remain visible in the acceptance ledger.
4. Add direct assertions that both source variants produce the same hard `E_MEMBER` at the authored member access. Reorder the two impossible candidates and repeat with warm caches. Add a genuinely dependent variant where a supplied argument can change selection and a false probe is appropriate.

This repair belongs at the semantic decision/use-proof boundary. Changing the diagnostic-code allowlist or marking every application argument as causal would preserve the underlying defect.

### F2 Distinct earlier defaults cause quadratic lookup

Priority: **P1 performance contract**. Status: reproduced on valid source, with operation counters.

The source binder appends a one-binding environment node after each formal in [source_binding.rs:261](../native/resolver/src/templates/source_binding.rs#L261). Default syntax is resolved through that prefix at [line 207](../native/resolver/src/templates/source_binding.rs#L207). [Store::binding](../native/resolver/src/templates/model.rs#L494) and [Uses::binding](../native/resolver/src/templates/uses.rs#L373) walk parent environments, caching `(environment, symbol)` lookups along the path.

Repeated queries for one symbol benefit from that cache. First queries for many different earlier symbols do not. The following Python generator defines the exact family of source programs used by the review; `n` is the number of formals in **each** of two groups:

```python
def default_probe(n):
    formals = [f"type A{i}=Integer" for i in range(n)]
    formals += [f"type B{i}=A{i}" for i in range(n)]
    return (
        "module Target[" + ",".join(formals) + "] {} "
        "module Choose[type T] {public alias Result=Integer} "
        "specialize[type T] module Choose[T] requires supports(Target[]) "
        "{public alias Result=Text} "
        "module Test {public alias A=Choose[Integer].Result}"
    )
```

Each program parses, links without core diagnostics and resolves `Test.A` successfully through the production `Session`.

| Formals in each group | Total fixed formals | Source bytes | Causal environment steps | Resolver frames |
|---:|---:|---:|---:|---:|
| 64 | 128 | 2,102 | 4,096 | 148 |
| 256 | 512 | 8,330 | 65,536 | 532 |
| 1,024 | 2,048 | 33,746 | 1,048,576 | 2,068 |

Useful source work grows approximately fourfold between the last two rows. Causal environment traversal grows sixteenfold. Each `B` default performs a first lookup of a different `A`, traversing approximately `n` prefix nodes. The lookup cache also gains quadratic numbers of entries. The semantic environment uses the same algorithm but currently lacks an equivalent traversal counter.

This is not the plan's output-driven-work exception: the source is flat and no combinatorial set of output types is requested. Existing environment tests that repeatedly request one present and one absent symbol exercise a favorable cache pattern and miss this input.

Precise repair direction:

- Give evolving binding prefixes indexed lookup for both semantic terms and argument uses. Preserve the immutable prefix identity used by session caches.
- Cover prefix-dependent constraints as well as default expressions: optimizing only `SourceBinding::default` leaves other consumers on the same ancestor-walk path.
- Retain parent/owner/local-binding metadata where it expresses lexical ownership or provenance. A lookup index can coexist with that metadata.
- Do not flatten or copy all earlier bindings after every assignment; that would move quadratic work into construction. Do not mutate the meaning of an existing environment ID; cached answers would then become stale.
- Count semantic and causal lookup work separately, including index updates, first lookups and allocations. A lower traversal count is insufficient if rebuilding the index costs quadratic work.

The implementation choice is discussed under Environment repair below. R1/R2 supply the required complexity outcome; this review does not mandate a new dependency.

### F3 Type evidence is interpreted inconsistently

Priority: **P2 correctness**. Status: source mismatch and outcome-changing reproduction confirmed; the expected hard result follows from the approved causal rule and declared signature, not a new Python-baseline comparison.

[capture_patterns.rs:89](../native/resolver/src/templates/capture_patterns.rs#L89) records `Facet::Type` for family-signature compatibility. [capture_uses.rs:153](../native/resolver/src/templates/capture_uses.rs#L153) handles only `Kind` and `Shape` explicitly and maps all other facets to general value evidence. [guard_proofs.rs:246](../native/resolver/src/templates/guard_proofs.rs#L246) instead maps all six facets separately.

Complete reproduction:

```garns
module Box[type T] {}
module Selected[...Xs] {}
specialize[module G[type T]] module Selected[G] {}
module Choose[module F[type T]] {public alias Result = Integer}
specialize[module F[type T]] module Choose[F]
    requires supports(Selected[F].Key)
    {public alias Result = Text}
module Test {
    public alias A = Choose[Box].Result
    public alias B = Integer
}
```

The reviewed implementation resolves `A` to `Integer`. In an isolated copy, making `Facet::Type` read `argument.type_evidence` changes the result to hard `E_MEMBER`. The temporary change was reverted.

The family formal's declared signature already establishes the compatibility used for selection. The implementation explicitly makes that type evidence closed in [reference_uses.rs:409](../native/resolver/src/templates/reference_uses.rs#L409). Substituting general value evidence invents a dependence on the particular supplied family and can soften the independent missing-member error.

Precise repair direction: place facet projection behind one shared operation and use an exhaustive match. The intended existing mapping is:

| Facet | Argument-use property |
|---|---|
| `Value` | `evidence` |
| `Kind` | `kind_evidence` |
| `Type` | `type_evidence` |
| `Validity` | `validity_evidence` |
| `Shape` | `shape_evidence` |
| `Member` | `member_evidence` |

Both capture and guard consumers should use it. Add a direct test with distinct evidence tokens for the six properties, plus the source example above. A wildcard mapping should not silently absorb a future facet.

## Targeted selection and proof contract

### Existing duplication

Semantic deduction in [matching.rs:128](../native/resolver/src/templates/matching.rs#L128) returns captures and deferred checks. Selection in [specializations.rs:627](../native/resolver/src/templates/specializations.rs#L627) handles multiple candidates and replays non-deduced checks.

The proof path then follows patterns again. It accepts exactly one registered candidate in [capture_uses.rs:34](../native/resolver/src/templates/capture_uses.rs#L34), rejects non-deduced selected checks in [capture_patterns.rs:131](../native/resolver/src/templates/capture_patterns.rs#L131), and has additional explicit boundaries for structural admission. Those unsupported cases are unfinished work. F1 establishes that the surrounding fallback logic is not consistently conservative.

The separate normal-result and causal-proof caches are not inherently a defect. Semantic identity can correctly be shared between callers whose source provenance differs. The review did not demonstrate a cross-caller cache leak. The problem is that the cached proof must describe the same authoritative decision, including rejection and fallback, rather than a partially equivalent reconstruction.

### Recommended record boundary

Have matching, admission, deferred-check replay and guard evaluation contribute canonical cause recipes while making the semantic decision. Selection returns an outcome record referencing those recipes. The use layer instantiates them against a caller's argument uses. A full chronological execution log is unnecessary and could itself create excessive storage or traversal.

Recording `Store::deduce` alone is insufficient. Defaults, admission, non-deduced replay, guard evaluation and ranking must contribute at the points where the source selector already performs them. Running those operations a second time to discover their causes would recreate the same interface problem. For each rejected candidate, retain a sufficient decisive rejection cause, rather than every successful or unused input inspected before it. This does not remove the separate obligation to validate independent siblings: a decisive dependent mismatch cannot hide a hard error elsewhere in the expression.

The following describes a proposed internal contract, not a prescribed Rust enum or an approved API change:

| Outcome | Information that must remain available to the use layer |
|---|---|
| A specialization is selected | Selected declaration/environment, captured bindings and their input paths, admission and guard outcomes, and the decisions establishing that the winner is uniquely selected |
| The primary is selected | Primary environment, applicable primary requirements, and sufficient reasons why every specialization is nonviable |
| Selection is pending | Unresolved obligations and the environment/input recipe needed to recheck them; no fabricated concrete choice or false probe |
| No implementation is available | The rejection decisions establishing the absence of a viable implementation, with the existing diagnostic policy |
| Selection is ambiguous | The existing hard ambiguity outcome; ordinary argument dependence must not convert ambiguity into candidate rejection |
| A hard failure occurs | Original diagnostic identity and source, plus its body/resource boundary; it must not be relabeled using unrelated caller evidence |

For each decision, distinguish the property actually inspected: category, type/signature, value, sequence shape, interface validity or member selection. Preserve successful validity evidence as well as failure evidence; negation can make a successful check relevant to a later false condition. This is why supporting NOT or mixed IMPLIES requires a complete result contract rather than merely catching more error codes.

Retain definition/source anchors and any per-use positioning requirement separately from the canonical cause. A cached semantic failure must not contain a previous caller's complete source-positioned diagnostic. The current six facets are engineering choices, not language axioms; if a supported operation requires another distinction, state and test that distinction explicitly rather than silently mapping it to general value evidence.

Use the existing interned input paths and recipe machinery where their contracts fit. Candidate matching can return capture paths and check recipes alongside captures. The authoritative selector can aggregate candidate decisions once. `selected_context_use` should consume that record rather than redo matching. Existing `capture_patterns` behavior can serve as a temporary comparison oracle for its supported subset, but should not remain an independent semantic authority.

### Invariants for the proposed boundary

1. Ordinary resolution and causal resolution agree on the selected declaration and semantic bindings for the same concrete semantic input.
2. A primary-fallback proof accounts for every candidate that was rejected. It cannot use all arguments merely because detailed rejection causes are missing.
3. Evidence is sufficient for the outcome it explains. An irrelevant argument or an impossible added candidate cannot change a hard error into a soft rejection.
4. Canonical recipes contain semantic input paths and properties, not a caller's immediate-context token, source occurrence or `UseId`. Instantiation supplies caller-specific evidence and positions.
5. Semantic cache keys distinguish all inputs and operation modes that affect the outcome. Preserve relevant lexical/owner environments and registry state; do not broaden cache reuse solely to reduce work.
6. Warm and cold cache paths have equivalent results and diagnostic boundaries. Reusing a semantic result must not reuse another caller's substitution permission.
7. Shared subproblems, pack slices and recipes remain shared. Replaying a recipe must not expand a shared DAG into a tree or copy every tail.
8. Selected-body failures, ambiguity, cycles, budget exhaustion and unsupported services retain their existing hard behavior. Pending evidence is not closed evidence, and unavailable proof is not successful proof.
9. Speculative semantic work does not publish losing-candidate observable effects. Pure immutable interned objects may remain cached if they cannot alter visible outcomes.

The ninth invariant is already required by the plan. The current substitution object manages tokens and body boundaries; it is not by itself a general rollback transaction. No existing observable-state leak was reproduced in this review. Define the publication/rollback contract before adding later graph, creation and report effects, without treating all Phase 5 implementation as a prerequisite for this repair.

### Incremental implementation sequence

If implementation is resumed, use small steps with independently reviewable behavior:

1. Add F1 and F3 reproductions as direct source tests, and centralize exhaustive facet projection. Contain unsupported primary-fallback proof paths explicitly while their complete behavior remains open.
2. Define the outcome/recipe contract for unguarded matching and primary fallback. Record causes in the existing authoritative deduction walk and preserve capture input paths. Demonstrate equivalence on the already supported subset before retiring duplicate proof traversal there.
3. Extend the record through non-deduced replay, admission and guard decisions. Reuse existing canonical recipe nodes; preserve distinctions between a failed check, a pending check and a hard failure.
4. Compose candidate decisions into selection outcomes, including multiple rejected candidates and the reasons for choosing a unique winner. Complete corresponding causal paths before removing their explicit unsupported markers.
5. Add successful validity and Boolean proof composition under the separate Phase 4 ledger. Do not convert full Phase 4 completion into an unstated Gate A prerequisite.

The shared decision record is the recommended design direction. An alternative implementation is acceptable if it proves the same invariants and meets R1/R2. Removing duplicate semantic traversal is the recommended remedy for the demonstrated drift, not a separate language or acceptance requirement. This review has not implemented or benchmarked the replacement interface.

### Selection closure matrix

These are proposed acceptance cases for the repair, derived from the existing language rules. Their phase ownership should remain explicit.

| Case | Required observable result |
|---|---|
| F1 with one or two impossible candidates, in either order | The same hard missing-member error at the authored member access |
| Add an irrelevant candidate to a valid existing selection | Same selected body, bindings and diagnostics, absent a genuine newly introduced ordering ambiguity |
| A supplied argument genuinely changes candidate viability | Correct selection change; only an allowed dependent immediate-context failure becomes a false probe |
| No candidates match and the primary exists | Primary selection with rejection causes sufficient to explain fallback |
| No candidates match and no implementation exists | Existing no-implementation behavior with correct causal permission and source |
| Two viable incomparable candidates | Hard ambiguity; no successful fallback |
| Non-deduced check succeeds, mismatches, remains pending or reaches a hard body error | Four distinct outcomes; no blanket conversion to nonviability |
| Same semantic instance through a formal and a written closed expression | Same semantic result, independently correct soft/hard evidence |
| Repeated query after a failure, and different query order | No leaked active state or caller evidence; stable diagnostics |
| Replace an argument unused by the decisive failure with another valid argument | Unchanged hard-versus-soft classification |
| F3 with a fixed declared family signature | No value dependence substituted for closed type evidence |
| Captured scalar, empty pack, nonempty pack and shared tail | Preserved identity, capture provenance and form-once consumption |
| Successful support under NOT and mixed IMPLIES | Correct successful-validity causes and Boolean composition under the Phase 4 ledger |
| Selected body failure, resource limit or cycle | Original hard failure and cleanup, never fallback |

Retain direct assertions for exact diagnostic codes/positions, semantic identity, evidence facets and work counters. Closed-result goldens remain useful for routine examples but cannot establish all of these invariants.

## Environment repair

The shared binder already maintains a hash map of earlier bindings in [binder.rs:38](../native/resolver/src/templates/binder.rs#L38). The structural binding host consumes it, while `SourceBinding::default` ignores that parameter because source formation resolves through environment IDs. This is an existing seam worth testing before introducing a broader storage redesign. Source formation also supplies expected types, family completion, diagnostics and per-use causes; substituting only the final term through the existing map is not a demonstrated repair. Prefix-dependent formal constraints and nested family signatures enter through [source_binding.rs:564](../native/resolver/src/templates/source_binding.rs#L564), and lazy causal fallback lookup enters through [guard_projection.rs:73](../native/resolver/src/templates/guard_projection.rs#L73).

Two bounded approaches are reasonable:

| Approach | Feasibility obligation before adoption |
|---|---|
| An indexed active binding prefix, shared by recursive default and constraint resolution | Show that every relevant lookup sees the correct earlier-only prefix; nested resolution and memoized queries must not observe a mutable environment under an unchanged ID. Indexing only the outer default handler is insufficient |
| A persistent lookup index associated with each immutable semantic/use environment | Demonstrate bounded updates and first lookups without copying earlier bindings. Preserve shadowing, parent ownership and lazy causal decoration; index maintenance must be included in counters |

Prefer the smaller approach that passes those checks. Neither requires a dependency change merely by being proposed. Keep captured arguments on the existing form-once path; the optimization must not reinterpret already formed pack elements.

In particular, preserve these behaviors:

- An earlier default or constraint can see earlier bindings and permitted outer lexical bindings; it cannot see a later formal. Written actuals still resolve in their caller context.
- Equal semantic terms supplied at different source occurrences retain distinct use provenance.
- Shadowing selects the nearest applicable binding, including through nested family/default contexts.
- `Store::bindings` continues to mean the local layer used to construct applications. An index spanning ancestors must not silently change that interface to return every inherited binding.
- Decoration of an environment or shared pack is lazy. Looking up one binding must not decorate every binding or materialize every pack element. Only decorations belonging to that binding's inherited path apply; preserve the distinction between `decoration` and fallback `inherited` evidence.
- Explicit causal bindings continue to take precedence over projected fallback. A projected argument keeps its input path, evidence properties and current caller context.
- Missing-name lookups and positive lookups have comparable bounded behavior.
- Existing canonical term/environment relationships and memoized query meanings remain valid after a prefix extension.

Acceptance should exercise both direct application and `supports(...)`. Include the plan's 256/1,024 total-formal sizes, and retain the reproduced F2 sizes of 256/1,024 formals per group, which are 512/2,048 total formals. Also check distinct missing-symbol queries, nearest/oldest binding lookups, nested shadowing and decoration before and after extension. Count semantic lookup steps, causal lookup steps, index-node construction and retained entries. Preserve the plan's 4.5× work and 6× wall-clock limits for a fourfold increase, with any genuinely different expected-growth model documented under the plan rather than silently relaxing a test. No exception is justified by F2's present input.

The replacement is not accepted merely because `environment_steps` falls: counters must include the work moved into index creation, copying or decoration.

## Phase boundaries and evidence of convergence

The approved plan separates Phase 3 templates from Phase 4 evaluator/conditions/concepts, Phase 5 composition, and Phase 6 graph/entry points. Some evaluator and causal-substitution services are genuine Phase 3 dependencies. The entire Phase 4 Boolean/proof service is not automatically a prerequisite for closing every Phase 3 requirement.

The current 1,701-query replay is useful but cannot be read as an overall completion percentage. The source golden runner resolves public aliases and prints closed term/value summaries. It is not a public graph, analyzer or whole-program declaration-validation test. The 35 setup-diagnostic programs remain visible obligations even when an individual query succeeds.

Before further broad implementation, turn the closure assessment into a fixed ledger with these fields:

| Field | Content |
|---|---|
| Requirement | Existing D/H/R rule or explicit operator decision |
| Observable behavior | Source input and exact outcome, including pending/error behavior |
| Phase owner | Phase 3, Phase 4, or a named later integration |
| Evidence | A specific source test, invariant test, complexity test or retained replay row |
| State | Passed, failing, unimplemented, unverified, or blocked by a named service |
| Closure condition | The concrete evidence that changes the row to passed |

For Phase 3, retain at least the closure assessment's rows for fixed/rest binding and admission; H3 classification; expansions and pending rechecks; registration/deduction/ordering; H2 family completion; D5 indexing; and D6/D8/H1 use representation. Include declaration errors without a create/use and exact diagnostics where required. Map each currently known gap to a row rather than opening an unbounded general category of edge cases.

Keep all 39 replay differences visible. Repairing the 24 projection gaps does not by itself establish the underlying semantics; each revealed mismatch remains an obligation. Explain the three current-phase rows and the 35 setup-diagnostic programs. Preserve the 12 later-phase rows with their ownership rather than deleting them from the denominator. Contextual template replay should cover current-phase semantic bindings and substitution state; full graph/report comparison remains at its planned gate. A named dependency does not discharge a Phase 3-owned requirement: if that dependency prevents required Phase 3 behavior, Gate A remains open.

Useful progress is the closure of these fixed obligations, with unchanged acceptance criteria. More tests are evidence only when their relation to an obligation is clear. The logs' growth in examples reflects real work, but does not alone show the total remaining work shrinking.

## Production depth and stack verification

The production scalar-alias probe used `Session`, the ordinary parser/core pipeline and the existing sized-thread helper on the Mac. With a semantic budget of 65,536 and stack allocation for that budget plus a small syntax margin:

| Generated alias definitions | Observed outcome |
|---:|---|
| 4,097 | Successful resolution |
| 65,535 | Successful resolution, approximately 0.6–0.7 seconds including parsing and core construction |
| 65,537 | Clean `E_ALIAS_LIMIT`, approximately 0.6–0.7 seconds |

These are useful feasibility results for one production path. They do not establish the final public semantic-depth convention, bytes per level, Windows behavior or all recursive service combinations.

The source-test helper currently reserves stack for 8,192 levels while accepting a separate semantic limit in [tests/support/mod.rs:16](../native/resolver/tests/support/mod.rs#L16). Some focused tests pass a higher semantic limit but only generate 256/1,024 input levels. Their passing results do not verify the relationship between the advertised limit and the stack allocation.

Before Gate A, measure the production template paths already reachable on Windows: scalar and parameterized aliases/member references, pack peeling, non-deduced replay, and implemented guarded/proof paths. Record actual peak stack growth, relevant nesting/frame counts, work, time and limit-diagnostic behavior using the intended supported build configuration. Exercise rejection/cleanup as well as success. Keep future inheritance/creation paths assigned to their implementation phase; full all-path public R4 acceptance remains a later requirement.

The Gate 0 checkpoint also records that its formal dual peer-blind review remains outstanding. The performance GO and production remeasurement do not complete that review. Resolve the outstanding Gate 0 review under the approved process as part of the gate sequence; this informal feedback does not replace it.

Run potentially aborting stack-boundary probes in child processes. Use the real intended stack-sizing rule and a clearly stated mapping from generated input depth to the semantic budget. Verify the required small/deep sizes and positioned over-limit behavior as each path becomes available. If a measured production path exceeds the reserved margin, adjust and remeasure the factor or reduce frame cost under the approved recursive design; do not claim the prototype measurement already covers it.

## Recommended work packages

These are proposals for a subsequent implementation authorization, not a resumption instruction.

| Package | Intended changes | Completion evidence |
|---|---|---|
| Correctness containment | Tests for F1/F3, exhaustive shared facet projection, explicit unsupported handling where a primary-fallback proof is unavailable | No irrelevant argument can soften the reproduced error; existing suite passes; incomplete capability remains marked open |
| Selection outcome contract | Existing matcher/selector emits capture/check/cause records; use layer consumes them; duplicate proof traversal is retired incrementally | Selection closure matrix passes for each declared supported subset, including primary fallback, cache reuse and pending state; no speculative output leakage |
| Indexed binding prefixes | Semantic and causal lookup changes within resolver binding/environment machinery | F2 and distinct-symbol/missing/shadowing/decorated cases meet total-work bounds; immutable identities and earlier-default semantics preserved |
| Finite Phase 3 closure | Requirement ledger, current-phase classification/declaration/pending/admission gaps, replay projection and setup-diagnostic accounting | Every Phase 3-owned behavior has passing evidence; only explicitly later-phase integrations remain open, with relevant Phase 3 interface contracts tested; zero unexplained Phase 3 differences, with the original denominator retained |
| Production feasibility and review gates | Windows production stack/work measurements and the planned frozen review objects | Gate 0's production remeasurement obligation and outstanding formal dual review addressed; Gate A reviewed under the existing process, with unresolved later-phase work still visible |

The first package prevents known wrong behavior but does not complete the architecture. The selection and environment packages address demonstrated causes of recurring work and excess complexity. Later graph, report, ownership and publication/rollback integrations remain required by their existing phases. No backend, public API, external dependency, infrastructure or separate tool change has been demonstrated necessary by this review.

The recommended decision is to preserve the implementation and resume only against an explicit repair scope and finite acceptance ledger. The current evidence supports targeted correction; it does not support a restart, a release claim, or continuing unchanged until the remaining edge cases happen to stop appearing.
