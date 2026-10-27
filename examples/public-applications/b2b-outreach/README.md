# B2B Lead Gen and Outreach: persistence inventory and GARNS mapping

Reference: [public repository](https://github.com/MQasimJalil/B2B-Lead-Gen-and-Outreach),
revision `9dd166d6c24d9e3f64188a3f8b084f89f3a5742c`, inspected 2026-10-26.
No license file was found. These independently expressed schema facts and original GARNS
representations do not copy upstream implementation bodies, comments, examples or data.

The deliverables are this directory's source inventory, exhaustive declaration/field/constraint
mapping, factual GARNS modules, separate persistence contracts, named selections and findings.
Only this directory changes. The public checkout, frontend, grammar, runtime, dependencies and
infrastructure are reference-only. No upstream scripts, installs, migrations or services were run.

## Source profile and persistence authority

`backend/app/db/models.py` declares all **33 SQLAlchemy tables**. Its declarative Base contributes
no extra application columns. `session.py` accepts only PostgreSQL URLs and initializes metadata
with `create_all`. JSON columns use the PostgreSQL JSONB variant. Every declared column,
relationship, primary key, foreign key/delete rule, unique/check/index declaration and
creation/update-generation fact is inventoried.

`mongodb_models.py` declares **19 legacy Beanie Document classes**; `DOCUMENT_MODELS` registers 17.
Contact and SocialMedia are definitions without registration. Inherited `_id`/ObjectId and excluded
revision state are explicit facts. Legacy string references remain strings without invented links
or deletion behavior. Mongo initialization requires an explicitly supplied MONGODB_URI.

All **eight shipped SQL migration files** are covered, including discovery qualification, security
evidence, prompt settings, crawl cancellation/recovery, vetting/crawl fields and relevance. They
contain **16 CREATE-table snapshots** and **10 separately selected effective alteration profiles**;
103 normalized migration-operation facts also account for indexes, backfills and constraint changes.
Historical snapshots, current metadata and effective profiles remain distinct. Effective profiles
combine known unaffected metadata fields with declared alterations, rather than inventing overlay
tables. `ADD IF NOT EXISTS` imposes the added definition only when the column is absent; an existing
column can make it a no-op. These profiles do not assert a particular deployed historical state.

A backward syntax/data-flow census follows **132 persistence sink roots** through source helper
returns, local/loop/tuple bindings, mutation contributions and writer arguments. It closes **215
constructor candidates** across 31 modules: 143 additional source-located projection shapes, 40
empty/open constructors represented by recursive JSON, 22 previously mapped constructors, nine
Mongo mutation envelopes and one rejected helper-name collision. The latter ten are discovery
evidence rather than fabricated persisted models. These are persistence-facing projections, not an
inventory of arbitrary API return dictionaries. Known job configurations, extraction-cache and
extraction-stats writes, enrichment values, JSONL readers/writers, Redis and Chroma shapes are
included. Runtime extension keys and arbitrary imported Mongo documents retain open JSON types.
`discovery.complete` means this declared source profile closes; it does not prove a finite set of
possible runtime JSON keys or a deployed database state. There are no known unaccounted builders
or migration files in this profile. All 124 inspected source-file digests remain unchanged.

## Files and named selections

| File | Content |
| --- | --- |
| `postgres.garns` | All 33 current tables, shared identities, inverses and ORM lifecycle boundaries |
| `legacy-mongo.garns` | All 19 alternative document declarations and inherited persisted identities |
| `migrations.garns` | Ten historical authority DDL table snapshots |
| `migration-overlays.garns` | Separate authority/relevance effective Company profiles |
| `migration-profiles.garns` | Six further CREATE snapshots and eight effective alteration profiles |
| `storage-shapes.garns` | Mongo helper collections, JSONL/Chroma/Redis, nested/config/enrichment shapes |
| `payload-shapes.garns` | 31 initial recoverable nested payload constructor variants |
| `payload-crawl.garns`, `payload-extraction.garns` | Additional source-located persisted builder projections |
| `payload-jobs.garns`, `payload-providers.garns` | Additional job/provider persistence projections |
| `contracts.garns` | Typed persistence queries and host/provider boundaries |
| `assemblies.garns` | Separate current, legacy, historical, effective-profile and supplemental selections |
| `domain.garns` | Earlier synthetic outreach exemplar; secondary and excluded from source mapping |

`PostgresApplication` selects one Data instance and injects that exact owner into its query/host
boundary module. Tenant, company, crawl and other identities therefore share the same owner.
Historical DDL receives one explicit preexisting-table type owner. Every mapped resource records
its selected assembly/instance path and world. Alternative profiles have separate selections;
they are not merged into one asserted deployment. Supplemental payloads describe stored values
and supporting builders rather than new application SQL tables.

`inventory.json` contains **300 declarations/shapes**, **2,051 fields**, **2,659 constraint/fact
entries**, and **366 recovered persistence/job/provider signatures**. The total includes tables,
documents, historical/effective variants, enums and nested/value projections; it is not a table
count. `mapping.json` accounts for each model, field and constraint with an actual declaration,
field/clause/signature target or precise gap.

Recursive JSON represents null, Boolean, exact number, text, list and text-keyed object values.
Typed dictionaries/lists retain their element types. Known nested keys have records; constructor
unpacking uses actual `preserve_unknown` format declarations. Physical Text columns remain Text
while independently typed decoded projections preserve their serialized JSON structure. Constructor
variants do not assert that all keys occur in every stored row or impose extra database validation.

Literal and collection defaults are native. Timestamp defaults invoke typed lifecycle host methods
with separate server-default and Python-default contexts on each evaluation; volatile clocks are not
pure functions or frozen module values. ObjectId/time codecs are explicit. Closed SQL check domains
become enums. Source comments and observed vocabularies remain unenforced strings where appropriate.
Input bounds and EmailStr normalization retain their input/validation locus rather than becoming
invented SQL checks. The organization-websites viewonly relationship is an explicit organization
identity join query. Underlying helpers without tenant filters retain that behavior.

SQLAlchemy `onupdate` and `delete-orphan` policies have typed, source-bound lifecycle methods,
separate from database foreign-key deletion policies. These declarations represent host obligations;
they do not claim automatic GARNS callback dispatch. Independent AST-to-GARNS comparison passes all
46 current foreign keys: 33 CASCADE, 11 SET NULL, one RESTRICT and one NO ACTION. ORM child removal
never supplies an undeclared database CASCADE.

## Validation and remaining boundaries

From the GARNS member root, using the existing cached Lark environment:

```sh
python -m garns check examples/public-applications/b2b-outreach --json --require-complete
python tools/check_public_inventory.py examples/public-applications/b2b-outreach --check-selections --json
```

The strict frontend admits all 14 files with `passed: true`, `complete: true`, zero diagnostics and
zero dependent obligations. The inventory auditor checks model/field/constraint accounting,
literal-default agreement and concrete selected resource identities. Static admission is not live
provider execution or proof of source equivalence; separate source declaration, FK-policy,
migration CREATE and digest audits supply that evidence. The inventory/selection audit passes
with zero diagnostics and 83 concrete resource selections across 12 distinct worlds.

There are **153 physical-index constraint gaps** across current, Mongo and migration alternatives:
GARNS lacks native backend index ordering/predicate/access-path declarations. Two additional constraint entries preserve one source SQL NO ACTION timing rule for
DiscoveredDomain.query_id in the current and effective discovery alternatives; both identity
references are modeled. **19 excluded Beanie revision-state field entries** document
framework state excluded from persistence, rather than missing persisted fields or type gaps.
These categories are recorded separately in `discovery.gap_categories`. Defaults, recursive JSON,
known dictionary unpacking and ORM callbacks are represented rather than hidden as runtime gaps.

Persistence contracts are signatures/call-role evidence plus selected typed boundaries. Locking,
skip-locked selection, upsert/lease transactions, Redis TTL, encryption, BSON/SQL codecs, Celery
execution and delivery still require host implementations. Provider-owned OAuth credential/token
artifacts are opaque dependencies; their contents were not read. Arbitrary archive documents remain
lossless open payloads rather than invented closed collections.

Beanie inherited fields were checked against its declared minimum
[1.24.0 Document definition](https://github.com/BeanieODM/beanie/blob/1.24.0/beanie/odm/documents.py).
Unbounded requirements do not identify an installed runtime version. SQLAlchemy default, nullable
and identity conventions follow its
[Column documentation](https://docs.sqlalchemy.org/en/20/core/metadata.html#sqlalchemy.schema.Column).
See `FINDINGS.md` for source-route distinctions and their impact.
