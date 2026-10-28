# Scope naming and migration data

Status: review draft, 29 October 2026. This records the current proposal, not an
implemented grammar or migration contract. Deliverable: this short design note.
Compiler, backend, existing renamer code and external dependencies are reference-only;
this note does not modify or remove them.

## Purpose and boundary

Let the GARNS author control physical naming independently of logical module and
creation paths. Preserve enough backend-produced state to plan migrations, with
explicit mappings or hints where structural differences cannot establish intent.

The resolved GARNS graph explorer/visitor remains the backend input. It preserves
logical paths, selected instances, resolved type arguments and expression ASTs.
Naming, record flattening, capability checks and migration planning belong to the
backend. GARNS resolves scope modules; it does not interpret their database meaning.

## Scopes select names

A creation may carry a `scope` referring to a bound module definition. `Tag`
and `Schema` are parameterized modules supplied by an inheritable library. Bound
module definitions can be passed or forwarded through module template parameters;
no storage component is created merely to carry naming metadata. The visitor
exposes the resolved module declarations and arguments. Module parameter defaults
should make prefix the default Tag position; module specialization is available
where needed. These are proposed library contracts, not implemented scope support. Backend recognition uses their declaration contracts, not spelling
alone. No runtime function is involved.

Illustrative syntax only:

```garns
create Accounts as personal scope Tag<"crm", prefix>
create Accounts as personal scope Tag<"crm", postfix>
create Accounts as personal scope Schema<"crm">
```

For a resource named `Accounts`, these could select `crm_Accounts`,
`Accounts_crm`, or table `Accounts` in schema `crm`. Explicit schemas and tags
may compose through nesting; schema prefix/postfix composition can produce flat
names such as `hr_payroll`. PostgreSQL schemas themselves do not nest.

The complete logical path is still available for identification and diagnostics;
it is not automatically flattened into the physical name. The backend rejects
unsupported scope modules or combinations and collisions after all transforms and
identifier rules. It does not silently add disambiguating suffixes. Table naming
is checked in the actual backend namespace; PostgreSQL tables and indexes share
a schema namespace.

Scope discrimination is not applied indiscriminately to columns. The backend
may retain nested records or flatten a path such as `value.upper` to
`value_upper`. It must preserve that field mapping and reject column collisions.

## Save the applied physical model

The migration baseline is the backend's physical model of the successfully
applied database: selected schemas, tables, columns, types, keys, constraints,
indexes, generated functions and relevant logical-to-physical associations.
This is the lowering result, not a serialized copy of the GARNS resolver.

Lower the new GARNS graph to a desired physical model and compare it with this
baseline. Retain backend/model format versions and configuration needed to
interpret the baseline. Bind it to the database's applied revision and validate
the live database against it before migration. Advance the baseline only after
successful application and verification; a proposed build is not an applied state.

The snapshot encoding is undecided. JSON, pickle and source reconstruction were
discussed; none is selected by this proposal. Choose the representation around
the physical model's durability requirements rather than resolver object layout.

## Migrator data explains transitions

The former renamer responsibility is recast as a **migrator** artifact containing
migration mappings and extra hints. It does not determine current physical names;
scopes and backend lowering do that. Nor does merely loading it execute changes.

Mappings identify intended correspondence between old and new objects. Hints may
describe field moves, conversions or backfills. A matching path or structure can
provide evidence, but cannot prove continuity between identical personal and
company account instances. Ambiguous correspondence requires explicit input.

The backend consumes the old model, new model and migrator data to produce ordered
steps or actionable errors. A scope change can imply a desired physical rename;
it does not authorize a drop-and-create or establish data continuity by itself.
No unmatched object is silently dropped. Unsupported transformations are reported.

Keep the initial consistency rules small: routine additions account for all
existing objects; pure path reconciliation supplies explicit one-to-one mappings.
Splits, merges, destructive changes and sophisticated restructuring tooling are
follow-on work, not inferred from similar names or equal object counts.

## Shared lowering result

Database creation scripts, migration plans and generated Rust/Python query code
must agree on the selected physical mapping. Application generation additionally
needs query parameters, result decoding, transactions and placement of library
calls that have no admitted database equivalent. These are future implementation
requirements, not capabilities established by the current probe.

## Review decisions still open

- Exact `scope` grammar and library module declarations. Module-based scopes are
  selected; string-valued template arguments still need implementation, together
  with binding and forwarding. Template arguments admit ordinary expression syntax. Parsing does not restrict
  them to a special string-only subset. At creation resolution, require a
  compile-time string result for a string parameter. The initial evaluator
  supports literals, compile-time string parameter references, grouping and `+`
  concatenation. Unsupported evaluation, runtime dependence and wrong operand
  or result types are resolution diagnostics, not parser rejections. Preserve
  exact results through defaults, binding, forwarding and specialization identity.
  No implicit conversion is selected; further evaluator operations are deferred. Position markers, prefix defaults and empty
  arguments that use the receiving creation's name need concrete definitions.
- Nested Tag/Schema composition, separators, defaults and precedence.
- Versioned physical-model snapshot format and applied-database marker.
- Concrete migrator syntax, durable object correspondence and supported initial
  transformation hints.

The retained PostgreSQL probe supplies learning and GARNS-to-SQL fixtures. The
replacement should exercise scope naming, collision rejection, an additive
migration, and a path change with explicit continuity. Earlier complete-renamer
proposal plans are superseded here at the design level; existing code is retained
until a replacement is implemented and verified.


### String argument syntax note

The proposed immutable value library and its string/numeric evaluation contracts
are described separately in [ExpressionValues-DRAFT.md](ExpressionValues-DRAFT.md).

The selected template-argument operator is `+`, for example the proposed
`Tag<"crm" + "_" + "sales">`. The existing general expression grammar has a
separate `++` concatenation production. Implementation must explicitly reconcile
that distinction and test argument parsing near closing angle brackets; this note
does not silently change general runtime string-expression semantics.
