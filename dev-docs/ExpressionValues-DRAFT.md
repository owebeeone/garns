# GARNS expression values

Status: review draft, 29 October 2026. Proposed new library; no implementation
or dependency selection is made by this note. Scope: this document and a link
from the scope-naming draft. Parser, resolver, backends and external libraries
are reference-only for this design change.

## Purpose

Provide application-specific, immutable objects for the evaluated values of
GARNS expressions. Start with strings, exact integer values and immutable lists of values. The same value rules
must be used by constant evaluation, module argument binding, defaults,
forwarding, equality and specialization. Avoid a collection of domain wrappers
such as NegativeInt: those are GARNS types and predicates, not primitive values.

Expressions remain ASTs. A value is an evaluation result, not a replacement for
the expression or a new backend IR. Type and module arguments remain distinct
from expression-value arguments. Value objects do not perform name lookup,
database naming, SQL generation or migration planning.

## Library boundary

Proposed location: `garns/values/`, with a public value contract and separate
string/numeric implementations. Prefer existing YIDL dataclass infrastructure
where useful. Python primitives provide storage and arithmetic; the library
owns the GARNS invariants rather than forwarding every primitive method.

Value objects are immutable from construction. Operators return new value
objects. Construction validates the payload; explicit boundary conversion is
required for Python primitives. Unknown or unsupported operations produce a
typed evaluation error, not silent coercion or a raw Python result.

Every value exposes its GARNS primitive kind and canonical value identity.
Equality and hashing must agree and distinguish kinds: Python's equality between
True and 1 must not accidentally determine GARNS template identity. In-process
hashes are not persisted fingerprints. Persistent encoding, if needed, requires
an explicit versioned representation, not Python's randomized string hash.

Source locations belong to expression/evaluation diagnostics and do not affect
value identity. Any nominal GARNS declaration identity stays in the surrounding
type/binding contract; this library must not collapse nominal types merely
because their primitive payloads are equal.

## Selected public value API

The operator selected the proposed small API. `Value` exposes read-only `kind`
and `canonical_key`, with equality and hashing consistent with canonical identity.
`StringValue(value: str)` exposes a read-only normalized `value` and typed `+`.
`IntegerValue(value: int)` exposes a read-only exact `value`, typed `+`, `-`, `*`
and unary negation. `ListValue(element_type, items)` exposes read-only resolved
`element_type` and immutable `items: tuple[Value, ...]`. All constructors validate
and all supported operations return validated value objects. No implicit mixing
with raw Python values or unrelated kinds is selected.

`EvaluationError` is separate from Value and exposes an error code, message and
optional source origin. The evaluator enriches failures with AST location; the
resolver controls SFINAE versus hard diagnostics. Canonical keys support binding
and specialization, not persisted Python hash values. AST traversal, database
naming and candidate selection do not belong in the value classes. This API is
selected for implementation and review, not a remaining operator decision.

## StringValue

Store Unicode text backed by Python `str`, normalized to NFC. Reject both U+FEFF and U+FFFE
under the selected prohibited-character policy; do not silently remove it. Reject
unpaired surrogates so the value consists of Unicode scalar values and can be
encoded as strict UTF-8. UTF-8 is an external encoding, not the Python storage
contract. Source-file BOM handling is a separate loader rule.

Construction normalizes canonically equivalent strings to the same value.
Concatenation with `+` accepts two StringValues, concatenates and normalizes the
result again: concatenation of NFC inputs is not necessarily NFC. The result
must pass the same invariants as a constructed value. No implicit numeric-to-text
conversion is selected. Comparison is case-sensitive; case folding and
compatibility normalization are not implied by NFC.

Initial operator surface: concatenation, equality and inequality. Ordering,
indexing, slicing, splitting, case conversion and other string functions are
deferred. If splitting is later added, distinguish byte, code-point and
grapheme-cluster boundaries explicitly. Do not accidentally expose Python
indexing as a promise about user-perceived characters.

Use Python's standard Unicode normalization support. The public contract is
Unicode scalar text, strict UTF-8 at encoding boundaries, NFC normalization and
the selected prohibited characters. No pinned Unicode version, separate Unicode
dependency or version-recording requirement is selected. Do not claim a specific
minimum Unicode version such as 1.1 without a demonstrated requirement. Future
compatibility issues can be handled when evidenced; version selection is not an
open operator decision for this initial library.

## Numeric values

Include IntegerValue in the initial library, preserving exact arbitrary-precision
integers and rejecting Boolean payloads. Basic integer arithmetic must retain
exactness and return GARNS values. Addition, subtraction, multiplication and
unary negation are the proposed initial arithmetic operations, with equality
and inequality. Further operations need declared semantics and tests.

Do not implement all GARNS numbers by converting to Python float. Other numeric
kinds must follow the language's existing ExactNumber and Float64 contracts.
Those kinds are deferred; before a future kind is implemented, specify: decimal versus rational exactness, precision/rounding context,
division, overflow for bounded kinds, infinities, NaN and signed zero all affect
evaluation and specialization. Unsupported kinds must be diagnosed explicitly.

Cross-kind numeric equality, promotion and canonical identities are deliberately
not inferred from Python behavior. For example, whether an exact integer and
an exact decimal with the same mathematical value match is a language decision.

### Extension contract for future value kinds

The selected initial primitive kinds are Integer and String. ListValue is also
in initial scope as an immutable collection of values, not a new primitive kind. Adding another kind must not
require changes to generic argument binding or specialization-selection rules.
Each admitted kind supplies an explicit kind identity, validated immutable
payload, canonical identity/equality consistent with hashing, and its supported
evaluation operations. Unsupported kinds and operations produce typed diagnostics.
Persisted identity encodings, if introduced, must be versioned independently of
Python object hashes.

A future kind must define exceptional values and normalization before admission;
for example, a floating-point kind must decide NaN, signed-zero and equality
behavior rather than inheriting Python defaults accidentally. Cross-kind numeric
conversion and equality remain explicit. No floating-point implementation or
representation decision is required now.

## EvaluationError and candidate rejection

Provide an explicit EvaluationError failure type, distinct from the Value
hierarchy. It carries a stable error category, source origin and relevant
expression/argument context. Adapt it to existing GARNS diagnostics and
substitution-failure records rather than introducing an unrelated reporting stack.
Do not return a sentinel Value for failure. An unbound dependent expression is
pending evaluation, not a failure merely because its argument is not bound yet.

When evaluation fails while substituting arguments into a specialization
candidate in the shared immediate substitution context, reject that candidate
and retain its reason. Continue evaluating the other candidates and use the
shared partial-ordering rules to select a unique viable candidate. This is not
first-match selection or a fallback based on declaration order. If none is viable,
report the rejected-candidate reasons under the existing primary/fallback rules.

Malformed nondependent definitions and errors in an already-selected template
body remain hard diagnostics; they must not silently select another candidate.
Unexpected implementation exceptions are not EvaluationError or SFINAE. The
review must verify this boundary is consistent across all templatable kinds.

## ListValue

Include immutable lists of evaluated values in the initial library. The primitive
leaves initially supported are normalized StringValue and exact IntegerValue;
nested lists may use the same recursive value contract. Store immutable elements
and immutable element-type information, without retaining mutable Python lists.
Validate elements against the resolved GARNS list element type; do not silently
coerce mixed kinds using Python behavior. Empty lists need a resolved expected
element type or a positioned type-inference diagnostic, not a guessed primitive.

Identity includes the list kind, resolved element-type identity, and ordered
canonical identities of its elements. Equality and hashing agree recursively;
order and repeated elements matter. No mutation operations are exposed.

Evaluate list-literal elements through the shared constant evaluator. Unsupported
or runtime-dependent elements fail at resolution. Defaults, forwarding and exact
specialization matching treat a complete ListValue as one canonical argument.
List-content pattern matching, packs and variable-length deduction rules are not
introduced by ListValue; they require separate explicit support. List operators
beyond construction and equality/inequality are deferred for this initial slice.

## Evaluation and module templates

Template value arguments admit ordinary expression syntax. At concrete creation
resolution, evaluate arguments and require the declared parameter type. Unsupported
evaluation, runtime dependence, invalid operands and wrong result types are
resolution diagnostics rather than restrictions in a string-only parser grammar.
Unbound generic definitions may retain dependent expressions until actual binding;
they must not invent concrete values prematurely.

The initial string evaluator covers literals, bound compile-time string
parameters, grouping and `+`. Additional syntax can parse while remaining
unsupported for constant evaluation. Evaluate only explicitly supported AST
operations; do not use Python eval or execute arbitrary host/library functions.

String specialization matches evaluated canonical values. A literal and a
concatenation yielding canonically equivalent text must select the same exact
specialization and produce the same argument identity. Prefix/suffix pattern
specialization over string contents is not included. Preserve argument kind,
selected module context and other existing binding distinctions.

The current expression grammar has `++` concatenation separately from arithmetic
`+`. The selected string-template operator is `+`; implementation must reconcile
that deliberately with existing semantics and angle-bracket argument parsing.
This draft does not silently amend runtime expression behavior.

## Template expansion and specialization

Status: review draft, 29 October 2026. No implementation or acceptance claim.
The operator requested review of template support beyond modules. This document
covers the shared machinery; value semantics and aliases have separate drafts.
Editable scope at this stage is documentation. Existing compiler code is evidence
and reference material, not authorized changes in this draft-writing step.

### Intended scope

Use one set of argument binding, substitution, deduction, SFINAE, full/partial
specialization and partial-ordering rules for every declaration that GARNS permits
to be templated, including aliases. No templatable declaration has a separate
opt-in specialization policy. Modules, types, intents, records, traits and value
declarations are the currently discussed examples.
Each declaration retains its own identity and compatibility rules. Creation and
storage allocation remain separate from selecting an applied definition.

Existing grammar admits parameters on modules, intents, records, traits and value
declarations, but not plain type aliases. Explicit specialization syntax and
selected-body integration currently target modules. Reusable matching algorithms
are not evidence that the full suite already works for other declarations.
Worlds, builds, deployments, recipes and profiles also have parameter syntax and
therefore fall under the same shared specialization requirement. Their integration
needs inventory and tests, not a separate decision about whether specialization
is allowed.

### Argument and evaluation contract

Parameter kinds remain distinct: type, module, component and value are not
interchangeable. Value arguments admit ordinary expression syntax and are
validated at concrete creation or application resolution. The evaluator produces
typed immutable values governed by ExpressionValues-DRAFT.md. Runtime dependence,
unsupported evaluation and wrong types are resolution diagnostics. Open generic
definitions may retain dependent expressions until binding.

Defaults, captures and forwarding preserve evaluated values and selected owner
context. Applied-definition identity uses canonical argument identities, not
expression spelling. Canonically equal evaluated strings must match the same
exact specialization. Numeric cross-kind identity follows the value contract;
it is not inherited from Python equality.

### Specialization selection

Reuse candidate-local deduction/substitution failure and partial ordering where
the existing algorithms apply. A dependent failure removes a candidate only in
explicitly specified immediate substitution contexts; it must not suppress hard
errors in nondependent definitions or selected bodies. Failed candidate probes
must not leak bindings or graph effects into other candidates.

Require a unique selected candidate and diagnose ambiguity. Full and partial
specializations, default selection, fallback to a primary and diagnostics need
consistent rules across admitted declaration families. Selecting a specialized
intent must not silently erase nominal identity or bypass the primary contract.
Selected definitions must satisfy the language's ordinary validity rules for
constraints, shape and underlying types. Those rules must not introduce a second
specialization-selection mechanism.

### Normative immediate-substitution boundary

Use this one context rule for every templatable declaration kind. Candidate
viability substitutes captured/bound arguments into that candidate's argument
patterns, parameter-kind/type requirements, constraints and any defaults needed
to form its candidate interface. Only failures causally dependent on those
substituted arguments are candidate rejection. Nondependent malformed syntax,
lookup or type errors are hard diagnostics even if discovered during a probe.

| Resolution site | Dependent substitution/evaluation failure | Exit boundary |
| --- | --- | --- |
| Caller-supplied explicit arguments before candidate selection | Hard diagnostic for an invalid concrete argument; retain a genuinely unbound generic expression as pending | Never turn a bad caller argument into candidate fallback |
| Candidate patterns, parameter kind/type requirements and constraints | Reject this candidate, retain reason, continue shared selection | Ends after candidate interface viability |
| Candidate default needed to form its interface, evaluated after captured arguments are available | Reject if failure depends on substitution; otherwise hard diagnostic | An unused default is not evaluated; a selected-body initializer is not a candidate default |
| Alias target substituted as part of one of the preceding candidate-interface sites | Transparent: reject the enclosing candidate for dependent lookup/type/value evaluation failure | Alias expansion itself is not a definition-body barrier; cycles remain hard diagnostics |
| Nested template application within that candidate interface or transparent alias target | Dependent argument formation or no viable nested selection rejects the enclosing candidate; nested ambiguity remains a hard diagnostic | If nested selection succeeds, entering the selected non-alias definition body creates the hard-error barrier |
| Selected non-alias definition body, including nested definitions instantiated for their bodies | Hard diagnostic, even when the body was reached from an outer candidate probe | Do not catch this error back in an enclosing substitution context |
| Alias application outside candidate-interface checking | Hard diagnostic on invalid concrete expansion, or pending for genuinely unbound expressions | An ordinary alias application has no candidate to discard |

For an alias specialization, its substituted target expression is its candidate
interface: determine whether that target can be formed before choosing the alias
candidate. This applies the same interface-substitution rule rather than treating
an alias as a non-alias body. Once that target requires a separately selected
non-alias definition's body, the body barrier still applies. A primary alias
expanded after candidate selection has no remaining candidate fallback; failure
there is a hard diagnostic. Exact target identity is retained on success.

Dependence propagates through alias substitution and nested argument evaluation.
It does not propagate failure permission through the non-alias body barrier.
Record the active context in typed failure provenance so unwinding cannot change
a body error into SFINAE. Unsupported compiler operations, unexpected host
exceptions and resource-budget exhaustion are hard diagnostics, not evidence of
candidate nonviability. Ordinary supported evaluator failures caused by a
substituted operand (for example a kind mismatch) follow the table. Malformed
nondependent definitions remain hard regardless of when they are examined.

#### Required closure cases (semantic fixtures)

These specify expected outcomes; implementation must supply equivalent concrete
fixtures using the selected syntax. Keep a viable alternative candidate in the
candidate-rejection cases and permute declaration order.

1. Candidate constraint or pattern substitutes `T.Missing`, with T lacking that
   member: reject only that candidate; select the unique viable alternative.
2. Replace that lookup with `Extract<T>`, where
   `alias Extract[type T] = T.Missing`: same rejection and selection as case 1.
3. In a candidate interface, expand `alias Label[value V] = V + "_x"` with a
   substituted integer V: the supported string operation's operand-kind failure
   rejects the enclosing candidate. Direct `V + "_x"` there has the same result.
   The analogous invalid explicit caller expression before selection is hard.
4. A needed candidate default depending on T reaches `T.Missing`: rejection.
   A nondependent default referring to an unknown declaration is a hard error.
5. An alias target refers to a nondependent unknown declaration: hard diagnostic,
   even if the alias is reached while considering an otherwise rejectable candidate.
6. An outer candidate interface instantiates a nested non-alias template whose
   selected body has a failing member lookup: hard diagnostic. If instead its
   dependent argument formation fails before entering that body, reject only the
   outer candidate. If the nested selection is ambiguous, report hard ambiguity.
7. A selected definition body fails after unique selection: hard diagnostic,
   with no retry of less-specific candidates. Direct and indirect alias cycles
   are also hard diagnostics rather than an escape via another candidate.

Apply each interface test across templatable kinds where that interface slot
exists. No adapter may turn the alias example into a body error or suppress the
non-alias-body example by choosing a different specialization.

### Selected uniform declaration and specialization syntax

The operator accepted one spelling across all templatable declaration kinds:

```text
kind Name<parameters> existing_definition
specialize kind Name<arguments> existing_definition
specialize<parameters> kind Name<patterns> existing_definition
```

`kind` and `existing_definition` are explanatory placeholders, not new tokens.
Use the actual declaration keyword and its existing definition tail. For example:

```garns
type Item[type T] = T
specialize type Item[Text] = Text
specialize[type T] type Item[list<T]> = list<T>

intent Checked[type T]: T
specialize intent Checked[Text]: Text requires length($) > 0
specialize[type T] intent Checked[list<T]>: list<T>

record Box[type T] { item: T }
specialize record Box[Text] { item: Text }
specialize[type T] record Box[list<T]> { item: list<T> }

trait HasItem[type T] { item: T }
specialize trait HasItem[Text] { item: Text }
specialize[type T] trait HasItem[list<T]> { item: list<T> }

value Payload[type T] { item: T }
specialize value Payload[Text] { item: Text }
specialize[type T] value Payload[list<T]> { item: list<T> }
```

The same specialization prefix applies to modules and every other declaration
already permitted to be templated, retaining its existing definition syntax.
Alias examples below follow this same pattern. Ordinary declaration validity,
visibility, identity and shared specialization rules still apply. These selected
grammar extensions are not implemented yet.

### Settled template requirements and review checks

One shared binding, deduction, SFINAE, full/partial specialization and ordering
mechanism applies to every templatable declaration. Canonical evaluated values,
not expression spelling, determine value argument identity. Exact string matching
is selected; string-content patterns are deferred. Preserve nominal identity,
selected context and candidate isolation. These requirements are not open choices.

Reviewers check that integration follows these rules and specifies immediate
substitution contexts, hard-error boundaries and usable diagnostics consistently.
Those are contract-completeness checks, not requests to invent a second selection
policy. A focused gate covers primary/full/partial selection, ambiguity, SFINAE
isolation, dependent forwarding and nominal identity across declaration kinds.

### Review package

- ExpressionValues-DRAFT.md: immutable primitive values and evaluation results.
- This document: argument flow and declaration specialization.
- The alias section below: parameterized alias substitution and its boundaries.
- ScopesAndMigrator-DRAFT.md: context only; module-valued scope usage motivates
  string arguments but does not define the generic template system.


## Parameterized declarations and aliases

Status: review draft, 29 October 2026. Syntax and target kinds selected; not implemented.
The operator requested parameterized aliases analogous to C++ alias templates,
not merely naming an already-applied type. Scope here is this design document;
compiler implementation and external dependencies remain reference-only.

### Meaning

An alias declares its own parameters and substitutes supplied arguments into its
referenced type or definition. It can use shared value arguments, defaults and
forwarding governed by the template and value sections of this document.
Aliases may target all GARNS entity kinds, including types, modules, values,
callables and selected components. An alias preserves the target kind and status;
it is a reusable parameterized definition, not a storage allocation.

The existing record field form `use type_expr as name` applies a type expression
at a field-use site. It is not automatically a declaration of an alias family.
The selected new spelling declares the alias name and parameters first, followed
by `=` and the target. Existing target-first ordinary aliases remain valid:
plain `type` aliases currently have no template parameter clause and `alias`
currently refers to a path. The new parameterized/equality spelling is selected for implementation, not
claimed to parse today.

### Identity and substitution

Alias application preserves the referenced definition's bindings, selected owner
context and nominal identity. It does not turn equal primitive payloads into equal
nominal intents, invent a new nominal type or create a component. Alias names
remain available for source provenance and useful diagnostics.

Parameter substitution can fail. Only dependent failures in agreed immediate
candidate-substitution contexts participate in SFINAE. Malformed nondependent
aliases and failures outside those contexts remain diagnostics. Recursive alias
expansion must be detected and diagnosed, including indirect cycles.

Aliases support their own full and partial specialization families using the
same shared deduction, candidate-local substitution-failure and partial-ordering
rules as the other admitted template declarations. This is a selected operator
requirement, not an open policy choice. A referenced template can also select
its own specialization after alias substitution. Alias expansion still preserves
the selected target's identity; selection does not allocate storage.

### Settled alias requirements and review checks

- All GARNS entity kinds can be aliased; there is no type-only restriction.
- Declaration-first spelling, application and full/partial specialization syntax
  are selected below. Existing target-first ordinary aliases remain valid.
- Aliases use the same parameter kinds, defaults, visibility, capture, deduction
  and specialization rules as other templates.
- Preserve target identity and bindings while retaining alias provenance for
  diagnostics. These are complementary requirements, not alternatives.
- Dependent substitution failure follows shared SFINAE rules; hard errors remain
  hard errors. Direct and indirect alias-expansion cycles are diagnosed.

Review checks integration, consistent failure contexts and observable diagnostics;
it does not reopen these selected behaviors.

### Selected alias syntax

```garns
alias Storage[type T] = GeneralStorage<T>
specialize alias Storage[Text] = TextStorage
specialize[type T] alias Storage[list<T]> = ListStorage<T>
```

Application uses `Storage<Integer>`, `Storage<Text>` or `Storage<list<Integer>>`.
Primary, full and partial selection use the one shared template mechanism.
Nonparameterized `alias Ledger = Accounts` uses the same declaration-first form;
existing `alias Accounts as Ledger` remains valid. Targets can be any GARNS entity,
subject to ordinary kind and visibility checks. These grammar extensions are
selected, not implemented. This closes the alias spelling/target-kind decision.

### Focused evidence required before implementation acceptance

Exercise a parameterized alias referencing a type template, forwarding a constant
value, selecting a referenced specialization, preserving nominal identity and
selected context, and rejecting a recursive expansion. Include candidate-local
failure versus a hard definition error. Keep this a small contract-focused set;
no second resolver or evaluator belongs in the fixtures.

Review this draft together with the value and template-extension drafts, but
keep findings assigned to the contract that owns the rule. Module scope naming
and migrations are contextual consumers, not additional alias implementation scope.


## Small verification plan

- String construction rejects prohibited payloads and normalizes canonically
  equivalent spellings to equal values with equal hashes.
- Concatenation normalizes across a boundary between a base character and a
  combining mark, and returns a StringValue.
- Values cannot mutate; operations reject unsupported operand kinds.
- Large integers retain exact arithmetic, and Boolean is not accepted as Integer.
- List values preserve order, repetitions, nested canonical identities and
  immutability; typed empty lists work and untyped empty lists diagnose failure.
- Lists retain canonical identity through template binding and exact specialization.
- Actual module arguments preserve values through defaults and forwarding;
  equivalent literal/concatenated strings select the same specialization.
- Unsupported or runtime-dependent expressions report positioned resolution errors.

Keep these tests focused on the value/evaluation contract. Scope backend tests
remain responsible for physical identifier rules and collisions.

## Decision status and review purpose

No operator policy or syntax decisions remain open in this draft. Selected scope:
immutable StringValue, exact arbitrary-precision IntegerValue and ListValue;
Value API and EvaluationError; UTF-8/NFC and prohibited characters without a
Unicode version pin; ordinary argument expressions checked at resolution;
one shared template/specialization mechanism for all templatable declarations;
aliases for all entity kinds; and uniform declaration/full/partial syntax.
Other primitive numeric kinds and advanced string/list operations are deferred.

Review checks internal consistency, compatibility with the existing frontend,
precise failure boundaries and implementable completeness. A concrete missing
contract may be raised as a finding, but settled features are not an invitation
to reopen operator choices. Scope naming and migration remain contextual in
[ScopesAndMigrator-DRAFT.md](ScopesAndMigrator-DRAFT.md). Existing code has not
been changed to implement this design. Review agents remain paused until the
updated committed review object is dispatched.


### Byte markers versus string characters

The value contract rejects U+FEFF and U+FFFE. Source decoding has a separate
byte-level policy: FE FF and FF FE are UTF-16 byte-order signatures, while
EF BB BF is the UTF-8 BOM. Do not scan UTF-8 bytes for arbitrary FE/FF pairs
or confuse byte sequences with Unicode code points. The source loader's
encoding/BOM rules must be stated separately from StringValue validation.
