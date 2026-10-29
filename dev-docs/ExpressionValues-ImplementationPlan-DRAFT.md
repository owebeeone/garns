# Expression values and shared templates: implementation plan

Status: implementation-plan draft, 29 October 2026. No implementation started.
Authority: the operator requested a plan following the accepted combined design
at 705b340cc617d6602cf8be281ce84141de0427b1; see ExpressionValues-Verdict.md.
The current deliverable is this plan. Subsequent implementation follows that
design, not additional policies introduced by the plan.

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

## Delivery discipline

Work on main as requested, keep checkpoints coherent and reviewable, and use GWZ
for workspace staging/commits. Do not mix the scope/migrator implementation into
this work. The first implementation task is step 1's integration matrix, followed
by value classes; no additional operator policy decisions are prerequisite.
