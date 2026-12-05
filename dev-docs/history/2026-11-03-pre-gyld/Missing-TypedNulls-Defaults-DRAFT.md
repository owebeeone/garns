# Missing, typed nulls and defaults — draft

Date: 1 November 2026. **Design draft: proposed semantics and spelling, not a
claim of implemented support.** The operator requested this specification after
distinguishing omission from explicit absence in target metadata and templates.

This task changes documentation only: this draft and links from the assertion
draft and metadata guide. Grammar, compiler/frontend code, dependencies and the
two verified example sources remain reference-only. No acceptance rows change.

## 1. Requirements and provenance

The discussion establishes these goals:

- A missing setting, an explicitly absent value and a supplied value are distinct.
- Typed absence retains its underlying type, so absent Text does not silently
  become absent Integer or select a specialization intended for it.
- Plain Text and Integer remain nonnullable by default. There is no implicit
  conversion of null into zero, false or empty text.
- Optionality concerns whether an input may be omitted. Nullability concerns
  whether a supplied value may be null. Keep those decisions separate.
- Defaults supply omitted values without overwriting explicit nulls or other
  supplied values. Unknown/pending resolution is not omission.
- Values, constraints, patterns and causes use the existing single Rust resolver
  and scheduler, not separate null/default evaluators.

The [schema IR contract](BackendSchemaIRSlice.md) already specifies independent
`presence`, `nullable` and `initialization`, logical Missing on optional omission,
and defaults that never replace explicit null. It is a bounded design contract;
it does not prove equivalent support in every current frontend or backend.

The detailed model and spellings below are proposals for implementation review.
In particular, the existing `optional T` / `optional[T]` implementation needs an
explicit compatibility disposition; this draft does not silently change it.

## 2. Semantic states

| State | Meaning |
|---|---|
| **Missing** | The slot has no supplied value; omission is known |
| **Null[T]** | A value was explicitly supplied as absence, retaining underlying type T |
| **Value(v:T)** | A present ordinary value, including empty text, zero or false |
| **Pending** | Required semantic facts are not yet established |
| **Failure** | Resolution or validation failed |

Missing and Null[T] are known states, not pending computations. A partially
resolved input can already have known presence or type while its payload is still
pending. Resolve predicates from facts actually known; never invent a value or
assume omission merely because a computation has not finished.

Missing is not a universal replacement for an unresolved name, invalid member,
failed default or unsupported operation. Ordinary failed lookup stays an error.
Only explicit presence-aware lookup/binding contracts can report known omission.

Host-language `None` or `Option::None` is not automatically a GARNS null. Existing
uses for absent syntax, absent results and missing metadata must be classified
before introducing language-level absence values.

## 3. Optional presence versus nullable payload

The canonical field contract has three independent parts:

1. **Payload type**, including whether it admits Null[T].
2. **Presence**, required or optional.
3. **Initialization**, none, default or derived.

| Presence | Nullable | Omitted, without initialization | Explicit null |
|---|---|---|---|
| Required | No | Error | Error |
| Optional | No | Missing | Error |
| Required | Yes | Error | Allowed, with the correct underlying type |
| Optional | Yes | Missing | Allowed, with the correct underlying type |

A valid default can supply a required field that was omitted. Being nullable
alone does not make omission legal. Being optional alone does not admit null.

### Proposed spelling

Use `null[T]` for a typed absence value. The provisional payload-type spelling is
`nullable[T]`, meaning a present T value or Null[T]. This uses the existing
bracketed-application convention; no per-type keywords such as `null_text` are
needed. These are proposed semantics, not currently working native examples:

```garns
module Label[value V:nullable[Text]] {}
module Quantity[value V:nullable[Integer]] {}

// Intended admission:
// Label[null[Text]]        accepted
// Quantity[null[Integer]] accepted
// Label[null[Integer]]    rejected
// A plain value V:Text rejects null[Text].
```

For fields, the existing `optional` field modifier can represent presence while
the payload constraint represents nullability:

```garns
module PresenceExamples {
    record Row {
        required_text: Text
        optional_text: Text optional
        required_nullable_text: nullable[Text]
        optional_nullable_text: nullable[Text] optional
    }
}
```

`nullable` is a working type-constructor name, not a settled addition to the
builtin registry. An equivalent explicit type-union design is possible. Type
alternatives must be types; `null[Text]` in this draft denotes a value, so it must
not accidentally be treated as an existing type-union arm.

Do not use `optional[T]` as the definition of nullable payloads in this draft.
Its current overlap is a reconciliation item in section 9.

## 4. Typed-null identity, admission and operations

Canonical Null[T] includes T's canonical type identity. Preserve nominal identity
where the language preserves it: unrelated nominal Text-based types must not
collapse solely because they have the same physical carrier. Transparent aliases
follow the existing canonicalization rules.

- Equal canonical typed-null values can share an identity and result record.
- Null[Text] and Null[Integer] have different identities and do not cross-match.
- Plain T excludes Null[T]; a nullable-T constraint explicitly admits it.
- Numeric zero, false, empty text and empty collections remain ordinary values.
- Null is not a pending Boolean or a reason to postpone an otherwise certain error.
- Arithmetic and other operations require explicit null handling where needed.
  Do not silently substitute a default, propagate SQL-style unknown, or manufacture
  a normal payload. Ordinary comparability/type rules still apply to operators.

Prefer explicit `null[T]` in reusable templates and ambiguous contexts. If bare
`null` is retained as a convenience, it may acquire a type only from an already
established, unambiguous expected contract. Do not infer its type from whichever
specialization would win: that makes admission and selection circular. Require
explicit typing when several possible underlying types remain.

Container and nested-nullability rules need explicit coverage. An absent list
and a list containing absent elements are different. Do not flatten nested
wrappers or erase element types without an adopted rule.

## 5. Missing and library sentinels

A nominal module such as `module Missing {}` already works as a specialization tag
for a module parameter. This was verified separately. It is not automatically a
value accepted by `value V:Text` or a native compile-time Missing constant.

Two levels must remain clear:

- **Logical Missing** belongs to the presence-aware slot/graph contract.
- **A library sentinel** is an ordinary nominal declaration used by that library's
  protocol. Its identity, not the spelling of its name, determines matching.

The implementation must make logical presence observable to templates/concepts
without overloading failed lookup. The exact exposed Missing value/tag and helper
spellings are still design choices. Do not introduce a magic interpretation of
every user declaration named `Missing`.

## 6. Defaults and initialization

For a field or explicit presence-aware setting:

| Input | Initialization/default behavior |
|---|---|
| Missing, with a default | Demand the default, then validate its result |
| Missing, optional, without a default | Retain Missing |
| Missing, required, without initialization | Error, even if nullable |
| Null[T], with or without a default | Preserve null; validate nullability/type |
| Present empty text, zero, false or other value | Preserve the supplied value |
| Pending input | Preserve the dependency; do not choose the default yet |
| Failed input | Propagate/classify the failure under existing rules; do not default it away |

Defaults are not truthiness-based fallback. They do not overwrite explicit null.
A default returning null requires a nullable destination. A default returning
Missing may leave an optional destination Missing; it cannot complete a required
field. Proposed V1 behavior applies the selected initializer once, rather than
repeatedly invoking it until a nonmissing result appears.

A pending or failed default remains pending or failed. Reuse normal binding,
type admission and causal classification; absence support must not turn every
default failure hard or soft irrespective of its existing boundary. Defaults can
read only the scope and parameter prefix permitted by the existing language;
later arguments must not leak into an earlier default.

Derived initialization is a separate contract. Preserve the schema IR's explicit
derived/default distinction and its restriction on caller assignment to derived
fields. This proposal does not weaken the bounded IR's nominal-type checks or add
implicit backend conversions.

### Template arguments are not optional record fields

Keep current argument binding explicit: an omitted positional argument uses its
declared default, or is an arity/missing-argument error. A nullable parameter does
not by itself permit omission. An optional field modifier does not authorize
positional holes or skipping an earlier required argument.

Proposed V1: an explicitly supplied Missing marker does not implicitly request a
template-argument default. It occupies an argument position and must satisfy the
declared library protocol or be rejected. Any default-request shorthand requires
a separate explicit rule. An empty argument pack is a known empty pack, not a
single Missing argument.

## 7. Specialization, concepts and assertions

Typed-null value formation and admission occur before normal pattern decisions.
For example, this is an intended partial-specialization case, not supported code:

```garns
module Pick[value V:nullable[Text], type T] {
    public alias Result = Text
}
specialize[type T] module Pick[null[Text], T] {
    public alias Result = Integer
}
```

The null pattern matches its typed null only. Null[Integer] is not admitted to
this family, and empty text does not match the null pattern. Keep existing
deduction, ranking, duplicate detection and matching-record ownership. Desired
coverage also includes type-parameter patterns such as `null[T]`; validate their
formation/deduction through the common traversal rather than a separate matcher.

Presence predicates need explicit contracts. Conceptually, callers must be able
to ask whether a setting is Missing, null or has an ordinary payload, with no
truthiness conversion. Predicate spellings are not reserved here. Reads of a
known presence/type fact need not wait for an unrelated payload computation.

`supports(M.Schema)` proves a member can be resolved, not necessarily that it has
a nonmissing, nonnull or nonempty value. A metadata contract must state which of
those properties it requires. The [assertion draft](Assertions-DRAFT.md) can then
produce a hard, library-defined diagnostic when that concept is false. Known
Missing and typed null do not count as generic pending inputs to an assertion.

## 8. Shared resolver and causal requirements

Use the shared Rust value/type identities, binder, scheduler and canonical
outcome/cause records. Add no pattern-only null representation, parallel default
interpreter or explanation-time re-evaluation.

Record presence/nullness causes precisely. A default choice depends on omission
and the default's actual inputs, not every argument in the surrounding pack.
Nullness/type checks must not borrow unrelated evidence to change failure
classification. Use appropriate existing facets or scope a common extension;
do not create a second causal evaluator for presence.

Actual in-run dependencies suspend/resume. Unbound generic contexts retain
symbolic outcomes; later concrete bindings receive their own canonical contexts
under the existing policy. Never mutate a prior symbolic result into Missing or
typed null merely to unblock a task.

The resolved graph must preserve presence, payload nullability, nominal type,
initializer choice and pending obligations. Backends must preserve Missing versus
null or explicitly refuse an unsupported mapping. SQL NULL is not an automatic
encoding for both. Payload/type support does not itself certify backend lowering.

## 9. Current implementation reconciliation

The following are observed distinctions, not implementation changes made here.

| Area and evidence | Current state | Reconciliation required |
|---|---|---|
| [Schema IR](BackendSchemaIRSlice.md), presence/nullability/initialization contract | Explicit independent axes; optional omission retains Missing; default never replaces explicit null | Preserve this contract; do not treat the bounded design as proof of all backend implementations |
| [Frontend field typing](../garns/frontend/resolver.py), `value_type` | An `optional` field modifier is wrapped as an `optional` type expression | Preserve a distinct presence flag instead of losing its meaning in one wrapper |
| [Frontend assignment](../garns/frontend/collection_types.py), `assignable` | An expected `optional` wrapper accepts the frontend's untyped null kind | Separate nullable payload admission from optional presence; enumerate affected existing programs/tests |
| [Frontend type formation](../garns/frontend/templates.py), `_resolve_type` and `compatible`; [expression formation](../garns/frontend/semantics.py) | Both optional spellings exist; null references have no underlying T; null-kind references compare compatible | Decide legacy-spelling compatibility and introduce typed-null identities without silently erasing T |
| [Native values](../native/values/src/value.rs), `Constant`, `Scalar`, `ConstantType` | Text, Integer, Boolean and lists; the flat type representation has no null/presence variants | Extend the common type/value representation coherently, including admission, canonical equality/hashing, containers and reporting |
| [Native patterns](../native/resolver/src/templates/specializations.rs), `pattern`; [constant formation](../native/resolver/src/templates/constants.rs) | The tested build rejects null arguments and full/partial null patterns with `E_CONSTANT_UNSUPPORTED`, before matching | Form typed null through the common value/type path, then use normal matching; keep negative controls for wrong typed nulls |
| [Argument binder](../garns/frontend/template_core.py), `bind_formals` | Omitted arguments invoke declared defaults; explicit arguments follow their own binding path | Preserve omission versus explicit null; do not infer argument omission from a nullable type |
| [Metadata examples](examples/target-metadata/README.md) | Text defaults are empty strings; absence and explicit empty text intentionally collapse | Preserve originals as controls; add presence-aware variants after support exists |

These observations are path-specific: parsing a type or admitting null in an
expression does not establish template-value binding or candidate coverage.
[Creation binding](../garns/frontend/creation_binding.py), `resolve`, also explicitly
rejects optional candidate-type syntax as unsupported. Include that route when
reconciling the two existing optional spellings.

The null-specialization probe used a captured native executable with SHA-256
`9bdf9b4683393f3bc2c0bf07af1a459f7812048c1d066920ba505bc31b0cef59`.
Null argument, full specialization and partial specialization cases failed as
above; ordinary controls resolved. A nominal module sentinel selected its partial
specialization correctly. These observations are build-specific, not a statement
that the language design prohibits null specialization.

### Compatibility decision still needed

The preferred canonical model separates presence from nullable payloads. Exact
handling of existing `optional T` / `optional[T]` source is not settled:

- Preserve a documented legacy interpretation temporarily, with an explicit
  migration to separate presence and nullable payload declarations; or
- Adopt revised source semantics with a dated compatibility decision and tests
  identifying changed behavior.

Neither option is adopted by this draft. The documentation correction that
motivated it is explicit: treating `optional Text` as an uncomplicated synonym for
nullable Text skipped the existing Missing-on-omission contract. Do not resolve
that inconsistency by silently repurposing old syntax during the Rust port.

## 10. What to try and how to accept it

Proposed staged work, to be scoped alongside the
[single-resolver migration](RustResolver-MigrationBacklog.md):

1. Settle exposed presence/nullable contracts, legacy spelling and the canonical
   typed-null/Missing representation. Inventory affected frontend tests and graph
   consumers. No independent resolver is introduced for compatibility.
2. Implement common formation, type admission, matching and ordinary operations;
   connect presence-aware binding/defaults to the scheduler and original causes.
3. Preserve the distinctions in the graph API, diagnostics and backend admission.
   Compare unaffected cases with existing behavior; record intended differences
   explicitly rather than calling them parity.
4. Add assertion-driven metadata examples once the assertion feature exists. Keep
   the current examples unchanged until replacement controls are verified.

| Acceptance case | Required result |
|---|---|
| Four presence/nullability combinations | Follow section 3, with and without defaults |
| Explicit null versus omitted input | Null is preserved; omission alone selects the default |
| Empty text, zero, false and empty pack | Remain supplied values; no default by truthiness |
| Correct/wrong typed null and nominal underlying types | Correct admission and distinct canonical identities |
| Null in ordinary and partial/full template patterns | Common formation/matching, with no type guessing or special matcher |
| Missing library module marker | Nominal module matching works without becoming a universal value |
| Missing required field and omitted nullable argument | Correct errors unless an applicable initializer/default supplies them |
| Pending/failed input or default | No fabricated omission, null, success or fallback |
| Default scope and sibling evidence | Earlier-parameter scope and decisive causes are preserved |
| Presence-aware lookup versus typo/invalid member | Only the declared optional path produces Missing |
| Metadata input assertion | Distinguishes member existence, Missing, null and a valid payload |
| Repeated imports/instantiations and shared packs | Shared results; no repeated proof/default work hidden in projection |
| Graph and backend mapping | Missing/null distinctions and types survive, or unsupported mapping refuses |

Still open: final nullable type spelling, explicit Missing exposure, legacy
`optional` compatibility, exact nested-nullability normalization, and any optional
bare-null shorthand. These are design choices, not permission to collapse the
states or claim unsupported Rust/backend coverage.
