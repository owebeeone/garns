# Rust resolver with variadic templates: implementation plan

Status: **approved by the operator in full, 31 October 2026** (the plan as of `ad0cc73`).
Phase 0 is recorded in RustResolver-Phase0-Log.md. Written in the `variadic` local lane.

**Amendments after the approval**, each also marked where it is made. Operator decisions
D-7 to D-11 are recorded in RustResolver-DecisionRequests.md; Gate 0 roots (G0-1 to G0-7)
and findings in RustResolver-Gate0-Verdict.md.
- `46c327e`, 31 October 2026, three lane amendments: `E_INHERITANCE_LIMIT` in R4; the
  Phase 0 canonicalization moved from the report into the harness and widened from five
  logs to eight; open decision 6 (P0-1). Ratified by the operator 1 November 2026
  (D-8 (1)).
- `3478d8b`, 31 October 2026: open decision 6 marked decided, recording the operator's
  P0-1 decisions of that day (RustResolver-Phase0-Log.md section 5).
- `dd0e87a`, 31 October 2026: the `garns_values` crate in section 4. Ratified by the
  operator 1 November 2026 (D-11).
- Gate 0 remediation, round 1, 1 November 2026: R3 and section 6's R3 bullet gain the
  decided P0-1 differences (operator decision D-8 (2)); the Phase 0 canonicalization
  narrows from eight logs to seven (D-7 (a), G0-4), and section 8 refers to it instead
  of restating it (D-8 (1)); R4 gains the stack-sizing rule (D-7 (a), G0-6) and the
  spawn-failure behavior (D-7 (a), Gate 0 Safety P3-5); section 4's Python boundary
  covers traversals of results (D-7 (a), G0-7); open decision 4 refers to the freeze
  record (D-7 (a), Gate 0 Consistency P3-6).
- G6AU continuation, 1 November 2026: D-12 through D-27 approved by the
  operator after the decision review. R3 below lists the added baseline differences;
  the Variadic plan and causal contract carry the precise language and phase rulings.
  Full Phases 4-7 still require the Gate A operator decision.

This plan replaces the Python implementation parts of two earlier plans:
- VariadicTemplates-ImplementationPlan-DRAFT.md: its **language rules stay the
  authority**; its implementation phases (section 4) and two-route requirements are
  replaced here;
- ResolverDepthAndPerformance-Plan-DRAFT.md: its **findings (section 1) stay the
  record** of why; its Python fix and depth steps are not pursued, except the
  reference fixes carried into Phase 0 below.

## 1. Decisions (operator, 31 October 2026)

1. **Redevelop the resolver in Rust.** It is a new design, not a line-by-line port. The
   Python resolver is the *behavioral* reference (existing tests and the harness
   baseline), not a code template.
2. **Full variadic from the first commit.** No feature flag, no stage without packs.
   The data model and algorithms are built for packs from the start.
3. **One route.** Only the promoted route is redeveloped. The candidate route
   (`module_collector`, `module_creation`, `module_structures`, `scope_class`,
   `module_policies`, `creation_*`, `instantiation_context`) is retired. Its useful
   ideas (frozen structures, explicit candidate rollback) inform the design.
4. **External contracts are kept**: the resolved-graph API, the expression syntax the
   backends walk, diagnostic codes and positions, the CLI and its report format.
5. **No quadratic algorithms** and **tests that prove it** (R1, R2).
6. **Depth by plain recursion** on a thread sized from the depth limit, with a depth
   counter (R4). No explicit-stack driver, async frames or stored-at-build workarounds.

## 2. Authorities

- **Language:** VariadicTemplates-DRAFT.md with its classification amendment, and
  VariadicTemplates-ImplementationPlan-DRAFT.md sections 2 (D1–D8, H1–H3, H6),
  3 (diagnostics), 7 (excluded by design) and 8 (unchanged behavior). Two changes:
  - **H4** is replaced by R4 below;
  - **H5** ("every kind, both routes") becomes "every templatable kind, in the one route".
  Wherever that plan says "both routes", read "the Rust resolver".
- **Existing behavior:** the Python promoted resolver at the Phase 0 baseline commit,
  through the unit and corpus suites and `tools/report_harness.py` recordings.
- **Findings:** ResolverDepthAndPerformance-Plan-DRAFT.md section 1 (depth limits,
  crashes, quadratic costs, recursion inventory, Python and Rust depth measurements).

## 3. Requirements

**R1. No quadratic algorithms.**
- No algorithm worse than O(n log n) in program size or instantiation depth, unless it
  is a **documented exception** (reason, bound, and a test of its expected growth).
- Every search uses hash sets or hash maps. No linear scan of a growing collection:
  no membership test on a list, no walk of the active-instance stack, no scanning a
  log for duplicates.
- **Interned identities.** Symbols, scopes, instances, argument terms (including packs
  and sequence terms), types and constant values get small integer IDs from interners
  (hash-consing). Equal structure gets the same ID, so equality and hashing are one
  integer comparison. Structural comparison happens once, at interning.
- Cost may grow with the work the program itself demands (for example, two packs of 10
  expanded into 100 distinct types). The implementation may not add its own factor on
  top: no re-scanning, re-resolving or comparing everything with everything where a
  lookup would do.
- Known pairwise checks are handled explicitly:
  - duplicate-specialization detection hashes each normalized pattern, so it is linear;
  - ambiguity checking among the candidates that match one application is pairwise by
    nature: a documented exception, bounded by the number of matching candidates.

**R2. Complexity tests.** Each dimension is scaled on its own, the others kept small:

| Dimension | Test sizes |
|---|---|
| Instantiation depth (each recursion path) | up to 65,536 |
| Pack length / number of arguments | 256 and 1,024 |
| Packs zipped or expanded together (output-driven) | output sizes 100 and 400 |
| Declarations in a program | 1,024 and 4,096 |
| Instances and creations in a program | 1,024 and 4,096 |
| Specializations per family | 64 and 256 |
| Nested argument terms (`Box[Box[…]]`) | 256 and 1,024 |
| Files in an import chain | 64 and 256 |
| Matching specializations for one application | documented exception; expected growth tested |

- **Work counters** are the primary check. In test builds, the resolver counts basic
  operations (lookups, pattern comparisons, interned terms, instances, frames entered).
  For a linear dimension, growing the size 4× may grow the count at most 4.5×.
- **Wall clock** is a coarse backstop: at most 6× for 4× the size.
- A documented exception is tested against its expected growth, so a worse regression
  still fails.
- These tests run in the normal suite.

**R3. Parity on the existing language.** Every existing program behaves as in the
baseline:
- all existing tests pass unchanged, except the listed categories: retired candidate-
  route tests (Phase 0 inventory), tests that pin the old depth limits (they pass a
  small `--max-template-depth`), the R8 correctness fixes, and the dated operator
  differences listed below;
- `report_harness.py compare` reports 0 differences against the Python baseline on
  every promoted-route call, resolved-graph walk and analyzer report, except the listed
  R8 differences and the dated operator differences below. The baseline is taken after the
  Phase 0 report canonicalization, so results that record work done rather than
  outcomes cannot differ merely because the Rust resolver repeats less work.
  Candidate-route recordings are not compared; that route is retired.
- **Decided P0-1 differences, listed like R8** (amended 1 November 2026, operator
  decision D-8 (2)): the P0-1 rules the operator decided (RustResolver-Phase0-Log.md
  section 5) whose expected outcome differs from the `2382018` baseline. In that
  original record rules 1 and 4 kept the promoted rule; the later causal-precision
  decisions D-9 and D-14 below record the affected differences explicitly.
  - Rule 2, equivalent dependent paths unify and ordering continues on the other
    arguments: the Python reference reports `E_SPECIALIZATION_AMBIGUOUS`; the
    carry-over fixture records the Rust expectation (`rust_expected_codes`).
  - Rule 3, a primary's `public` formal is a member of every instance: the Python
    reference reports `E_MEMBER`; the Rust expectation is likewise in
    `rust_expected_codes`.
  - Rule 5, a cycle of declared types is `E_ALIAS_CYCLE` at the declaration: `239197f`
    made the same change in the Python reference (`garns/frontend/semantics.py`,
    `templates.py`), so both resolvers differ from the baseline, on the two cyclic-type
    programs.

**Additional dated operator differences, 1 November 2026, G6AU.** The operator
approved the qualified decisions in RustResolver-DecisionRequests.md, not every
historical recommendation as originally worded. Only the following named behavior
classes are added to R3's exceptions; each still needs direct tests and an exact
Stage 5 record inventory. An unknown count is not permission to discard records.

| Decision | Expected difference from the reference | Completion evidence |
|---|---|---|
| D-9 | An independent failure stays hard even when Python carries an unused argument's token through the instance. | Count every affected existing-language record under the already approved causal rule. |
| D-14 | Family-admission kind/signature failures may reject when their decisive property genuinely depends on the current argument; fixed declared signatures remain closed. | Dependent/closed direct controls and the exact affected record count; later result-surface proofs remain Phase 4 P4-041. |
| D-15 | H2 nested family checks and family-pattern admission apply to existing scalar programs; typed value candidates register distinctly. Alpha-identical patterns/signatures plus identical normalized guards are duplicates; equivalent non-identical signatures tie at selection. | Tests for all four classes and affected existing-program counts. Guard normalization uses the supported token representation, not a new logical-equivalence evaluator. |
| D-20 | An unknown guard that can change selection keeps it pending instead of establishing a concrete winner or ambiguity. | The executed nested-family one-guard/opposite-guard cases, true/false rebinding, repeated queries and both query orders; enumerate affected reference records. |
| D-21 | A structural family mismatch reports its one E_FAMILY_SIGNATURE diagnostic, without the redundant E_CONSTRAINT recorded by Python for the same fault. | Direct single-diagnostic test, independent-sibling controls and affected-record count; D-14 still determines dependent rejection. |

D-16's receiver-dependent arity, D-19's exhausted-specializations code and D-22's
nominal intent admission repair reference parity rather than adding exceptions.
D-18 clarifies new indexing syntax. D-23 gives scalar and captured actuals the same
final provenance rule; complete diagnostics remain Phase 6 L-022. D-24 normalizes
internal event categories without requiring a second matching traversal; it cannot
hide independent validation. D-25 retains alias transparency. D-26 moves only named
subcases to their later owners, retaining their record IDs and counts. D-27 corrects
an example's module formals. D-12's containment is temporary incomplete behavior,
not a final accepted difference; D-13 interprets the incremental handoff numerator
without granting a Gate 0 verdict.

Variadic is additive: no existing test or corpus program uses `...`, `F[]`, family-
formal defaults or constant indexing (checked 31 October 2026). One test must stay as it
is: `module C[module Maker[]] {}` remains a parse error (empty formal header).

**R4. Depth.**
- One setting, `--max-template-depth N` (default 2\*\*16 = 65,536), on
  `python -m garns parse`, `check` and `analyze`, and a `max_template_depth` keyword on
  the Python entry points. It replaces the alias and concept limits (32) and the owned-
  creation limit (12). Each path keeps its diagnostic code, positioned at the recursion
  site, naming the limit and the option. Inheritance, which has no limit code today,
  gets `E_INHERITANCE_LIMIT` (lane amendment, `46c327e`, 31 October 2026; ratified by
  the operator 1 November 2026 (D-8 (1)); evidence: runaway inheritance growth hangs the
  Python reference, RustResolver-Phase0-Log.md sections 2 and 8). Zero, negative or
  non-integer values are usage errors before input is read.
- Resolution runs on a dedicated thread whose stack is sized from the limit and the
  measured stack cost per level, with margin. A depth counter raises the budget
  diagnostic before the stack can run out.
- **Sizing rule** (amended 1 November 2026, D-7 (a), G0-6): the reservation is at least
  the limit times the worst-case stack per counted level, plus margin. The worst case
  includes the deepest source-shaped nesting between two counted entries (bounded by the
  parser's `MAX_CST_DEPTH`, 128), and it is measured in debug and in release builds.
  The Gate 0 document (RustResolver-Gate0-Checkpoint.md, decision 3) records the
  measurement and the resulting reservation.
- **Spawn failure** (amended 1 November 2026, D-7 (a), Gate 0 Safety P3-5): if the sized
  thread cannot start, resolution returns `E_INTERNAL` with a message naming the
  reservation in bytes, the limit and `--max-template-depth`, with no panic and no
  abort. Platform assumption: a 64-bit address space with lazily committed thread
  stacks; an address-space limit below the reservation, strict overcommit or a 32-bit
  target gives that diagnostic. The option keeps no upper bound. The Cargo manifests
  declare `rust-version = "1.96"`, and a test pins the behavior on the toolchain that
  runs it.
- A stack overflow aborts the process in Rust, so it must be impossible by
  construction. A test drives every recursion path to the limit.
- Cycle detection uses instance identity: a request already in progress is a cycle.

**R5. Determinism.** Identical input gives identical output, run to run and machine to
machine. Anything that reaches output (diagnostics, selection trace, graph, reports)
uses insertion-ordered collections or explicit sorting. Unordered hash maps are used
only for lookups whose iteration order never escapes. No randomness anywhere.

**R6. External contracts.**
- The resolved-graph API classes in `resolved_graph/api.py` (`ResolvedGraph`, `World`,
  `Declaration` and subclasses, `Expression`, `Requirement`, `TargetAttachment`),
  implemented by an adapter over the Rust results.
- `resolve_garns`, `from_documents`, the validator, the analyzer, and the report
  schema `garns.frontend.v1`.
- The Python entry points keep their names and call shapes, including a
  `Resolver(documents).run()` facade, so the harness records the Rust resolver without
  changes.
- The expression syntax the backends walk (the PostgreSQL probe uses `boolean_chain`,
  `reference_spine` and `ExpressionVisitor`).
- Diagnostic codes, messages, positions and order.

**R7. Full variadic from the first commit.** No flag. Every rule in D1–D8, H1–H3 and H6
is implemented as the corresponding area is built, with its acceptance tests.

**R8. Correctness fixes**, each with tests and listed expected differences:
- recursion through member references resolves correctly at every depth (today it is
  wrong from depth 2);
- inheritance cycles are detected by instance identity, so terminating recursive
  inheritance is accepted and a true repeat is still `E_INHERITANCE_CYCLE`;
- no crash: a panic never escapes to Python. It becomes the existing `E_INTERNAL`
  diagnostic (already emitted by `validator.py` and `analyzer.py` for unexpected
  failures), and stack overflow is prevented by R4.

## 4. Architecture

- **Crates.** A Cargo workspace under `native/`:
  - `garns_syntax`: the existing table-driven parser runtime and its CST types, shared;
  - `garns_resolver`: the resolver as a pure Rust library (no PyO3), testable on its own;
  - `garns_values`: the compile-time constant evaluator (Phase 4, including H6), a pure
    library over `garns_syntax` that the resolver depends on. It is a separate crate so
    it can be built in parallel with Phases 2–3 (amended 31 October 2026 in `dd0e87a`;
    ratified by the operator 1 November 2026 (D-11));
  - `garns_python`: the PyO3 bindings, still building the single `_garns_native`
    extension and wheel.
- **Syntax.** The resolver consumes the Rust CST directly. Python dict CSTs are still
  produced for `parse`, for parity tests, and for the expression syntax the backends
  walk.
- **Data model.**
  - Arenas hold symbols, scopes and instances.
  - Interners give IDs to argument terms, types and constants. A term is one of:
    type, constant, module, bound module, family, component, concept value, **pack**
    (an ordered sequence of term IDs), dependent pack, or sequence pattern (fixed
    children plus an optional tail, D4).
  - Environments are interned binding vectors.
  - Instance identity is (declaration, environment ID, creation path, surface flag,
    role owner), all interned, matching today's `Ref.identity`. Separate creations stay
    separate instances (variadic plan section 8); the same instance reached twice
    compares as one integer.
- **Resolution.**
  - Ordinary recursive functions.
  - Memo tables keyed by (operation, instance or term ID, substitution mode): each
    instance is resolved once. This also removes Python's repeated alias expansion.
  - An in-progress set for cycles, and the depth counter (R4).
  - Candidate substitution (bounded SFINAE) uses explicit transactions over the
    resolver's logs; a rejected candidate rolls back exactly.
- **Evaluator.** The compile-time value evaluator, including H6 constant list
  indexing, in Rust.
- **Diagnostics.** The same codes, messages and positions as Python, sorted at report
  time as today.
- **Python boundary.**
  - The resolver runs on its own thread with the GIL released; Python objects are built
    afterwards.
  - Every recursive traversal of resolver results (rendering, copying, adapter
    accessors) runs inside the same sized, panic-catching boundary as resolution, where
    a panic becomes `E_INTERNAL` (R8). The caller's thread is not sized from the depth
    limit, so the limit does not make recursion there safe (amended 1 November 2026,
    D-7 (a), G0-7).
  - The graph adapter implements the existing API classes. Whether it copies the
    results into Python objects or wraps Rust objects in PyO3 classes is decided at
    Gate 0 by measurement.
- **New Rust dependencies** (need approval): `indexmap` for ordered maps and sets, and a
  fast fixed-seed hasher such as `rustc-hash`.

## 5. Phases

**Phase 0: Reference and baseline (Python).**
- Root-cause the depth-2 member-reference error. Fix it in Python if the fix is small;
  otherwise record the exact expected difference.
- Decide inheritance cycles by instance identity in Python the same way.
- **Canonicalize the report** (a listed Python change, made before the baseline). Some
  report fields record work done rather than outcomes, so a resolver that repeats less
  work would differ:
  - `resolutions` counts every name lookup (`resolver.py:436`); it becomes the number
    of distinct resolved references;
  - the logs appended each time something is checked (`selection_trace`,
    `template_applications`, `candidate_rejections`, `external_bindings`,
    `relation_checks`, `read_dependencies`, `representation_checks`) keep their order
    in the report, because tests rely on it; the harness compares these seven as
    deduplicated, content-ordered sets;
  - `dependent_obligations` also keeps its order in the report, and the harness compares
    it as the exact list in report order: the CLI emits one `E_INCOMPLETE` per
    obligation in that order (R6), and the Python reference records each obligation
    once, when it is first found.
  The field set and schema name stay the same. Section 8 refers to this rule rather than
  restating it.

  Provenance: lane amendment, `46c327e`, 31 October 2026; ratified by the operator
  1 November 2026 (D-8 (1)). It moved the rule from the report (five logs deduplicated
  and ordered by content) into the harness and widened it to eight logs. Evidence: tests
  read log order (`report['relation_checks'][-1]`, RustResolver-Phase0-Log.md section
  3). No evidence was recorded for adding `selection_trace`, `template_applications` and
  `candidate_rejections`; the ratification was given without it. Narrowed from eight
  logs to seven on 1 November 2026 (D-7 (a), G0-4): `dependent_obligations` left the set
  comparison.
- **Extend the harness** to record, besides each promoted-route `Resolver.run` report:
  - a canonical walk of the resolved graph through the public API classes
    (`resolve_garns` / `from_documents`), the contract the backends use;
  - the analyzer report.
- Inventory the 202 test methods in the 15 test files that touch the candidate route
  (some of them also test the promoted route). Classify each as:
  - already covered by a promoted-route test: retire;
  - language behavior only checked through the candidate route: rewrite against the
    promoted route before the baseline is taken;
  - candidate-route internals: retire.
- Record the harness baseline for the unit and corpus suites at a fixed commit, after
  the steps above.
- Freeze: no new features in the Python frontend from here on.

**Phase 1: Grammar, prototype and Gate 0.**
- Grammar first, because the prototype needs pack syntax:
  - apply the D1 grammar to `grammar.lark`;
  - regenerate the table and rebuild the wheel, with zero LALR conflicts;
  - add the CST roles `pack_parameter`, `pack_expansion` and `pack_index`, and empty
    `bracket_arguments`; `module C[module Maker[]]` stays an error;
  - keep the Python/native CST parity tests passing.
- Create the workspace, interners and the depth-counted recursion thread.
- Take one program shape end to end, from parse to a resolved graph usable from Python:
  alias chains and member references, including a pack-peeling variant.
- Measure:
  - stack bytes and time per level;
  - work counters;
  - the cost of handing the graph to Python by copy, and by PyO3 classes.
- **Go/no-go:**
  - at most 8 KB of stack and 20 µs per level at 65,536 levels;
  - linear counters;
  - a handoff that adds at most 20% to resolution time on the prototype programs.
  Missing a target means stopping to re-plan, not lowering the target quietly.

**Phase 2: Core.**
- Loading and the import closure, collection, scopes, imports and exports, lookup,
  visibility, duplicates.
- Pack formals marked at collection; D2/D3/D4 shape rules checked at declaration.

**Phase 3: Templates.**
- Pack-aware binding (fixed formals first, the rest to the pack).
- Classification by syntax shape with receiver dispatch (H3).
- Expansion: direct, elementwise, zipped, concatenated (D3).
- Specialization registration, matching and ordering with sequence terms and several
  packs per specialization header (D2, D4).
- Relaxed family matching through one `satisfies` relation, with completion by the
  formal's defaults and signature-based ordering (H2).
- Indexing `Pattern...[I]`, `pack_length` and `pack_element` (D5); consumption (D8, H1).

**Phase 4: Evaluator, conditions and concepts.**
- Constant evaluation including H6.
- `requires` / `requires all`, `supports` / `evaluate`, concept application and
  ordering.

**Phase 5: Composition and checks.**
- `create`, owned creation, inheritance and overrides, worlds and components,
  collections, protocols, associations, analysis and renamers: everything the promoted
  route checks today.

**Phase 6: Graph and entry points.**
- The graph adapter over the Rust results (R6), including expression views.
- `resolve_garns`, `from_documents`, validator, analyzer, CLI and report.
- The depth option (R4).

**Phase 7: Switch-over.**
- Entry points use the Rust resolver only. The Python promoted resolver may stay as a
  test oracle until Gate C, then is removed with the candidate route.
- Tests updated per the Phase 0 inventory. Docs updated: TEMPLATES.md (variadic
  section), grammar reference, CST contract, graph API, FRONTEND_STRUCTURE.md.

Progress through Phases 2–6 is reported as test files passing and harness differences
remaining. Complexity tests (R2) are added as each dimension becomes reachable.

## 6. Acceptance

- **Existing language (R3):** all existing tests pass except the listed categories;
  0 harness differences against the baseline except the listed R8 differences and the
  decided P0-1 differences (amended 1 November 2026, D-8 (2)).
- **Variadic (R7):** every test in VariadicTemplates-ImplementationPlan-DRAFT.md
  section 5 (5.1–5.8), in the single route.
- **Complexity (R2):** every dimension in the table, with counters and wall-clock
  backstop.
- **Depth (R4):** every recursion path at 2, 40, 1,000 and 65,536 levels; 65,537 gives
  the positioned budget diagnostic; usage errors for bad option values; no abort.
- **Determinism (R5):** two runs of the full suite give identical harness recordings.
- **Robustness (R8):** no panic or crash reaches Python on any test or corpus input.

## 7. Review gates

Same tier and process as concepts: dual peer-blind Consistency and Safety review, P0–P2
blocking, at most two remediation rounds per gate, verbatim reports and a merged
verdict.

- **Gate 0:** Phases 0–1 and the go/no-go measurements.
- **Gate A:** Phases 2–3.
- **Gate B:** Phases 4–6.
- **Gate C:** Phase 7 and all of section 6.

The operator approves sections 1–4 before Phase 0 starts.

## 8. Out of scope

- Language changes beyond the variadic rules.
- Changes to the backends, the resolved-graph API or the report schema. The one
  exception is the Phase 0 report canonicalization, stated once in section 5 (Phase 0),
  including its rule for `dependent_obligations`. (Restated by reference 1 November
  2026, D-8 (1): this item had kept the rule as it stood before `46c327e`.)
- Elaboration (Elaboration-DRAFT.md); its FieldsFrom seam is tested as in variadic
  section 5.8.

## 9. Open decisions

1. **Graph handoff:** copy or PyO3 classes (decided at Gate 0).
2. **New Rust dependencies:** `indexmap` and a fixed-seed hasher.
3. **The Python Lark parser:** keep it as the parity reference for `parse`, or retire
   it once the Rust parser is the only parser.
4. **Other lanes:** the lowering and elaboration lanes build on the Python frontend.
   The Phase 0 freeze affects them and needs coordinating. RustResolver-Phase0-Log.md
   section 7 records the freeze: its paths, its allowed change classes (including
   Phase 1's exception for the D1 grammar and CST roles) and every change since
   `e3a3472`, and the Python frontend's interim behavior on pack syntax, which reports
   `E_UNSUPPORTED_REFERENCE_CONTEXT` at every pack role until Phase 7 (amended
   1 November 2026, D-7 (a), Gate 0 Consistency P3-6).
5. **Merge timing:** merge the plans and harness to the root early, or only after
   Gate C.
6. **P0-1, rule disagreements between the routes: decided 31 October 2026** (RustResolver-Phase0-Log.md
   section 5): five rules where the retired candidate route and the promoted route
   differ. Needed before Phases 3 and 4. Lane amendment, `46c327e`, 31 October 2026;
   ratified by the operator 1 November 2026 (D-8 (1)); evidence: the five rule
   disagreements the candidate-route inventory found. Marked decided in `3478d8b`,
   recording the operator's decisions (log section 5, "Decisions (operator)"): rules 1
   and 4 keep the promoted rule, rules 2 and 3 take the candidate rule, and rule 5
   reports the cycle as `E_ALIAS_CYCLE`. Rules 2, 3 and 5 are R3's decided P0-1
   differences.
