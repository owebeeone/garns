# Target naming and migration data

Status: frontend implementation candidate, 29 October 2026. The optional
`target_scope` create suffix and `target_name` resource header bind ordinary
module definitions and expose them through the graph API. Backend naming,
composition, collision checks and migration remain proposals below. Acceptance
of this frontend slice is recorded separately in TargetNaming-Verdict.md.

## Purpose and boundary

Let the GARNS author control physical naming independently of logical module and
creation paths. Preserve enough backend-produced state to plan migrations, with
explicit mappings or hints where structural differences cannot establish intent.

The resolved GARNS graph explorer/visitor remains the backend input. It preserves
logical paths, selected instances, resolved type arguments and expression ASTs.
Naming, record flattening, capability checks and migration planning belong to the
backend. GARNS resolves naming modules; it does not interpret their backend meaning.

## Target scope and target name

A creation may carry a `target_scope` referring to a bound module definition. `Tag`
and `Schema` are parameterized modules supplied by an inheritable library. Bound
module definitions can be passed or forwarded through module template parameters;
no storage component is created merely to carry naming metadata. The visitor
exposes the resolved module declarations and arguments. Module parameter defaults
make prefix the default position for both Tag and Schema; module specialization
is available where needed. These are illustrative library contracts; frontend attachment binding is implemented,
while backend recognition and naming interpretation remain deferred. Backend recognition uses their declaration contracts, not spelling
alone. No runtime function is involved.

Attachment syntax:

```garns
create Accounts as personal target_scope Tag<"crm">
create Accounts as personal target_scope Tag<"crm", prefix>
create Accounts as personal target_scope Tag<"crm", postfix>
create Accounts as personal target_scope Schema<"crm">
create Accounts as personal target_scope Schema<"crm", prefix>
create Accounts as personal target_scope Schema<"crm", postfix>
```

For each module, omitting the position is equivalent to passing `prefix`.
The selected keyword spellings are `target_scope` and `target_name`, with
underscores. They replace the earlier proposed `scope` and `naming` clauses.
`target_scope` supplies naming context; `target_name` supplies an object's base-name
specification. Neither changes the logical GARNS name or namespace.

The creation syntax addition is an optional `target_scope` suffix, taking
a module application. The resolver/visitor must carry its bound definition and
arguments without allocating storage; the backend supplies its naming meaning.

For a resource named `Accounts`, these could select `crm_Accounts`,
`Accounts_crm`, or table `Accounts` in schema `crm`. Explicit schemas and tags
may compose through nesting; schema prefix/postfix composition can produce flat
names such as `hr_payroll`. PostgreSQL schemas themselves do not nest.
Multiple Schema contributions along a creation path compose into one flat
schema name; Tag contributions compose the table name. Prefix/postfix positions
control contribution placement. Exact separators and accumulation precedence
remain to be specified.

The complete logical path is still available for identification and diagnostics;
it is not automatically flattened into the physical name. The backend rejects
unsupported naming modules or combinations and collisions after all transforms and
identifier rules. It does not silently add disambiguating suffixes. Table naming
is checked in the actual backend namespace; PostgreSQL tables and indexes share
a schema namespace.

Target-scope discrimination is not applied indiscriminately to columns. The backend
may retain nested records or flatten a path such as `value.upper` to
`value_upper`. It must preserve that field mapping and reject column collisions.

### Parameterized resource names

A resource may carry `target_name` with a library module supplying its requested
base name. For example, proposed syntax:

```garns
module AccountStore[value TableName: Text] {
    public record AccountRow {
        Id: Integer
    }

    public resource Accounts of AccountRow
        target_name Name<TableName> {
        identity(Id) supplied
    }
}

create AccountStore<"legacy_accounts"> as personal
```

The logical resource remains `Accounts`. The requested table base name is
`legacy_accounts`; applicable target-scope schema/tag transforms still apply.
The argument can be a literal or an ordinary forwarded template value. Attaching
the override to the resource lets different tables in one component be named
independently. A resource name choice does not itself establish migration
continuity or validate an existing table's structure.

### Library module definitions and imports

The definitions can live at the top level of their own GARNS library file;
an enclosing Naming module is optional. For example, proposed `naming.garns`:

```garns
export module prefix {}
export module postfix {}

export module Name[public value Name: Text] {}

export module Tag[
    public value Name: Text,
    public module Position = prefix
] {}

export module Schema[
    public value Name: Text,
    public module Position = prefix
] {}
```

`export` makes the declarations available across the file boundary. The public
template parameters already expose their bound arguments as module members;
they need no duplicate declarations in the body. `Name` is a value member and
`Position` is a module binding. Empty bodies intentionally carry only metadata.

Qualified access uses an ordinary import alias, without a wrapper module:

```garns
import "naming.garns" as naming
```

The proposed `target_scope` application can then use `naming.Tag<"crm">` or
`naming.Schema<"crm", naming.postfix>`; `target_name` can use
`naming.Name<TableName>`. Selected imports make bare names available:

```garns
import "naming.garns" as naming select {Name, Tag, Schema, prefix, postfix}
```

Both qualified and selected import forms were checked through the current
resolver using synthetic in-memory documents. Top-level module definitions,
default argument binding and access to public formals were also checked through
both frontend representations without imports. The standalone candidate route
still does not load imports. These checks do not implement either naming clause or
backend naming policy, nor constrain Position to only these two marker modules;
an unsupported binding remains a backend rejection.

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
target naming modules and backend lowering do that. Nor does merely loading it execute changes.

Mappings identify intended correspondence between old and new objects. Hints may
describe field moves, conversions or backfills. A matching path or structure can
provide evidence, but cannot prove continuity between identical personal and
company account instances. Ambiguous correspondence requires explicit input.

The backend consumes the old model, new model and migrator data to produce ordered
steps or actionable errors. A target naming change can imply a desired physical rename;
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

- Backend recognition and distribution of the naming library. Frontend grammar
  uses an optional create suffix and resource header respectively, each taking
  a module reference/application. The illustrative modules are also available in
  `examples/target-naming/naming.garns`. Module-based
  naming, public argument members and prefix defaults for both Tag and Schema
  are selected; the definitions above use supported template machinery.
  String/integer/list values, expression arguments, defaults, forwarding and
  specialization are implemented and accepted through the final values/templates
  gate. Template arguments admit ordinary expression syntax. Parsing does not restrict
  them to a special string-only subset. At creation resolution, require a
  compile-time string result for a string parameter. The initial evaluator
  supports literals, compile-time string parameter references, grouping and `+`
  concatenation. Unsupported evaluation, runtime dependence and wrong operand
  or result types are resolution diagnostics, not parser rejections. Preserve
  exact results through defaults, binding, forwarding and specialization identity.
  No implicit conversion is selected; further evaluator operations are deferred.
  Empty name arguments that use the receiving creation's name still need a
  concrete contract; they are not introduced by the required Name parameter above.
- Nested Tag/Schema composition, separators, defaults and precedence.
- Versioned physical-model snapshot format and applied-database marker.
- Concrete migrator syntax, durable object correspondence and supported initial
  transformation hints.

The retained PostgreSQL probe supplies learning and GARNS-to-SQL fixtures. The
replacement should exercise target naming, collision rejection, an additive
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

## Frontend explorer contract

`Declaration.target_scopes` returns an outer-to-inner tuple of creation
attachments along the selected ownership path. `Resource.target_name` returns
its resource attachment or None. Each TargetAttachment has a `module` declaration
view (with arguments, public bindings and constant values), `owner_path` as
original-case components, and read-only clause `origin`. These are metadata
views, not new logical identities or components. Static ABC implementers default
to no attachments. Shared components retain their actual creation scope rather
than acquiring the path of whichever consumer reached them.

The resolver validates ordinary module argument kinds, defaults and constant
expressions. It does not require Tag, Schema or Name spellings, execute a naming
function, flatten a path, or enforce backend policy. Unsupported policies belong
to the backend. The standalone candidate frontend records direct bound modules in
`InstantiationContext.target_scopes` and `target_names` keyed by owning occurrence;
its existing unsupported-resource-semantics diagnostics remain in force. It still
does not load imported documents. The promoted resolver and graph adapter support
imports and selected world closure.
