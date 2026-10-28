# GARNS expression values

Status: review draft, 29 October 2026. Proposed new library; no implementation
or dependency selection is made by this note. Scope: this document and a link
from the scope-naming draft. Parser, resolver, backends and external libraries
are reference-only for this design change.

## Purpose

Provide application-specific, immutable objects for the evaluated values of
GARNS expressions. Start with strings and numeric values. The same value rules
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

## StringValue

Store Unicode text backed by Python `str`, normalized to NFC. Reject U+FEFF
under the selected no-BOM-character policy; do not silently remove it. Reject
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

Use Python's standard Unicode normalization support. Record the Unicode-data
version in reproducibility metadata where evaluated values affect build
identity; the exact version policy remains a review decision.

## Numeric values

Include IntegerValue in the initial library, preserving exact arbitrary-precision
integers and rejecting Boolean payloads. Basic integer arithmetic must retain
exactness and return GARNS values. Addition, subtraction, multiplication and
unary negation are the proposed initial arithmetic operations, with equality
and inequality. Further operations need declared semantics and tests.

Do not implement all GARNS numbers by converting to Python float. Other numeric
kinds must follow the language's existing ExactNumber and Float64 contracts.
The representation and initial support for those kinds need review before
implementation: decimal versus rational exactness, precision/rounding context,
division, overflow for bounded kinds, infinities, NaN and signed zero all affect
evaluation and specialization. Unsupported kinds must be diagnosed explicitly.

Cross-kind numeric equality, promotion and canonical identities are deliberately
not inferred from Python behavior. For example, whether an exact integer and
an exact decimal with the same mathematical value match is a language decision.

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

## Small verification plan

- String construction rejects prohibited payloads and normalizes canonically
  equivalent spellings to equal values with equal hashes.
- Concatenation normalizes across a boundary between a base character and a
  combining mark, and returns a StringValue.
- Values cannot mutate; operations reject unsupported operand kinds.
- Large integers retain exact arithmetic, and Boolean is not accepted as Integer.
- Actual module arguments preserve values through defaults and forwarding;
  equivalent literal/concatenated strings select the same specialization.
- Unsupported or runtime-dependent expressions report positioned resolution errors.

Keep these tests focused on the value/evaluation contract. Scope backend tests
remain responsible for physical identifier rules and collisions.

## Review decisions

Confirm the public value API and typed error shape, the initial numeric operation
surface, ExactNumber/Float64 representation and cross-kind rules, and the
Unicode version policy. Scope naming and migration architecture remain in
[ScopesAndMigrator-DRAFT.md](ScopesAndMigrator-DRAFT.md).
