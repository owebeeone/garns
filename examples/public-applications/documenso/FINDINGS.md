# Documenso fidelity and host findings

These findings concern schema realization and external behavior. They do not authorize compiler,
frontend, runtime, dependency or upstream implementation changes. Evidence is pinned in the
inventory and mapped per field/constraint; synthetic declarations contain no secret values.

## Gap classification

The 809 source constraint facts split into 680 modeled facts and 129 explicitly recorded gaps.
The counts distinguish native declaration gaps from provider strategy and source decoder behavior:

| Category | Facts | Evidence and meaning |
| --- | ---: | --- |
| Native store declarations | 111 | 47 physical indexes and 64 FK ON UPDATE policies; schema.prisma plus the pinned trigram-index and avatar-FK migrations. |
| Native decoder value constraint | 1 |Ordered rate-limit arrays require unique trimmed window keys (`subscription.ts:32`); this is a decoder validator, not a database CHECK. |
| Source input decoder behavior | 17 | 10 preprocess, 5 coerce, 1 unknown-key stripping and 1 invalid-input fallback facts; these are not absent native database constraints. |

Each fact retains its exact source evidence and mapping entry. `inventory.json.fidelity_summary`
records these categories and representative evidence paths. Result-row binding for synthetic
decoder projections is a separate host postcondition, outside the 809 source-fact denominator.

## Exact declaration gaps

- **47 physical indexes:** Prisma declares ordinary indexes plus Recipient's PostgreSQL GIN
  trigram indexes. GARNS resources express logical keys and uniqueness, but do not declare a
  PostgreSQL access method, operator class or physical nonunique index. Impact: provider DDL and
  performance compatibility need separate lowering. Logical table/field coverage is not blocked.
- **64 referenced-key update actions:** the source's FK update action is Cascade (explicit or
  Prisma default). Delete policies and inverse endpoints are declared; GARNS has no equivalent
  per-relation ON UPDATE syntax. Impact: provider key-update behavior needs validation. This
  does not block describing the relationship and its deletion policy.
- **One projected-array uniqueness validator:** subscription rate-limit arrays require unique
  trimmed window strings. An ordered list is retained. Resource uniqueness and set membership
  would change that value's representation, so the exact source validator is documented rather
  than replaced by either. Impact: the decoder must validate duplicate windows.
- **Legacy input transformations:** ten preprocessing and five coercion facts normalize
  legacy authentication settings, historical missing changes and numeric input before producing
  the modeled canonical value. The output fields are represented. No source-specific transformation function is
  implemented. Impact: accepting the same legacy request inputs requires a decoder contract.
  Unknown-key stripping and invalid document-email settings fallback are also explicit source
  decoder contracts.

All 31 source allocation defaults are now declared through invoked typed host contracts:
20 Prisma cuid defaults and 11 PostgreSQL per-owning-field sequence defaults. Record defaults
evaluate those methods per omitted insertion field and preserve explicitly supplied IDs; no
forced assignment is added. Runtime provider execution/binding is external, while the exact
strategy declaration and invocation lifetime are modeled rather than counted as language gaps.

Literal defaults, field metadata bounds, CSS radius syntax, integer widths, decimal range/scale,
resource uniqueness, clock-origin requirements and deletion policies are declared. These are
not classified as language gaps simply because no ORM runtime is implemented.

## Runtime and provider boundaries

`packages/prisma/package.json` identifies Prisma migration ownership. The migration inventory
covers all 166 shipped files and records extension/function evidence; it is not a replay of
PostgreSQL migration execution. A provider implementation should validate live DDL, defaults,
serialization and native indexes independently before claiming database interchangeability.

`packages/lib/jobs/definitions`, the job client providers and upload providers identify the job,
blob and queue boundaries. Their recoverable contracts are separate from stored model facts.
S3/Azure binary placement, Inngest/BullMQ execution, local task retry realization, webhook delivery
and cryptographic seal/signature processing remain external implementations. Impact: compiler
admission cannot establish their operational behavior. They do not block this static schema
corpus and are not prerequisites for its acceptance.

The retained signing operations remain a behavioral illustration. They do not claim the full
security, state-transition, audit-emission or legal requirements of Documenso. Production hosts
would need policy, provider, cryptography and delivery tests; no such host implementation is
claimed by these examples.

## Review and scope

A first source-block scan was vulnerable to a brace inside a CscSession explanatory comment.
Independent review identified the six omitted trailing fields. They are restored with their
constraints, and a distinct comment-aware field-set audit now matches every current model.
This finding affected inventory extraction, not Documenso or the GARNS compiler. Review also
identified a modeling-layer issue: Prisma virtual properties must not become extra stored
columns, and Zod validators must not narrow raw JSON database state. Canonical resource records
now contain only the 502 actual stored fields; 128 virtual properties have explicit read-only loaded
projections. Another 34 known structured decoder properties have value records returned by 15
typed host decoder projection methods. Invoked database-clock defaults preserve insertion
lifetime. Prisma @updatedAt uses a required typed host lifecycle policy with explicit create,
nonempty-update and empty-update cases. It preserves supplied timestamps and retains the prior
value for empty updates. Review found that the previous unconditional assigned clauses could
overwrite caller values; those 20 direct clock clauses now invoke per-field write-case suppliers
and conditional policy resolvers. The actual GARNS field assignments carry these bindings, so
a lowerer does not need the JSON mapping to identify the field or invocation lifetime. The Session creator at
`packages/auth/server/lib/session/session.ts:51–64` supplies its dates explicitly, and the
[Prisma v6 reference](https://www.prisma.io/docs/orm/v6/reference/prisma-schema-reference#updatedat)
confirms the conditional behavior. Host method postconditions remain binding obligations, not
compiler-proved method behavior.

A feasibility check found that source collections cannot lower nested record rules, defaults or
primitive refinements (`E_COLLECTION_CONTRACT`). The supported route retains rich decoded
records as typed host method results, while the relation-only loaded sources and raw resources
remain admitted. This does not require a compiler change or weakening the declared shapes.

The ordinary app check has zero diagnostics. Strict completion still reports the six retained
open generic-definition obligations, separately from admitted concrete reads. No dependency,
frontend or runtime change is required or authorized to remove that reporting distinction.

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
