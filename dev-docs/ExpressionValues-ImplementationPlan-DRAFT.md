# Expression values and shared templates: implementation plan

Status: implementation incomplete, 29 October 2026. Gates 1 and 2 accepted;
the explicitly authorized fourth local-only Gate 2 round closed State P2-8,
retained prior verified closures, and passed both reviews and the complete
503-test database-free suite (one skip). Gate 2 source tuple:
`3e870487077614c5e7a7ccb7d1c77ab4e860d612`. See
ExpressionValues-Templates-Verdict.md and RemPlan-4.md. Gate 3 is now in progress,
with its family matrix, visitor/value/alias access and formal-aware empty-list
patterns under final validation. See ExpressionValues-Acceptance-Checkpoint.md.
Gate 3 is not accepted until both final reviews and its complete suite pass.
Authority: the operator requested a plan following the accepted combined design
at 705b340cc617d6602cf8be281ce84141de0427b1; see ExpressionValues-Verdict.md.
The operator subsequently authorized implementation on main with the mandatory
review gates below. Implementation follows that design, not additional policies
introduced by the plan.

## Outcome and scope

Deliver immutable StringValue, IntegerValue and ListValue; ordinary constant
expression arguments; uniform template specialization for all templatable
declarations; and all-entity aliases with the selected syntax. Retain existing
source compatibility except for explicitly selected new evaluation semantics.
Keep resolved ASTs intact and physical lowering in backend plugins.

Expected editable components during implementation: new `garns/values/`, grammar,
frontend collection/binding/substitution/selection and semantic integration,
resolved-graph views as needed to expose the same resolved information, focused
tests and user/development docs. External dependencies are reference-only.
No new third-party library is required. Backend naming scopes, migrator tools,
new numeric kinds, live database changes and the retained PostgreSQL probe's
architecture are outside this implementation.

## Required consolidation

Operator requirement, 29 October 2026: provide one shared implementation for
specialization deduction, substitution, candidate rejection, partial ordering
and ambiguity resolution across all templatable declaration kinds. Consolidate
these common services as part of the same implementation:

- Argument binding: arity, defaults, parameter kinds, captures and forwarding.
- Constant evaluation and canonical value identity.
- Substitution-context/error classification and isolation of speculative effects.
- Alias expansion, recursion detection and source provenance.
- Applied-definition identity and reuse, preserving distinct created instances.

Node-kind adapters supply declaration structure, interface/body boundaries and
ordinary validity checks only. They do not duplicate binding, evaluation or
selection algorithms. Shared definition reuse must not merge selected component
allocations, erase nominal identity or discard diagnostic provenance. The
analysis and standalone candidate paths must call the same services where these
operations overlap. Consolidation is limited to this deliverable, not an
unrelated frontend rewrite.

Acceptance requires call-site evidence of shared services plus representative
cross-kind/cross-entry-point tests, including the reviewed failure-boundary cases.
A collection of similar but separately implemented per-kind algorithms does not
satisfy this requirement.

## 1. Inventory and select the integration path

Trace the supported parser/check/analyze commands through the current resolver,
and separately trace the YIDL module collector, binder, candidate probes and
specialization selector. Record which route owns each existing feature. The
repository contains both analysis-oriented Ref/Symbol machinery and the candidate
module model: neither may be assumed to cover the other's call sites.

Choose a concrete shared adapter strategy using existing algorithms; do not
implement a second evaluator or leave supported commands with different rules.
Inventory every declaration permitting template parameters, including modules,
worlds, builds, deployments, types/intents, records, traits, values, recipes,
profiles and aliases. Identify exact parse/collect/bind/select/apply seams and
the preservation requirements for nominal types and created component identity.

Exit evidence: a small call-site matrix naming the authoritative/shared path,
adapters and existing focused regression commands. Any required broader rewrite
must be justified against a localized shared-service alternative before proceeding.

## 2. Implement the immutable value library

Use existing YIDL infrastructure where appropriate. Implement the selected Value
API, canonical identity and supported operators, plus separate EvaluationError.
Strings enforce Unicode scalar text, NFC and rejection of U+FEFF/U+FFFE; `+`
renormalizes its result. Integers remain arbitrary precision and reject bool.
Lists have immutable elements and resolved element types, recursive ordered
identity, and typed-empty-list handling. Raw Python conversions are explicit.

Exit tests: canonical equality/hash, immutability, concatenation across a combining
boundary, prohibited inputs, large exact arithmetic, invalid operand kinds, list
ordering/repetition/nesting and empty-list typing. No floating-point work.

## 3. Parse ordinary arguments and evaluate constants

Extend actual-argument syntax without losing type/module/component references.
Admit ordinary expressions, then use the formal parameter kind/type during
resolution to determine whether to resolve an entity or evaluate a value.
Exercise closing angle brackets, comparisons, nesting and existing type syntax
so the parser does not consume template delimiters as expression operators.

Implement a whitelist AST evaluator for string/integer/list literals, bound
parameters, grouping and the selected operators. No Python eval or arbitrary
host calls. Reconcile string `+` with the existing `++` production explicitly;
test the intended constant route without silently changing unrelated runtime rules.
Retain pending dependent expressions until binding. Preserve values in defaults,
captures, forwarding and canonical argument keys. Attach positioned failures.

Exit tests: existing references still bind, compile-time examples evaluate,
equivalent literal/expression arguments have equal identities, and unsupported,
runtime-dependent or wrong-type concrete arguments report resolution errors.

## 4. Generalize declaration binding and specialization

Implement the selected primary/full/partial syntax while retaining each kind's
existing definition tail. Add plain type-alias parameters. Reuse one deduction,
SFINAE, ordering and ambiguity mechanism across the complete inventory from step 1.
Adapters preserve declaration validity, nominal identity and selected-owner
context without creating separate selection policies or allocating components.

Encode the accepted normative immediate-substitution table as an explicit context
mechanism, not broad exception catching. Candidate failures retain reasons and
discard speculative graph effects. Nested selected non-alias bodies establish
hard-error barriers that survive unwinding. Unsupported compiler operations and
budget failures are not candidate nonviability.

Exit tests: all seven reviewed closure cases, declaration-order permutations,
primary/full/partial selection, ambiguity, dependent forwarding and representative
parity across every templatable family. Record any family lacking an interface
slot instead of fabricating a special rule for it.

## 5. Implement parameterized aliases

Support `alias Name<parameters> = target`, ordinary application, and the selected
`specialize alias` / `specialize<parameters> alias` forms. Retain existing
`alias target as name`. Resolve any GARNS entity target using the shared machinery.
Preserve target kind, identity, bindings and definition-versus-instance status.
Retain alias provenance for diagnostics; detect direct/indirect expansion cycles.

During candidate-interface substitution, aliases are transparent. Alias
specialization targets form candidate interfaces; entering a separately selected
non-alias body remains a hard-error boundary. Ordinary invalid concrete alias
application outside candidate selection has no fallback candidate to discard.

Exit tests: type/module/value/callable/component aliases, full/partial selection,
defaults and captures, no duplicate allocations, nominal identity, recursive
aliases and direct-versus-alias failure parity from the reviewed counterexamples.

## 6. Integrate the visitor and run acceptance gates

Expose evaluated arguments and alias targets through existing resolved graph
contracts where required. Preserve authored expression trees; do not fold away
constraints or invent backend physical interpretations. Add synthetic GARNS
fixtures and complete observable-output goldens where these reduce imperative
assertions; keep direct tests for value invariants and failure boundaries.

Run focused value/template/alias tests first, then the existing frontend analysis,
module creation/specialization and graph/probe regression groups affected by the
integration. Follow the repository's supported test runner groups; database groups
are not required for these language changes. Record exact commands and outcomes.
Update grammar-facing documentation and known limitations to the implemented state.

Exit: all selected features demonstrably share the mechanism, tests pass, no
unexplained compatibility regressions, and the implementation matches the exact
accepted design. Implementation review is separate from the already completed
design review; use the review-loop process with its two-reviewer/two-remediation
cap when implementation is ready. No automatic push or PR is implied.

## Mandatory implementation review gates

The operator requested staged enforcement of the consolidation requirement.
Use the review-loop skill at these checkpoints; do not wait until completion:

1. **Shared core and first adapters:** after values/evaluation and an initial
   binding/selection route exist, before copying integration across declaration
   kinds. Review the actual ownership/call-site matrix and public interfaces.
   Demonstrate two representative declaration consumers use the same services.
   Per-node binding/selection forks or parallel evaluators block expansion.
2. **Specialization and aliases integrated:** review the shared candidate/context
   mechanism and alias integration. Trace all seven accepted error-boundary
   cases, direct versus alias parity, isolation of rejected candidates and
   identity preservation. Inspect call sites as well as tests; equivalent test
   outputs alone do not prove consolidation.
3. **Final settled implementation:** verify the full declaration inventory and
   supported check/analyze/candidate entry points, shared-service ownership,
   regression gates, compatibility and documentation. No unsupported family may
   be silently declared complete. This is implementation acceptance, distinct
   from the accepted design.

Each gate uses at most two independent peer-blind reviewers: Code for ownership,
call graphs, shared-service enforcement and compatibility; State for binding
identity, speculative effect isolation, failure propagation and reproducibility.
Include public API surface review in Code. File exact committed checkpoints,
reports, dispositions and verdicts. Each object is bounded to two remediation
rounds after its initial review under the skill's stop conditions. Concrete
P0/P1/P2 findings block that gate; optional unrelated refactors do not.

Passing a gate allows the next implementation stage; it does not override the
operator's selected design or authorize backend/migrator expansion. Continue on
main throughout. Reviews must not create additional algorithms or lanes merely
to make review easier.

## Delivery discipline

Work on main as requested, keep checkpoints coherent and reviewable, and use GWZ
for workspace staging/commits. Do not mix the scope/migrator implementation into
this work. The first implementation task is step 1's integration matrix, followed
by value classes; no additional operator policy decisions are prerequisite.
