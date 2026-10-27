# EOSC OMS Jira adapter: complete application model inventory

Pinned source: [cyfronet-fid/oms-adapter-jira at dd056e1][source], inspected 26 October 2026.
The source root contains GPL-3.0 text. Declarations here independently express public schema
facts; no upstream implementation, recorded HTTP cassette, real seed data or credentials
are copied.

[source]: https://github.com/cyfronet-fid/oms-adapter-jira/tree/dd056e114fcd0f0e1259723c35819f1b9863b331

Deliverables and change boundary: this directory's GARNS, inventory/mapping JSON, README and
AUDIT. The pinned application, dependency source references, frontend, grammar and runtime are
reference-only. No dependency installation, upstream execution, commit or push was performed.

`inventory.json` inventories the entire application persistence model, expands inherited fields,
and separates model facts from recoverable query/mutation/job/provider contracts. Its 65 shapes
contain 220 explicitly mapped fields. The counts are four application SQL tables, one abstract
SQL base, one SQL enum, eighteen wire/seed records, six wire enums, sixteen constructed/consumed
document shapes, eighteen Redis/provider value shapes and one framework SQL version table.
Nested provider records are values, not invented SQL tables or Mongo collections. Every inventory
model, field and constraint has a `mapping.json` target or an individually explained gap.

`program.garns` selects one coherent OmsAdapterProgram and OmsAdapterWorld. Its four application
SQL resources and framework AlembicVersions resource share the selected program and PostgreSQL
authority. Mapping selection paths resolve to those actual instances. Wire/document/provider
records remain values within that program, with explicit schema-only reasons for their lack of
independent resources; they are not orphan declarations beside an unrelated selected example.

`mappings.garns` covers Project, ProjectItem, Comment and Bookkeeping, and the abstract
MP2JIRAMappable field contribution. SQL integer values use a signed int32 intent. Each table's
jira_id uniqueness is retained; mp_id uniqueness is absent because the last migration removes
it. ProjectItem.project_id and Comment.parent_id are required integers without SQL ForeignKey
constraints. ParentType is the nullable Project/ProjectItem enum. Lookup queries preserve those
logical parent conventions and ProjectItem-before-Project webhook lookup priority. No new
foreign key, cascade, global mp_id uniqueness or report-specific table is invented.

The authoritative migration chain is initial 6d2e561845c6, added parent/project ids
2b2f4d1fe7ea, then removed mp_id uniqueness 81e0a4381b6c. Alembic's framework-owned
`alembic_version(version_num VARCHAR(32) PRIMARY KEY)` is inventoried separately from the four
application tables. The application binds Flask-Migrate to its metadata; migration history is
not mistaken for an additional set of simultaneously active models.

`wire.garns` covers every production Pydantic class and enum, including nested Event.Change,
MPProjectItem.Status, project attributes/owner, authors/messages, list envelopes and all four
seed input records. Known structure remains typed. Dictionaries whose production declaration
is actually open use recursive JsonValue and `object<Text, JsonValue>`; this does not replace
known record structure with an opaque Json primitive. Pydantic v1 Optional requiredness is
explicit. The source `timestamp = datetime.datetime` in Event is a class-valued assignment,
not an annotated Pydantic field; its persistence task use is recorded as a source mismatch.
It is not silently repaired by adding an invented datetime field.

`documents.garns` preserves both complete locally constructed Jira issue dictionaries, including
nested service-order attributes, configured custom-field identities, update-message/status
payloads and the API mapping response. `SO-OfferType.id` retains the source's entire selection
dictionary, even though that differs from the scalar selection used for vouchers. Webhook
records describe the members the source consumes, with a logical remainder for arbitrary remote
members. Those open remote dictionaries are not claimed to be an exhaustive Jira server schema.
Their flattening and configured field-name codec limitations are explicit mappings.

`providers.garns` records locked public dependency data: python-redis-lock 3.7.0's string lock
and signal list; Celery 5.1.0 protocol-v2 body, headers and result metadata; Kombu 5.1.0's envelope,
priority queue list, routing set, unacked hash/sorted index and restoration mutex. Named record
members describe decoded tuple/string forms; exact Redis key/serializer/lifetime protocols are
source-backed provider boundaries, not invented application model tables. Application tasks
normally return None; result exceptions are structured. Extended result fields are conditional
provider options and are not asserted to be enabled. Neither task schedules groups or chords.

The singleton task lock has no expiry by default and is keyed by function name. It is not an
exactly-once protocol. The MP task commits cursor timestamp after each remote event and leaves
last_event_id unchanged. Jira task retries exceptions; endpoints enqueue immediately and return
204. The illustrative after_commit GARNS operations do not claim the Flask implementation has a
transactional outbox. Redis locking uses REDIS_BROKER's configured database, while Celery uses
REDIS_HOST; these separate configuration authorities are retained in the inventory.

SQLAlchemy 1.4.17, Flask-SQLAlchemy 2.5.1, Pydantic 1.8.2 and Alembic 1.6.5 public sources close
framework authority for inheritance, implicit table naming, integer allocation, nullable/DateTime
semantics, Optional/class-attribute discovery and migration metadata. Revisions and file digests
are in the inventory. No application Mongo client/model or bearer-token cache is present.

`AUDIT.md` separates confirmed source mismatches and language/codec limitations from implemented
schema coverage. No upstream fix is part of this deliverable. The provider/schema model does not
execute SQL, serialize a Redis lock, authenticate HTTP or atomically combine Jira effects with SQL.

Validation from the garns member root, using the existing cached Lark environment:

```sh
python -m garns check examples/public-applications/oms-adapter-jira --json --require-complete
```

The strict frontend check exits 0: passed=true, complete=true, zero diagnostics and zero dependent
obligations. All GARNS lines are at most 100 columns. No runtime/integration result is inferred.
