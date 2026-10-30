# Variadic template parameters

Status: exploratory specification draft, 30 October 2026. The initial exploratory
direction received dual GO at the tuple in VariadicTemplates-ReviewVerdict.md.
The post-review classification amendment below then received its own dual GO
at the tuple in VariadicsElaboration-ClassificationVerdict.md, at exploratory
scope. Nothing is implemented or certified implementation-ready. Ellipsis spellings
remain proposed. This is separate from the elaboration specification.

## Purpose and boundary

Selected direction: one heterogeneous pack mechanism accepts zero or more
arguments in any ordered mixture of existing template-argument kinds. Retain
each element's kind and identity, forward the sequence, and select specializations
whose ordinary typed formals check the consumed positions. Separate homogeneous
pack declaration forms are not required for this proposal. A pack is a
compile-time sequence of typed template arguments, not a runtime collection, an untyped payload or a text macro.

Scope: parameter-pack declaration, argument binding, empty packs, pack expansion
in template argument lists, recursive deduction, defaults, specialization,
requirements, identity, diagnostics and shared-service integration.

Not included: new declaration-generation constructs, computed identifiers,
record-composition syntax, runtime variadic functions, field reflection, runtime
spreads, or changes to backend naming/storage. Existing functions and predicates
do not acquire template parameter clauses merely because template packs exist.
No source, grammar, evaluator or runtime change is authorized by this document.

## Reference baseline

TEMPLATES.md describes the current language. Formal headers use `<...>` and
applications use `::<...>`. Module, type, intent, record, trait, value, alias,
concept and other supported template families share binding/substitution and
selection owners. Existing kind-specific admission remains applicable.

The present grammar admits a finite list of scalar template formals and actuals;
it has no parameter-pack declaration, pack binding or expansion node. In
`garns/frontend/template_core.py`, bind_formals currently owns positional
arity/default scheduling. Extend shared owners rather than introducing a
variadic-only selection engine or per-node implementations. Native and Python
parsers must continue using one strict LALR grammar and a common CST contract.

## Proposed syntax

Use a leading ellipsis to declare a heterogeneous pack and a trailing ellipsis
to expand it. The operator selected heterogeneous packs with kind admission at
typed unpacking sites; the concrete spelling below is still proposed.

```garns
module Arguments<...Args> {}
module Example {}
create Arguments::<Integer, "name", 42, true, Example> as mixed
create Arguments::<> as empty

module Forward<...Args> {
    public alias Result = Arguments::<Args...>;
}
```

An application supplies ordinary arguments. Its trailing pack consumes remaining
actuals; callers do not wrap them in a runtime list or new pack literal.
`::<>` is a proposed empty application, valid when the family accepts zero actuals.
The leading ellipsis introduces the pack binder; it does not declare a scalar
parameter with an inferred kind. No `type...`, `module...` or `value...` forms
are needed. Ordinary fixed formals retain their existing explicit kinds.

The chosen spelling must distinguish declaration, expansion and ordinary syntax
without compromising deterministic parsing. Empty applications and ellipsis token
handling require grammar verification before acceptance.

## Proposed initial binding rules

1. At most one pack in a primary parameter list; it must be last. A partial
   specialization may declare one trailing deduced pack and use it as a trailing
   expansion in its specialization argument pattern.
2. A pack accepts zero elements. It has no default argument. Fixed parameters
   before it retain existing defaults and positional binding: supplied actuals
   fill fixed slots first; the remaining actuals bind the pack. A caller cannot
   skip a fixed slot to force its actual into the pack.
3. Pack capture preserves all supported argument kinds without requiring them
   to match one common kind. It still validates argument formation: unresolved
   names and invalid independent expressions cannot be hidden in a pack. Type
   entities and evaluated Integer/Text/Boolean/list values remain distinct;
   bound modules, module families and existing components retain their existing
   category and identity distinctions. Capture does not allocate components or
   implicitly apply a family to guessed arguments. In a specialization or
   forwarded application, ordinary typed formals enforce each consumed position.
   A dependent pattern-kind mismatch can make a candidate nonviable under the
   existing rules; an invalid explicit caller argument remains hard.
4. A pack binding is an immutable ordered sequence. Preserve each element's
   bindings, captures, canonical identity and per-use origin. Repeated elements
   are permitted and must not deduplicate. Empty and unresolved are distinct.
5. A known pack may contain dependent element bindings. An unresolved sequence
   must remain explicitly pending, not be guessed to have length zero or cached
   as a completed application. Its permitted representation remains to specify.
6. A bare pack cannot be used where one scalar argument is required. It must be
   expanded in an allowed argument-list position or consumed by a defined pack
   operation. There is no implicit conversion between a pack and ListValue.

These are proposed first-version restrictions, not claims of full C++ compatibility.
All previously templatable declaration kinds should reach the same pack services;
unsupported routes must be explicit acceptance gaps, not successful skips.

## Argument classification: binding amendment

The operator approved classification by evaluation/resolution and typed consumption,
including separate Integer-value, Boolean-value and module-consuming specializations.
This section makes that direction binding. Optional qualifier syntax is NOT selected.

### One classification, no reinterpretation

Every concrete element captured by a heterogeneous pack has one classification
and canonical identity established independently of the outer family's candidate
order. Candidate matching tests compatibility; it MUST NOT reinterpret a type as
a value, a value as a type, or a family as an application to make a pattern succeed.
No retry with a different category, alternate alias target, outer lexical binding,
implicit default application or runtime execution is permitted after mismatch.

Normal typed scalar binding outside packs retains its existing rules. This is a
new context-independent formation rule for heterogeneous capture, not a claim
that the existing formal-directed binder already implements it.

Classification proceeds in the captured lexical/substitution environment:

1. Literal/value expressions are formed and evaluated by the shared constant
   evaluator. The result has its actual language type: Integer, Text, Boolean or
   a supported typed list. There is no truthiness or Integer/Boolean conflation.
2. For a name or qualified reference, perform ordinary lexical/member resolution
   once, follow transparent aliases and inspect the actual entity. A known
   compile-time value yields its validated value and type. A type entity remains
   a type even if it shares an underlying representation with a value.
3. An explicit application resolves the referenced family and its arguments using
   ordinary shared selection. Its selected result determines whether it supplies
   a type entity, a value, a bound module application, an existing component or
   another already-supported argument entity. An alias preserves its target's
   category; an application-shaped AST is not itself a type discriminator.
4. An unapplied generic module/template remains a family. A module declaration
   without formals is distinguishable from an applied generic module. Neither
   capture nor forwarding allocates components. Existing components retain their
   selected-instance identity.
5. A binding genuinely dependent on unbound parameters stays pending with its
   syntax, environment, known category constraints and causal evidence. A concrete
   element cannot be published until its classification/identity is stable.
   Candidate matching cannot manufacture a completed kind for a pending element.

A context-dependent literal needing unavailable type information is not guessed.
For example, an empty list without a known element type cannot become a completed
canonical pack value merely because a later candidate prefers a type. A supported
already-typed value binding can provide that information; otherwise report a
positioned unresolved-type/unsupported-formation diagnostic at concrete capture.
The exact future type-ascription syntax, if needed, remains an open decision.

Language Text values use the implementation StringValue representation. Use Text
for language admission rules; StringValue/ValueKind.STRING are implementation
terms, not a second public language type.

### Names and ambiguity

Ordinary declarations use one name map in a scope. A type, value and module cannot
independently occupy the same local declaration slot; duplicate declarations are
errors under the existing rules. A specialization registry is one family binding,
not several unrelated entities for classification to try.

Existing lexical shadowing still selects the nearest binding. Classification
cannot skip that binding because a candidate expects another kind. Inherited or
imported resolution that produces an existing ambiguity remains an error. If
multiple valid meanings cannot be resolved by ordinary rules, reject the concrete
argument; no tie is broken by candidate order or expected-kind preference.

### Family versus explicit empty application

```garns
module Arguments<...Args> {}
module Generic<...Items> {}
create Arguments::<Generic, Generic::<>> as distinct
```

The first element is an unapplied family; the second is an explicit application
with zero elements. Their category/application state and canonical identity MUST
remain distinct. A declaration whose formals happen to have defaults is not
silently applied during pack capture. Explicit application, including an empty
application using ordinary defaults where allowed, follows the family rules.

### Applications, side effects and failure ownership

Classifying an explicit application can select/instantiate a nested definition.
It is not an effect-free token inspection. Use the existing speculative-reference,
applied-definition and cache owners; never publish a partial/failed application
as an available pack element. Valid reuse and per-use provenance follow the
existing successful-application policy, not a new pack-specific transaction.

At a concrete external call site, failure while forming an explicit nested
application is a hard argument error before outer candidate filtering. The outer
pack is not an SFINAE shield. A genuinely dependent application remains pending;
when resolution is permitted within an existing immediate substitution context,
its causal failure permission follows that context. Once a nested non-alias body
is selected/entered, its existing hard-error barrier applies. Ambiguity, cycles,
invalid independent definitions and exhausted budgets are never ordinary mismatch.
Use existing cycle/depth/resource accounting for capture, alias expansion and
nested applications; do not reset the budget on entry to a pack element.

Only permitted compile-time evaluation runs. A callable/host expression cannot be
executed merely to discover which kind might be returned at runtime. Rejected
speculative work retains no published references or successful pending caches.

### Qualifiers remain an open design decision

Earlier discussion suggested `type`, `value`, `module` or `family` qualifiers.
There is no demonstrated ambiguity requiring them under the single-binding rules
above, so this amendment does not introduce qualifier grammar or rely on it.
If a concrete case needs context that ordinary resolution cannot provide, specify
that case, the intended identity and syntax as a separate policy decision. Until
then, unresolved/ambiguous concrete formation reports an error rather than using
an unspecified escape hatch. Qualifiers cannot revive duplicate local declarations.

## Forwarding and expansion

```garns
module Destination<...Args> {}
module Forward<...Args> {
    public alias Result = Destination::<Args...>;
}
```

A mixed sequence can be forwarded without inspecting its elements. A receiving
family with fixed typed formals checks those corresponding positions normally.

Expansion preserves order. An empty expansion inserts zero arguments, including
inside an otherwise nonempty argument list; it must not leave synthetic commas
or alter how the remaining syntax parses. Captures are resolved in the pattern's
lexical environment. Expansion forwards actual bindings, not reparsed spellings.

The minimal proposal allows direct forwarding `Args...`. Whether the first
version also supports elementwise patterns such as `Box::<Args>...` is an open
scope choice. Multiple packs in one expansion would require equal lengths and
positional zip semantics; Cartesian products and nested expansion are not
implicitly specified. Multiple independent argument-list expansions also need
an explicit deduction/ordering rule before admission.

### Defaults before a trailing pack

```garns
module FixedPrefix<type A, type B = Integer, ...Rest> {}
create FixedPrefix::<Text> as defaulted
create FixedPrefix::<Text, Boolean> as explicitSecond
create FixedPrefix::<Text, Boolean, "tail"> as withRemainder
```

The first binds A=Text, B=Integer and an empty Rest. The second binds B=Boolean
and still has an empty Rest. The third binds B=Boolean and Rest=("tail").
With this positional API, B's default is used only when that fixed slot has no
actual; the pack cannot be nonempty while an earlier missing fixed slot is skipped.
`FixedPrefix::<Text, "tail">` does not put "tail" into Rest: it fails the type B
admission. A skip/default marker or named template arguments are not added here.

## Full and partial specialization

### Extension to the existing scalar pattern-arity rule

TEMPLATES.md's existing rule says a specialization pattern names every family
parameter. For nonvariadic families that scalar rule remains unchanged. For a
variadic primary, this proposal extends it as follows:

- Every fixed primary slot is represented by one pattern argument.
- The primary's one trailing pack slot is represented by the remaining ordered
  sequence pattern, which may be empty, fixed-length, or a fixed prefix followed
  by the one permitted trailing pack expansion.
- Deduced formals declared after `specialize` bind positions within that sequence;
  they do not become extra primary parameter slots.

Thus `Pairs::<T, Label, Rest...>` describes the contents of the single primary
pack Args, not three primary parameters. Patterns cannot absorb missing fixed
primary slots into the pack. Before implementation, supported-language docs must
be updated alongside the grammar; this draft does not retroactively claim that
variadic patterns are already accepted by TEMPLATES.md.

A specialization nominates the kinds of the arguments it consumes. For example,
this family consumes repeated type/string pairs:

```garns
module Pairs<...Args>;

specialize module Pairs::<> {}

specialize<type T, value Label:Text, ...Rest>
    module Pairs::<T, Label, Rest...>
{
    public alias ItemType = T;
    public alias ItemLabel = Label;
    public alias Remaining = Pairs::<Rest...>;
}

create Pairs::<Integer, "id", Text, "title", Boolean, "active"> as pairs
```

The first application consumes Integer/"id"; the next consumes Text/"title";
the next Boolean/"active"; the empty full specialization stops recursion.
There is no viable specialization for an odd sequence or a wrong-kind pair.
The bodyless primary supplies no fallback body. A wrong-kind match does not by
itself make a well-formed heterogeneous input an invalid explicit argument; it
makes that pattern nonviable. Other candidate patterns may accept it. Do not
confuse this with errors entering a selected body, which remain hard.

The same mechanism can nominate `value Flag:Boolean`, `value Count:Integer`,
`module M` or another existing scalar formal kind at an unpacking site. No kind
is erased by capture and no implicit type/value conversion is introduced.
No declaration-order preference is introduced.

For a trailing pattern `First, Rest...`, deduce First from the first actual and
Rest from the complete remaining sequence, including empty. There is no implicit
head/tail decomposition of runtime lists. Failed matches must leave no captures,
applied definitions or graph references behind.

Extend existing structural deduction and partial ordering. Required outcomes:
exact fixed-arity cases remain eligible where matched; a pattern requiring a
fixed prefix excludes shorter sequences; equivalent viable patterns remain
ambiguous under existing rules. The precise comparison between overlapping
fixed-prefix/pack patterns must be written and tested before implementation;
counting fixed parameters alone is not a sufficient general ordering algorithm.

## Requirements and failures

Concepts use the same pack binding and forwarding as other families. Candidate
local `requires`, primary family-wide `requires all`, filtering before ordering,
no condition-strength ranking and selected-body hard barriers remain unchanged.
A proposed pack-length query could let a guard inspect arity, but neither its
spelling nor a fold-expression facility is selected in this draft.

Validate all necessary explicit elements and independent pattern/default slots.
A dependent mismatch must not hide an independent invalid later element. Invalid
explicit arguments remain hard; immediate dependent substitution failures may
reject a candidate only under existing causal-context rules. Expansion syntax
errors, ambiguity, cycles and exhausted budgets cannot silently become empty
packs or successful requirements. Evaluation must not execute runtime functions.

### Typed consumption: mismatch and selected-body failure

A well-formed element classified as Integer can match `value N:Integer` but not
`value Flag:Boolean` or `module M`. Those are different pattern eligibility tests
against the same captured binding, not three interpretations. A type entity
Integer is distinct from an Integer value such as 42.

| Context | Outcome of a needed kind/constraint mismatch |
|---|---|
| Deduction of a specialization's typed position | Candidate nonviability under the existing immediate matching rules; other candidates may participate. |
| Explicit argument at the concrete caller | Hard argument-admission error if the receiving fixed formal rejects it. |
| Forwarding `Args...` into typed formals inside a selected non-alias body | Hard error; do not retry the outer specialization or reinterpret captured elements. |
| Genuinely dependent consumption | Remains pending or rejects only where the existing causal context permits; never invent a successful binding. |

For example, forwarding a captured Text value into `Destination<type T>` from
inside an already selected module body is hard, whereas a type-consuming outer
pattern simply does not match that Text value during candidate deduction.

A constrained value formal must perform all supported value-admission checks at
consumption; matching an underlying Integer representation alone is not proof of
an intent's predicates. The proposed future pack-consumption rule is fail-closed:
if a required constraint check is unsupported, report a positioned hard unsupported
admission diagnostic rather than silently ignoring it. This is a proposed check
requiring implementation and cross-route evidence, not an existing guarantee.

Current baseline: the low-level constant-type service describes Text, Integer,
Boolean and recursively typed lists. Its frontend adapters are not identical to
that service. In the promoted route, value_type_identity calls canonical, which
can reduce an intent to its underlying type before formation; subsequent
compatible checks apply nominal intent rules and may reject with E_CONSTRAINT.
In the candidate route, constant_parameter_type resolves the constraint and
requires a supported TypeValue description; unsupported entity/constructor
shapes reach the candidate unsupported diagnostic, with check_kind separately
checking the resulting value kind. These are static call-path observations,
not an executed cross-route guarantee for every intent. See the amendment
verdict's baseline trace for exact source owners.

This amendment adds no arbitrary intent-predicate execution. Whether to extend
compile-time intent validation remains a separate open choice. If introduced,
false supported predicates must follow the context table; runtime-only checks
cannot be claimed proved. Captured kind/identity never changes at consumption.

## Identity, graph and diagnostics

Canonical applied identity includes the pack's length, ordered element identities
and the formal binding structure. Identical sequences may reuse a selected
applied definition under existing rules; separately created components remain
separate instances. An empty pack cannot collide with an omitted/unbound binding.
Do not globally flatten every argument tuple and lose scalar-versus-pack binding
boundaries. Retain source positions for the expansion site and each contributing
argument so diagnostics can identify the element, its formal and its origin.

Graph/binding views must expose pack membership and order intentionally, rather
than inventing repeated formals or silently truncating to one element. No wire
encoding or public API signature is frozen by this draft.

## Minimum acceptance examples

- Zero, one and many actuals; fixed prefix with and without defaults.
- Mixed type/module/value sequences; type entities, Text, Integer and Boolean values
  remain distinct during capture, forwarding and typed unpacking.
- Integer versus Boolean, canonical string values, and dependent value elements.
- Forwarding nonempty/empty packs through direct and alias-mediated applications.
- The Pairs example for zero, one, two and four pairs; odd-length/wrong-kind
  inputs, alternative accepting patterns, and selected-body failure controls.
- Empty full specialization, trailing-pack deduction, repeated captures,
  overlapping patterns, genuine duplicates and declaration-order independence.
- Family/local guards, concept forwarding, false/pending behavior and selected
  body errors, without introducing condition-strength ordering.
- Dependent failure before and after an independent invalid element/default;
  no early return that hides the independent hard diagnostic.
- No leaked captures/references after rejection; receiver-specific identity,
  repeated elements, separate creations and shared authored-AST immutability.
- Strict conflict-free grammar, matching Python/native documents and diagnostics,
  positioned invalid ellipsis/arity errors, and long-pack bounded behavior.
- Parity across every promised templatable node kind and both frontend routes.

### Amendment-specific closure cases

- A captured type, Integer value, Boolean value and module each have competing
  consuming patterns. Reversing declaration order changes no classification;
  mismatch must not trigger a second-kind formation attempt (instrument or spy
  on the shared formation owner, not merely compare final selected results).
- A near-scope value shadows an outer type of the same spelling; no fallback to
  the outer type after a type-pattern mismatch. Duplicate local type/value/module
  declarations and inherited/import ambiguities remain positioned errors.
- Transparent aliases preserve type/value/module/family/component categories;
  `Foo::<X>` returns the selected category, not a category guessed from AST shape.
- Capture an unapplied family and its explicit empty application together; their
  bindings, identity and later admissible consuming formals stay distinct.
- A failing concrete nested application inside an explicit pack is hard even if
  an outer fallback candidate would accept a different category. A dependent
  nested application stays pending, then rechecks; selected-body failure, cycle
  and resource-budget probes preserve their barriers and do not reset counters.
- Untyped empty list versus already-typed empty-list binding: no later candidate
  can retroactively assign a different canonical element identity.
- Defaults: all three FixedPrefix applications plus the wrong-kind second actual.
- Pairs matches zero/two/four elements through its one primary pack slot; a fixed
  primary prefix cannot be omitted or replaced by a sequence pattern.
- A pattern rejection and selected-body forwarding rejection of the same Text
  element have their different required outcomes. Unsupported intent admission
  is hard, never silently accepted as the base scalar type.
- Grammar additions: `::<>` where type_arguments currently requires one argument;
  `Args...` adjacent to ordinary `M.enabled`/`.` tokens, whitespace and closing
  application delimiters. Require strict LALR and exact native/Python CST parity.

Additional focused tests are welcome; this list is a minimum, not a ceiling.

## Decisions still to settle

1. Confirm leading/trailing ellipsis spelling and empty application syntax;
   heterogeneous capture with ordinary typed unpacking is selected.
2. Confirm one trailing pack and no pack defaults as the first-version boundary.
3. Whether direct forwarding is enough initially, or elementwise pattern expansion
   is required; treatment of multiple and nested expansions.
4. Exact structural deduction/ordering rules for overlapping pack patterns,
   including repeated pack occurrences and non-deduced contexts.
5. Pack-length and indexed access surface; whether either is required initially.
6. How dependent/unknown-length packs are represented and exposed in graph APIs.
7. Any additional qualifier/type-ascription syntax, only with a concrete use case;
   consuming module/family/component distinctions follow resolved classification.
8. Whether compile-time intent/refined-value predicate validation is extended
   beyond the currently supported constant-type admission service.

## C++ reference, not imported semantics

C++ uses ellipsis for pack declaration/expansion. Its later pack-indexing work
is separable from these basics. P3670R0 discusses C++26 type/expression pack
indexing and the additional question of indexing template-name packs:
https://www.open-std.org/jtc1/sc22/wg21/docs/papers/2025/p3670r0.pdf

That distinction is useful when consuming GARNS module-versus-family elements.
It does not require adopting C++ indexing, folds, all expansion contexts or
constraint subsumption. GARNS retains its own accepted specialization rules.

## Next step

Settle the bounded syntax/semantics choices, then review this standalone draft.
An implementation plan and accepted review are separate future deliverables.
