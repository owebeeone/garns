# Schema elaboration

Status: exploratory design draft, 30 October 2026. Documentation only; not
implemented or implementation-ready. Initial exploratory GO is recorded in
Elaboration-ReviewVerdict.md; the linked post-review argument-classification
amendment requires a new dual review. Proposed spelling is illustrative.

## Purpose and original direction

Build complete logical schema definitions from template arguments and composition,
then validate functions and relationships against those concrete definitions.
The operator identified two separate workstreams: this configuration/generation
capability and database lowering. This document specifies the former boundary;
it does not make it a prerequisite for completing ordinary lowering.

Operator-selected direction from the discussion:

- Supersede alias ID: ordinary identifiers retain ordinary lookup semantics.
- Permit explicit computed identifiers, provisionally `[expression]`, in identifier
  positions, including declaration names, reference segments and type names.
- Keep generation in template resolution; no separate late schema-resolution pass
  is needed for the described inputs.
- Treat each concrete application as three dependency stages: determine structure
  and names; build effective symbol tables; resolve/validate completed definitions.
- Compose record chunks structurally, without implying inheritance/subtyping or
  storage allocation. Exact composition spelling and policy details remain proposed.
- Use specialization to drive recursive construction. Heterogeneous variadic
  parameters are a separate project, specified in VariadicTemplates-DRAFT.md.

This is the successor discussion to IdentifierAliases-DRAFT.md, not permission to
implement that withdrawn alias mechanism under another name.

## Scope and reference-only boundaries

Describe computed identifiers, effective declarations, record composition,
reference binding, validation staging, provenance and failure/identity rules.
Reuse the accepted shared binding/evaluation/substitution/specialization owners.
No new per-node selection engine or source-text substitution is proposed.

Variadic syntax, pack deduction and forwarding remain owned by
[VariadicTemplates-DRAFT.md](VariadicTemplates-DRAFT.md). Migration-hint operation
semantics and backend naming/lowering are separate contracts. External projects,
compiler source, tests, parser/native runtime and backend code are reference-only
for this document. No implementation changes, database operations or new dependencies
are included in creating this draft.

Current canonical grammar is strict LALR with direct CST v2 and matching optional
Rust/Python runtimes. Any future syntax must retain that architecture; raw authored
syntax must not be renamed or rewritten into a compatibility AST.

## Computed identifier contract

`[expression]` supplies exactly one identifier at a semantically identified name
position. The spelling is provisional: ordinary expression indexing already uses
brackets, so strict LALR/token/role conflicts must be tested, not assumed absent.

Evaluate in the declaration's captured template environment using the shared
constant evaluator. Require a validated StringValue and then apply the identifier
rules of that position. Existing NFC/prohibited-character validation is necessary
but not sufficient: the current NAME token uses ASCII letters/underscore followed
by letters/digits/underscore. Dots, whitespace, invalid starts and forbidden
keywords cannot inject syntax. Do not sanitize, concatenate path strings, coerce
integers implicitly, or execute arbitrary host functions.

A computed name may declare a type, but a computed reference used as a type must
still resolve to an admitted type entity. If the type itself is already available,
a type parameter remains preferable to recovering it by string lookup.

Generated output is final for that position; never interpret it as another name
expression or alias binder. Each computed segment in a qualified reference is
separate. Existing static-only path restrictions still apply: a computed name
cannot conceal call/index/application suffixes or bypass name admission.

Ordinary references bind to declaration identities once names are known. The
computed spelling is not a global identity key or a source macro. Migration
baseline addresses, string literals, keywords and comments are not identifier
positions to rewrite.

## Three dependency stages per concrete application

### 1. Bind, select and determine structure/names

Form scalar/pack arguments and select specializations through shared services.
The VariadicTemplates-DRAFT.md classification amendment requires one stable kind
per concrete pack element, ordinary lexical lookup without reinterpretation, and
existing hard errors for concrete explicit nested-application failures. Typed
unpacking checks those bindings; it does not assign whichever kind a candidate
prefers. Pending kinds retain their captured environments. No qualifier syntax
is assumed or required by the example. Formation and selected-body work remain
subject to the existing cycle/resource and speculative-publication boundaries. Determine included chunks and evaluate dependent declaration names.
Retain authored declarations by stable binder identity even before names exist;
formal bindings and already-known lexical declarations remain available.

Generic templates may remain pending. Name expressions cannot assume an effective
member table is already complete. Track actual dependencies; allow already-stable
prerequisites to resolve and diagnose cycles that cannot be discharged. This is a
logical dependency ordering, not a global demand to resolve every name in the
program before any other lookup. Existing guard checks needed during selection
retain their current ownership and hard/dependent boundaries.

### 2. Assemble effective symbol tables

Create an immutable application-specific inventory of contributed declarations
and computed names. Check collisions across all contributions, including local
members, before claiming the concrete scope is complete. Do not let existing
local-over-trait lookup precedence silently choose a winner.

Forward references use the complete effective inventory, not declaration order.
Rejected/pending construction cannot publish a successful scope, references or
cache entry. Shared template ASTs and original symbol inventories remain unchanged.

### 3. Resolve bodies and validate

Bind member/type/function references to effective declarations. Validate field
types, defaults, constraints, cross-field expressions, identity/reference paths,
function parameters/results/effects and relationships using those concrete shapes.
Resolve dependent obligations before accepting a concrete materialization.

A nonexistent generated member is a positioned semantic error, not a successful
empty result. Existing independent-definition errors, ambiguity, cycles, exhausted
budgets and selected non-alias body errors remain hard. Do not turn arbitrary
construction failures into candidate fallback.

The lowering boundary receives the complete logical graph. Physical table,
column, namespace and procedure names remain backend choices; this document does
not defer logical fields used by function validation until backend execution.

## Flat record composition

Provisional syntax:

```garns
record Combined {
    include IdentityFields
    include ContactFields
    active:Boolean
}
```

An include names a selected, bound record or trait contribution. The result is a
single flat record with its own identity. No subtype relationship, shared storage
or extra table follows from inclusion.

Proposed strict rule: independently contributed declarations with the same final
name conflict even when their types match; a local field cannot silently override
an included field. Report both source origins, bound inputs and the effective name.
There are no automatic suffixes. Repeated paths to the same bound contribution
and intentionally separate uses of a chunk require a precise deduplication policy;
that remains open rather than silently selecting one.

Carry field types, defaults, constraints, handlers and annotations with their
bindings and origins. References between contributed members must follow the
corresponding effective member identities. References to external definitions
retain lexical binding. Decide how an explicit reference to the source record
differs from a reference to the destination/self; never blindly rebind every
reference that has matching spelling.

Record-local rules and field metadata may be contributed. Resource identity,
uniqueness, storage and relationship policies remain at their declared owners;
including a value shape does not automatically clone those resource-level contracts.
Migration hints remain attached with their version selectors and provenance;
the migrator interprets them. Whether/how annotations combine or conflict must
be specified before claiming metadata-preserving composition.

## Combined example with the separate variadic facility

Every new syntax form here is proposed. The example illustrates dependency use,
not an extension of the variadic specification.

```garns
module Field<public value Name:Text, type T> {
    public type Item = T
}

module FieldsFrom<...Specs>;

specialize module FieldsFrom::<> {
    public record Row {}
}

specialize<module First, ...Rest> module FieldsFrom::<First, Rest...> {
    public record Row {
        include FieldsFrom::<Rest...>.Row
        [First.Name]: First.Item
    }
}

module Demo {
    public alias Row = FieldsFrom::<
        Field::<"id", Integer>,
        Field::<"label", Text>
    >.Row;

    public predicate Valid(x:Row) = x.["id"] > 0
}
```

Expected effective Row contains id:Integer and label:Text. The predicate must bind
to that id field and validate as Integer comparison. The recursive family stops
at an empty pack; the one-element Field modules are ordinary bound module inputs.
The example includes the tail before the head, so the illustrative field order
is label then id. Composition order, rather than packet capture order, controls
this choice; do not claim a different order without changing the composition rule.
A future field-specification contract could carry more properties, but this example
does not yet prove constraint or migration-hint transfer.

## Effective identity and consumer agreement

Maintain one authoritative effective-member view for lookup, type validation,
reference tracking, graph visitors and lowering. Field origin alone is not its
new owner identity. Keep the source declaration, include path, selected template
bindings, destination owner and per-use provenance available without equating
separately created instances.

Cache keys must include the applied definition, selected contributions, bindings
and relevant naming inputs. Preserve order where observable. No failed/pending
result can masquerade as a completed shape or leak into another application.

## Existing feasibility evidence

[RecordComposition-Probe.md](RecordComposition-Probe.md) and its runnable fixtures
compare two trait groups with an equivalent explicit flat record through both
Python and native parsers, actual semantic validation, graph views and the existing
PostgreSQL DDL probe. Observations:

- Trait field accesses validate, but graph enumeration exposes only local fields.
  The supplied identity then fails DDL mapping because its column is absent.
- The equivalent explicit flat record validates, exposes all fields, and produces
  both probe tables with distinct instance/field identities.
- A nonexistent member is a positioned semantic error.
- Local-over-trait declarations can be accepted; conflicting trait fields become
  ambiguous on use. Neither is sufficient for the proposed eager collision policy.

These are concrete implementation gaps relative to composition, not a proof that
traits cannot support it. The probe does not fix production code or certify
constraint rebinding, computed names, migration hints, recursive construction,
self references or general performance. Predicate validation is not automatic
installation of a database CHECK or stored procedure.

## Minimum acceptance traces

- Fixed/computed names in declaration, reference and type positions; invalid names,
  reserved tokens, Unicode/StringValue distinctions and no source injection.
- Two applications with different naming inputs; two creations with identical
  inputs retain independent identities; original AST and template tables unchanged.
- Known and pending names, forward references, a real name-dependency cycle,
  changing specializations and no stale missing-member cache.
- Two chunks plus local fields; two/four-field recursive construction; mixed-type
  variadic specification input once that separate feature is accepted.
- Cross-field constraint/default references, external lexical references,
  destination self versus explicit source references and legal recursive types.
- Collision and diamond/repeated-use cases under the chosen policy, including
  conflict with an unused member and computed names colliding after evaluation.
- Metadata, migration selector and origin preservation; unsupported metadata
  combinations must be explicit diagnostics rather than silent drops.
- Function validation against complete generated records, identity/relationship
  paths, complete graph enumeration and explicitly mapped SQL-probe columns.
- Existing causal SFINAE, hard-error and selected-body boundaries; no speculative
  publication, captured-binding leakage or hidden independent sibling errors.
- Matching Python/native CST documents and positioned diagnostics; strict LALR
  conflict checks and representative size/recursion performance measurements.
- Equivalent behavior across both frontend routes through shared owners.

## Details still to settle

1. Exact computed-identifier grammar in every name role, including parameters,
   labels, imports/exports and static metadata; forbidden positions need diagnostics.
2. Whether structural inclusion extends trait conformance or has its own clause;
   source-kind admission, visibility and a complete effective-member inventory.
3. Duplicate/diamond semantics, field ordering, conflict reporting and whether any
   explicit override mechanism is desirable. Silent precedence is not the proposal.
4. Identity-based rebinding, source/self references, cross-chunk requirements and
   supported metadata-combination rules.
5. Name-expression operations, including deterministic integer-to-string conversion;
   dependency/cycle and scope-publication rules before final tables exist.
6. Effective graph/provenance API and cache contracts, plus recursion/resource policy.

Next step: settle these policies and review this draft before planning compiler
implementation. Variadic template policy stays in its separate document.
