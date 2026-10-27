# Documenso persistence corpus

This directory independently expresses the pinned public application's persisted schema,
structured values and recoverable persistence boundaries. The implementation boundary is this
example directory. Upstream Documenso, Prisma, PostgreSQL, storage/job providers and the GARNS
frontend, grammar and runtime remain reference-only. No application implementation, secrets,
source comments, generated clients, old repository history or snapshots are imported.

Source: [documenso/documenso at
8707e33c124e4b1a68dde92d5e05178c9aabd0be](https://github.com/documenso/documenso/tree/8707e33c124e4b1a68dde92d5e05178c9aabd0be).
Root licensing observed is AGPL-3; some packages and historical migration helpers have separate
notices. These declarations express source facts independently and do not incorporate those
implementations or establish a licensing opinion.

## Inventory and mapping

`inventory.json` records every declaration in the sole Prisma schema,
`packages/prisma/schema.prisma`: **53 tables, 502 stored scalar fields and 128 relation/projection
properties**, for 630 table-model fields altogether. All 30 Prisma enums are represented.
The explicit association tables include OrganisationGroupMember and TeamGroup; the current
schema has no implicit list/list many-to-many join requiring a hidden association table.
Account and Session are explicitly declared application-owned tables, not omitted framework
contributions. CscSession's six fields after its explanatory object-shaped comment are included.

There are 428 inventoried entries: 53 tables, 209 document records, 149 enum domains (including
30 Prisma enums and literal JSON discriminants), and 17 named sequence/map/union values. Named aliases retain their value_type and whole-value
constraints without inventing a member named value. Every
one of their 1,652 field/member facts and 809 constraint facts has a keyed mapping entry.
Counts describe audited declarations, not runtime equivalence or strict compiler completion.
`discovery.complete=true` records closure of this reviewed declared source profile, with explicit
exclusions in the manifest; it does not override the fidelity gaps or strict-check results.

`mapping.json` maps each fact to an actual declaration, field, rule, allocation policy or a
precise evidenced gap. Canonical table mappings identify the selected
`PersistedExample.Data.Tables` instance. Source relation properties are explicitly marked
`stored: false` and mapped to 49 separately declared read-only Loaded<Model> projection records
and source collections. The canonical resource records contain only the 502 stored fields.
Scalar foreign-key columns use identities of their target resources, with source integer/text
encoding determined by the target key. The scalar FK references own the inverse names and deletion policies. Loaded relation payloads
remain explicit read-only query/provider contracts. Ordinary denormalized IDs without a source FK remain scalar values; this
includes CscSession.envelopeId and EmbedSignature.recipientId.

The 166 shipped migration files have independently recorded path, digest and operation counts.
The current schema is authoritative for the model inventory; migrations supply storage details,
index/provider evidence and historical transitions. Historical Document/Template exclusivity
checks disappeared with the old Field/Recipient columns, and Subscription's former team/user
check was explicitly removed. They are not fabricated as current constraints. The migration
functions and pgcrypto/pg_trgm extensions remain provider contracts. No database replay was run.

## GARNS modules

- `persisted-values.garns` declares key families, all Prisma enums, millisecond instants and a
  recursive JSON value with an explicit absent/null-aware format.
- `persisted-shapes.garns` declares claims, rate limits, authentication settings, form maps,
  field metadata variants, signing/email/reminder/expiration settings, CSS settings, CSC items,
  encrypted transport configuration shapes and the 41 audit event payload families.
- `persisted-contract-values.garns` declares 36 job payload variants, request metadata,
  organisation-link metadata, encrypted handoff payload variants and webhook delivery shapes.
  All raw Prisma JSON columns retain the full recursive JSON persisted domain. Known source
  structures have concrete fields on Decoded<Model> value records returned by 15 typed host decoder
  projection entrypoints that explicitly admit DecoderFailure. Returned-row equality is an
  external host binding postcondition, not a compiler-enforced dependent signature.
  Source-open response bodies, arbitrary task results and `any`/`unknown` slots remain recursive
  JSON values within that decoded layer as well.
- `persisted-schema.garns` declares all 53 resource owners, keys, uniqueness, scalar and decimal
  domains, literal defaults, FK references, inverse names and delete policies. Its typed
  PrismaCuidDefaults and PostgresSequenceDefaults contexts declare all 31 exact allocation
  defaults, invoked separately for each omitted insertion field while preserving supplied IDs.
  Database clock defaults invoke a typed host method for each omitted insertion value. The 20
  Prisma @updatedAt fields use PrismaUpdatedAtPolicy with explicit create, nonempty-update and
  empty-update input cases: supplied timestamps win; omitted create/nonempty-update values use
  the current client clock; empty updates preserve the prior timestamp. This is a required host
  lifecycle contract. Each actual field assignment invokes its case supplier and resolver at the
  write point; it does not unconditionally assign the current clock. Host postconditions remain
  external to native method-body proof.
- `persisted-audit.garns` selects the canonical table module in a coherent assembly and
  PostgreSQL world, and reads actual DocumentAuditLog rows. Its AuditProjection template has a
  selected partial specialization: envelope audit subjects may be absent after deletion, while
  user audit subjects remain required. Actor, timestamp and payload remain generic.

`domain.garns` and `operations.garns` retain the earlier reusable signing envelope/recipient
modules and their illustrative actions, templates and same-instance dependency bundle. The
retained actions now invoke SigningClock.now() at the operation point rather than sharing a
module-time trusted timestamp. Their
separate SigningWorld is an illustrative behavioral slice. The canonical 53-table world above
is selected independently; the earlier slice does not stand in for the expanded inventory.

Literal defaults and numeric/string/regex constraints are expressed where admitted. Signed
32/64-bit domains and Decimal(65,30) persisted value bounds/scale are explicit. Zod constraints
apply only to typed decoder value projections. Raw JSON/text resource fields preserve the
full PostgreSQL admission domain; no Zod constraint becomes an invented database CHECK.
Timestamp and exact-number carriers describe values; host bindings still realize serialization,
clock origin, invocation lifetime and provider allocation.

## Persistence contracts and providers

The inventory separately records 464 recoverable query/mutation/job/provider file boundaries,
with exported callables, available parameter/member names and located Prisma/raw-SQL/Kysely
access roles. Discovery excludes test/spec files and app-tests. It is a statically recoverable
contract inventory, not a claim to reimplement every imperative execution path.

Prisma owns schema/migration authority; Kysely operates on that same PostgreSQL store. S3 and
Azure Blob are alternative binary-object providers. Inngest, BullMQ and the local job client are
alternative execution providers; local BackgroundJob and BackgroundJobTask are fully inventoried.
External provider internal stores and queues are reference-only contracts rather than invented
Documenso-owned tables. Secret-bearing columns are modeled as declarations without sample data.

Prisma PostgreSQL native defaults are also corroborated by the official
[v6 type-mapping documentation](https://www.prisma.io/docs/orm/v6/overview/databases/postgresql).
The exact gaps and unimplemented host behavior are recorded in `FINDINGS.md` and in each mapping
entry; compiler acceptance does not prove delivery, authentication, cryptography or legal signing
semantics.

## Validation

From the GARNS member root, using the existing cached Lark environment:

```sh
python -m garns check examples/public-applications/documenso --json
python -m garns check examples/public-applications/documenso --json --require-complete
python -m garns parse examples/public-applications/documenso
```

Ordinary check passes with zero diagnostics. Strict mode reports passed=true, complete=false
and six existing open-definition obligations; its exit status is 3. They belong to the retained
SigningTeam/Envelopes/SigningRecipients/SigningActions generic definitions. No new canonical
module obligation is introduced. The five persisted-*.garns files also pass strict completion
independently with zero obligations and complete=true. All three concrete reads are fully
instantiated.

The selection trace selects the partial envelope AuditProjection and the primary user audit
projection. The canonical table instance and its concrete read use the same resource family.
A separate comment-aware source audit matches all 53 model names, 630 field names, scalar types,
optionality and collection markers; all 30 Prisma enum member sets match. Every inventory
field/constraint has exactly one keyed mapping entry, and every target declaration and record
field, read-only relation projection field or typed decoder projection field exists. GARNS source lines are at most 100 columns. These checks establish frontend and
mapping admission, not an executable Documenso service or a strict-complete result.

The conditional timestamp policy follows the [Prisma v6 @updatedAt reference](https://www.prisma.io/docs/orm/v6/reference/prisma-schema-reference#updatedat).
The pinned session creator supplies both dates explicitly
(`packages/auth/server/lib/session/session.ts:51–64`), so replacing supplied dates would be wrong.
Source PostgreSQL `@default(now())` omission defaults remain separate from the client policy.

Nullable Prisma JSON columns use `V.NullableJsonColumn = SqlNull | JsonPayload`. The 21 actual
raw fields distinguish SQL NULL (`SqlNull.SQL_NULL`) from a JSON payload whose `value` can be
JSON literal null. This is a transparent codec for the existing single PostgreSQL column, not
additional wrapper columns. `PostgreSqlJsonColumnCodec` declares the host boundary; native
checking distinguishes the arms while host bindings realize their PostgreSQL encoding. The
organisation settings mutation explicitly uses Prisma.DbNull and the job clients explicitly
use Prisma.JsonNull (`update-organisation-settings.ts:168`, `bullmq.ts:347`, `local.ts:433`).
Decoded projection contracts remain separate and the JSON payload domain stays unrestricted.

Each of the 21 nullable JSON fields defaults to `V.SqlNull.SQL_NULL` when omitted on insert.
This models implicit nullable-column SQL behavior, not an invented Prisma `@default`; omitted
updates retain the prior value. The codec now declares encode/decode wire methods: SQL NULL
is absent bytes, while every JSON payload is present UTF-8 JSON bytes (literal null is the
bytes for `null`). Decode rejects invalid JSON/encoding. This mapping and round trip are
explicit external PostgreSQL host postconditions; no native format/deployment wire binding
or codec correctness proof is claimed. The actual field types and insertion defaults are native.
