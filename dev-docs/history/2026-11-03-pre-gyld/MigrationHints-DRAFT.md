# Module-based migration hints

Status: design draft for operator review, 29 October 2026. Documentation only;
no grammar, resolver, backend, existing renamer or migration implementation changes.
External dependencies and the parallel expression-values/template work are
reference-only. Examples are synthetic, proposed syntax, not implemented features.

## Selected direction

GARNS supplies a general optional attachment of a module definition, applied or
unparameterized, to a declaration. Libraries define hint modules and their
parameters. Migration plugins interpret their meaning, validate them against
the applied baseline and desired model, and produce a migration plan.

Rename, move, split, merge, backfill and backend-specific operations are not
language keywords or a closed frontend enumeration. Adding a new hint contract
requires a library/plugin implementation, not a new grammar production for that
operation. GARNS resolves the module and ordinary parameters and exposes them
through the resolved graph explorer. Merely binding an attachment does not create
a component, execute a migration or choose a physical name.

This follows the module-based `scope Tag<...>` / `scope Schema<...>` proposal in
ScopesAndMigrator-DRAFT.md. Scopes describe desired naming; migration hints
describe a transition from an applied state. They are distinct attachments.

## General attachment proposal

Use a repeatable `hint` clause carrying an ordinary module reference/application.
The exact placement is proposed for review, not a selected grammar decision:

```garns
DisplayName: Text hint OnTransition<
    "revision-1", "revision-2",
    RenamedFrom<OldField<["Personal", "Accounts"], ["Name"]>>
>
```

Here the receiving field is the destination, so the operation need not repeat
its current name. The library modules have these illustrative responsibilities:

| Module | Responsibility |
|---|---|
| `OnTransition<From, To, Operation>` | Identifies the one transition for which an operation applies |
| `RenamedFrom<Source>` | States intended continuity with the source object |
| `OldField<ResourcePath, FieldPath>` | Identifies a historical field through structured baseline addresses |

All three are ordinary library-defined modules; these names are examples,
not special spellings recognized by the GARNS compiler. Recognition by a migrator
uses the resolved library declaration contract, not an unqualified string name.
An unparameterized module carrying fixed metadata is equally admissible.

The visitor must expose the attachment, owning declaration, applied module,
parameter bindings and source origin. It must preserve the normal distinction
between a bound definition and a created component. Existing template evaluation,
binding, defaults, aliases and forwarding rules apply; hints need no separate
argument evaluator.

Attachments are needed on resources/creations, fields, types, relationships and
other declarations that a backend maps to managed objects. Schema-level or owning
module attachments must also be possible: a removed field/table has no declaration
in the new schema on which to put its own hint. A split, merge or multi-object
operation likewise needs an enclosing attachment with explicit destinations.

## References: current fields versus historical fields

GARNS already has field-related references and parameter kinds. In particular,
the existing `role` parameter mechanism admits a resolved field; this is not
limited to passing a string. The grammar also includes `fields`. These existing
categories must not be mistaken for a universal historical-field reference API.

A current-field reference can retain its resolved declaration, selected owner
and bindings. A field that has disappeared is absent from the current graph.
The compiler must not pretend that its former path resolves there or change
ordinary name lookup to search arbitrary old versions.

For the first design, historical references are ordinary library modules carrying
an address to interpret against the selected baseline. String-valued parameters
can supply address components, but the source should be structured: resource
instance path separately from nested field path, plus any required object kind
or captured identity. Do not make consumers split an opaque dotted string.
Addresses must distinguish two creations of the same resource declaration.

`OldField` above is one proposed representation, not a new primitive field kind.
The migration plugin resolves it using the old physical model's retained logical
associations and selected-instance information, then obtains the actual managed
column(s). A saved baseline must retain sufficient associations for this lookup.
If it does not, the hint must identify a supported baseline object identifier or
explicit physical address instead; do not guess from the spelling of new paths.

Nested logical fields can map to several physical columns after backend flattening.
Preserve that correspondence. A logical rename is not automatically a single
column rename, and changes to the desired scope/name may be independent of
logical continuity.

The receiving declaration usually provides the current destination implicitly.
Operations involving multiple destinations can accept current entity references
where supported. Typed baseline handles could be added later if they reduce
friction; they are not required to invent a second graph inside the compiler.

## Version applicability

Each migration hint must identify its applicability. The selected direction is
an explicit source applied revision and target revision, scoped to the database
or deployment lineage being migrated. Exact revision identity matters; do not
infer applicability from numeric ordering or from the word "previous".

An `OnTransition` wrapper is a proposed common library contract, so operation
modules can focus on their own parameters. Equivalent transition metadata may
be provided by a containing migration bundle if its scope is explicit and the
plugin sees the same complete effective transition.

- A hint matching the current baseline-to-target transition is active.
- A recognized hint for another transition is inactive; it need not be removed
  from source after its transition has been applied.
- An active hint referring to missing, ambiguous or incompatible objects is an
  error, not an inactive hint.
- A database already at the target does not replay the transition. Advance the
  applied baseline only after the migration succeeds and is verified.

Do not label a hint inactive merely because the plugin cannot understand it.
An unsupported active hint intended for that migration backend must produce an
actionable error. Backend-qualified contracts may select a backend explicitly;
unsupported unrelated-backend annotations must be distinguished from missing
support for the selected backend.

## Intent and validation

Hints are explicit author-supplied migration intent, not heuristic suggestions
that the planner may silently override. They must still validate:

1. Verify the live database and applied revision against the saved baseline.
2. Lower the new graph to the desired physical model using the naming scopes.
3. Select active hint modules and resolve their old/current object references.
4. Check source/destination existence, ownership, identity and transformation
   compatibility. Detect conflicting claims and contradictions with the diff.
5. Use validated intent plus the model diff to build ordered operations, or
   report the missing information or unsupported operation.

A rename normally has one source and one destination. Two hints cannot quietly
claim the same source as different renames. Splits and copies may intentionally
use one source for several destinations; that relationship must be expressed by
an operation contract that defines it, rather than a universal one-to-one rule.

Structural differences alone cannot specify how rows correspond during a move,
which rows go into which table during a split, or what to do with conversion
failures. The hint modules may supply mappings, expressions, conflict policies,
backfills or references to external migration functions. Runtime work is executed
by the migration backend/runtime, never during GARNS resolution.

If a diff can determine an additive operation without a hint, no redundant hint
is required. Unresolved continuity, destructive operations and missing data rules
must remain visible rather than defaulting to drop-and-create.

## Extensible operation inventory

The following are potential library contracts, not required built-in language
constructs or a promise that every backend implements them initially:

- Add/remove/rename tables; move them between physical namespaces.
- Add/remove/rename fields; move fields between tables.
- Convert types or representations; flatten/reconstruct records.
- Split, merge or copy tables and distribute/combine their rows.
- Change keys, relationships or cardinality and remap dependent references.
- Add/remove/change constraints, defaults and generated expressions.
- Transform, backfill, deduplicate or seed data; repair invalid existing rows.
- Add/remove/change indexes and generated routines/views/triggers.
- Backend-specific storage and execution operations.

There is no fundamental restriction on describing an operation with a module.
Whether the plugin can plan and execute it depends on sufficient parameters,
baseline metadata and backend support. A new operation may require a handler,
without requiring a new GARNS keyword.

## Relationship to scopes and migrator artifacts

The desired physical model remains the output of backend lowering. The saved
applied physical model remains the migration baseline. Annotated modules provide
input to the migrator artifact/plan; they do not replace either model or change
the resolved-graph explorer into a serialized backend IR.

The migrator artifact should record which transition and validated hints produced
the plan, including resolved old/new object associations and source provenance.
It can also hold explicit reconciliation supplied by tools. Source annotations
and tool-generated hints should meet the same plugin contract, rather than
becoming competing interpretations of a rename.

## Implementation outline and review questions

No implementation is authorized by this document alone. First settle:

- Exact `hint` attachment grammar, multiplicity and eligible declaration sites.
- How attachments inherited through module composition retain the correct
  selected owner, and whether an explicit override replaces or adds hints.
- The common transition wrapper/bundle interface and revision-lineage source.
- The historical address contract and metadata the physical baseline retains.
- Library declaration identity, backend selection and unsupported-hint diagnostics.

Then implement one general attachment/explorer mechanism and one backend/library
slice, using existing shared module binding. Start with a revision-scoped field
rename: build/apply version one, lower version two, resolve the hint against the
old baseline, generate the transition and verify names, structure and preserved
data. Add only the operation handlers needed for subsequent examples.

Tests should cover current role references versus historical addresses; two
instances of one resource; nested/flattened fields; active and stale transitions;
missing and multiply claimed sources; removed-object attachments on owners;
unsupported active hints; baseline drift; replay prevention; and failure before
the applied revision advances. SQL output goldens and backend execution validate
the migration result; frontend tests validate binding and information preservation.

Related: ScopesAndMigrator-DRAFT.md, ExpressionValues-DRAFT.md and Concepts-DRAFT.md.
