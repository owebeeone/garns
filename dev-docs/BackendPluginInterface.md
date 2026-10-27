# Backend plugin interface

Status: initial design and capability-admission implementation, 28 October 2026.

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
3. `lower(model, mapping, profile)`: proposed next boundary, producing a structured
   target program, bindings and startup checks, or positioned diagnostics. It must
   perform admission itself so callers cannot bypass it. This operation is not
   implemented in the initial profiles.

PostgreSQL and SQLite physical programs can include SQL statements; MongoDB needs
collection/index/validator descriptions and native command/pipeline plans. The
common result is an artifact envelope, not a mandatory SQL string.

## Logical schema IR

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
