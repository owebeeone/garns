# Backend plugin interface

Status: revised draft design after initial dual review, 28 October 2026.
Capability-admission scaffold exists; the revised IR/lowering contract is not yet implemented.

## Scope and requirement provenance

The user requested backend plugins inside GARNS, an interface shared by PostgreSQL,
MongoDB and SQLite, explicit database versions, and errors when a selected target
cannot preserve a requested feature. All three exercise the interface together;
the abstraction must not assume relational storage or reduce every target to the
least capable backend.

This increment adds `garns/backends/`, three capability profiles and common
admission tests. Dependencies, application schemas and runtime architecture drafts
are reference-only. No database driver, connection, frontend grammar change, schema
generator, runtime implementation or migration executor is introduced here.

## Boundary

The compiler resolves source and template selection once. A future semantic
lowerer supplies a backend-neutral, fully instantiated model with exact resource
and callable identities, concrete type arguments and source provenance. Backend
plugins do not reparse GARNS or resolve names independently.

The contract separates three operations:

1. `describe`: identify the plugin/API revision and the requirement vocabulary it
   understands. This is not a declaration that every feature is supported.
2. `admit(profile, requirements)`: check exact requirements against a selected
   engine version, topology, compatibility settings and configuration. Produce a
   disposition, reason and conditions for each requirement.
3. `lower(request, mapping, profile)`: proposed next boundary, producing a structured
   target program, bindings and startup checks, or positioned diagnostics. It must
   perform admission itself so callers cannot bypass it. This operation is not
   implemented in the initial profiles.

PostgreSQL and SQLite physical programs can include SQL statements; MongoDB needs
collection/index/validator descriptions and native command/pipeline plans. The
common result is an artifact envelope, not a mandatory SQL string.

`LoweringRequest` explicitly contains `schema`, `purpose` and `selected_plans`.
Purpose is `SchemaOnly` or `ExecutableOperations`. SchemaOnly produces schema
artifacts, possibly DDL, but confers no application-operation readiness. It may
omit plans. ExecutableOperations requires a complete selected-plan bundle linked
to the schema and exact operation IDs; absence is an incomplete-input error.
Each plan carries its validated body reference/digest, touched resource IDs,
effect/error contract and explicit transaction contract. Admission derives
operation requirements from that bundle and the mapping; a caller's hand-written
feature list cannot substitute for it. Unknown plan/contract variants refuse.
Schema-only success cannot later be reused to bypass operation admission.

Initially distinguish independent writes from a required atomic group in one
database. The latter derives a single-database multi-record transaction requirement
and must reject a standalone MongoDB profile. An atomic group mapped across stores
is outside that requirement and must refuse until an explicit multi-store contract
exists. Even with identical schema/mapping, independent and atomic plans have
different digests, admission evidence and artifact/cache identities. Missing plans
remain SchemaOnly or error; they never inherit the independent-writes interpretation.

## Logical schema IR

The [initial logical IR slice](BackendSchemaIRSlice.md) defines a narrow common
conformance oracle: bounded integers, owned resources, exact identities and three
typed expression forms, with explicit presence/initialization rules. Everything
else in the broader model below requires later tagged contracts and admission.
This is not an exhaustive IR or a wire-format freeze; the user explicitly permits
iteration as generation/lowering reveals further requirements.

The compiler produces this IR; the backend consumes it and produces its physical
program. Start with a database-focused contract rather than making every backend
accept SQL table syntax. The proposed records are:

| Record | Required meaning |
| --- | --- |
| Schema model | Format revision, selected world/resource identities, source provenance, concrete bindings, type registry and resources |
| Resource | Record shape and fields, identity/allocation contract, logical keys and constraints; ownership versus external source versus derived view |
| Field | Logical type/domain, optionality, missing/null distinction, default or derived typed expression, field identity and provenance |
| Key | Ordered fields, identity/unique meaning, null-distinctness and comparison semantics |
| Relationship | Exact source/target resources and keys, cardinality, update/delete behavior, validation timing and enforcement ownership |
| Expression | Typed operators, operands and bound host references |
| Deployment mapping | Store placement, physical representation choices, backend/version/configuration, materialization and enforcement strategy |

Backend admission walks the model and mapping, derives requirements with exact
provenance, checks them, and retains the evidence on its output. The current small
requirement API is an implementation building block, not a replacement for the
eventual schema-model input or a second hand-maintained schema description. The
fixture tests explicitly nominate probes until that model walk exists.

The schema alone cannot express every execution requirement. A transaction spanning
several mutations comes from the selected operation plan and deployment mapping;
several resources alone do not require that transaction. Likewise a derived field
only requires a generated column when its mapping selects that implementation.

Capabilities are computed by selectors over the profile and structured requirement.
Do not create a capability matrix entry for every database release. Tests sample
boundaries and representative versions to verify the selector rules.

## Versions and target properties

Keep plugin revision, plugin API version, logical-model format version, physical
artifact format version and database version separate. Represent database versions
as integer components, never floating point: `17.10` is not `17.1`. A major-only
selection denotes that release family; a patch-dependent rule must demand the
missing precision rather than guess. Engine-specific version interpretation stays
with its plugin. Unknown versions outside a plugin's declared major families fail.

The initial reference profiles cover PostgreSQL major families 17 and 18, MongoDB
major family 8, and SQLite major family 3. This is a deliberately bounded admission
vocabulary, not production certification for every patch in those families.

Configuration is structured, declared input. Missing configuration becomes a named
startup check where verification can establish it. A known incompatible setting
is an error, not a deferred check. No credentials or connection handles enter the
pure compiler plugin. Startup must verify the actual server against the profile
before any future generated program can execute.

Verification requirements carry property/predicate, scope (`Deployment`,
`Database`, or `ConnectionSession`), binding identity, configuration generation,
validity conditions and invalidation/revalidation rules. Evidence is bound to that
identity/generation and the artifact's assumptions. Mutable properties cannot be
attested forever by a process-start result. Replacement, reconnect, relevant
setting changes, topology changes or version/compatibility changes invalidate the
affected evidence; revalidate in the actual execution context or refuse.

For SQLite, compiled foreign-key support is tied to the loaded library/build;
enforcement is separately verified on every connection used by the artifact.
Connection A passing does not make replacement B ready. If B has enforcement off,
the artifact can stay compiled but B must refuse execution until it establishes
the property. Changing an already verified connection's relevant setting also
invalidates its evidence. A pool must initialize and verify replacements and
prevent unnoticed incompatible changes while a verified binding is in use.
Compiled artifact caches never contain transferable connection readiness. These
are contract obligations for future bind/runtime implementation, not code claimed
by the current StartupCheck/property-list scaffold.

The initial profiles require at least a PostgreSQL major, MongoDB major/minor,
and SQLite major/minor/patch. Insufficient precision is a profile error rather
than an incorrect unsupported-feature verdict.

## Feature requirements and extensibility

Requirements identify semantics, not a convenient database keyword. Each carries a
source site, selected instance, concrete binding context and derivation reason.
New requirements extend the vocabulary; existing plugins fail closed for unknown
ones. Versioned structured operands will be needed for richer requirements such as
null-distinct uniqueness, decimal range, comparison/collation, deferred validation
timing, missing versus null, and multi-store atomicity. A generic `supports_joins`
flag cannot prove equivalence of all join shapes.

Dispositions are native, unsupported, or runtime-check-required in this increment.
An admitted requirement means the declared engine/profile supports that semantic
primitive; it does not prove that a complete lowerer exists. Emulation is a future
explicit disposition only when there is an implemented, tested mechanism preserving
the required meaning. Never silently replace a foreign key with an identifier
field, deferred checking with immediate checking, or an atomic operation with
several independently committed writes.

Admission is ready only when it has neither errors nor outstanding startup checks.
It is conditionally compilable when only startup checks remain. Preserve every
requirement occurrence; group presentation without merging distinct instances.

## Initial comparison fixtures

| Requirement | PostgreSQL | MongoDB | SQLite |
| --- | --- | --- | --- |
| Database-enforced cross-record foreign key | Native | No native equivalent in this profile | Requires compiled support and enabled enforcement |
| Deferred foreign-key checking | Native | Unsupported | Requires foreign-key support/enforcement |
| Atomic writes to multiple records in one database | Native | Requires suitable topology and feature compatibility version | Native local database transaction |
| Virtual generated column, restricted to a pure built-in scalar expression | Unsupported on 17; native on 18 | No equivalent generated-column primitive in this profile | Native from 3.31.0 |

These are narrow semantic probes, not complete generation rules. For example,
PostgreSQL and SQLite place different restrictions on generated expressions;
claiming virtual generated columns does not admit arbitrary expressions. MongoDB
does have aggregation joins; its references are not equivalent to SQL foreign-key
enforcement. Later shared fixtures must include document shapes, missing/null,
ordering, exact numbers, mutation constraints and transaction boundaries.

## Lowering artifact and diagnostics

The proposed artifact envelope records logical-model digest, selected mapping,
target profile, plugin/API/format revisions, physical program, value codecs,
required host bindings, admission evidence and named startup checks. Generation
must be deterministic for identical versioned inputs. Cache keys include all these
semantic assumptions; a backend name alone is insufficient.
For operation artifacts the selected-plan bundle/digests and transaction contracts
are mandatory identity inputs. Verification evidence is scoped to a live binding
and is not reusable merely because a compiled-artifact cache key matches.

## Future server-routine lowering

The user requested PostgreSQL stored routines as a future extension, explicitly
not implementation now. The backend may select server-side execution for eligible
typed GARNS bodies once their types, host dependencies, effects, authority and
transaction contracts can be preserved. Preserve callable instance and bindings
in routine identity and diagnostics. Unsupported bodies must not silently move
execution or change behavior. This is a target lowering choice, not a blanket
capability bit that admits arbitrary functions.

PostgreSQL functions and procedures differ in invocation, results and transaction
control. The plugin must select the admitted form without changing the GARNS
caller's contract. See [PostgreSQL routine distinctions](https://www.postgresql.org/docs/17/xproc.html).

Unsupported features report the requirement, target engine/version, concrete
instance/bindings, source location and reason. Distinguish engine limitations from
features whose engine support is known but whose GARNS lowering is not implemented.
Missing physical type representations are separate errors; a broad primitive such
as Integer or an empty Timestamp is not an instruction to guess a native carrier.

The existing frontend report contains some concrete relation/type evidence, not a
complete general-purpose lowering model. Defining that model and wiring deployment
store selections to these plugins is subsequent authorized work. The existing
store grammar already retains an optional numeric version token; it is not yet
connected to these profiles and must not be converted through a float.

Design closure scenarios: identical schemas/mappings with independent-write versus
atomic-write selected plans derive different requirements; the atomic plan refuses
standalone MongoDB. Omitted operation plans cannot receive operation readiness.
An SQLite A-to-B replacement, or a changed connection setting, invalidates the
relevant readiness evidence while leaving compilation intact. The linked IR slice
provides one positive model, four negative cases and a checked-arithmetic oracle.

## Evidence and limits

The initial tests compare identical requirements across all three plugins, profile
version differences, known false versus unknown configuration, unknown features,
and source/instance context. They establish pure admission behavior only, not
actual database enforcement, command generation or execution.

Primary references checked 28 October 2026:

- [PostgreSQL version numbering](https://www.postgresql.org/support/versioning/)
- [PostgreSQL 17 generated columns](https://www.postgresql.org/docs/17/ddl-generated-columns.html)
- [PostgreSQL 18 generated columns](https://www.postgresql.org/docs/18/ddl-generated-columns.html)
- [PostgreSQL 17 constraints](https://www.postgresql.org/docs/17/ddl-constraints.html)
- [MongoDB transaction topology and compatibility conditions](https://www.mongodb.com/docs/manual/core/transactions-production-consideration/)
- [MongoDB references](https://www.mongodb.com/docs/manual/reference/database-references/)
- [MongoDB aggregation lookup](https://www.mongodb.com/docs/manual/reference/operator/aggregation/lookup/)
- [SQLite foreign-key configuration](https://www.sqlite.org/foreignkeys.html)
- [SQLite generated columns and version threshold](https://www.sqlite.org/gencol.html)
