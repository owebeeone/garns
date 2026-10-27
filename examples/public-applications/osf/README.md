# OSF public persistence corpus

This independently expressed schema surveys the current public application at
[CenterForOpenScience/osf.io, bc997fb7aed9eee273cb941191d07e25d66024ff](https://github.com/CenterForOpenScience/osf.io/tree/bc997fb7aed9eee273cb941191d07e25d66024ff).
The root license is Apache-2.0. The existing public depth-one checkout and pinned framework
references were inspected without installing packages, running upstream scripts, starting OSF,
replaying migrations, importing repository history, or reading application/study/user data.

The canonical program is [application.garns](application.garns): `OsfApplication`, selected directly
in `OsfPersistence`. Its domain modules model 418 current declarations and value shapes,
4,602 field facts and 5,195 constraint facts. These are source-feature counts, including inherited
and virtual descriptors; they are not counts of distinct SQL columns. Every inventoried field and
constraint has an entry in [mapping.json](mapping.json), with actual declaration/field/query targets
or an explicit realization gap. [inventory.json](inventory.json) is the source-fact ledger;
[audit.json](audit.json) and [evidence.json](evidence.json) record checks, pins and digests.

| Inventory kind | Count |
| --- | ---: |
| Relational model declarations, including typed/proxy views | 210 |
| Abstract framework/application model definitions | 75 |
| Implicit many-to-many association models | 41 |
| Metric document and nested-document declarations | 26 |
| Enumeration definitions, including five empty foundations | 35 |
| Search/document constructor shapes | 18 |
| Validated document shapes | 8 |
| Known facets of open documents | 5 |

There are 219 selected canonical resources: 202 relational owners/association tables and 17 metric
document resources. The ledger separately catalogs 197 shipped migration modules with 882
normalized operations. Historical CreateModel/AlterField/DeleteModel states remain migration
facts, not fabricated current tables or a fictitious combined legacy schema.

## Discovery and source authority

The static AST/import/inheritance survey inspected 1,147 Python files and 2,591 class declarations.
It traversed shipped application modules beyond conventional model directories, including
`osf/utils/storage.py:BannerImage`, and all 19 configured addon apps (including addon base).
Tests, fixtures, sample study schemas, scripts, generated files and nested source dependencies were
excluded from application discovery. Dependencies were followed through explicit separate roots.
Current fields, inherited/implicit fields, default factories, optional/null distinctions, scalar and
nested array domains, keys, associations, inverses, delete rules, enums, validators, indexes and
model options are retained with provenance. The discovery completion flag means this reviewed
static source profile is closed; it does not establish operational database equivalence.

| Reference dependency | Source version/role |
| --- | --- |
| Django | 4.2.30; field, auth/contenttypes/admin/session and implicit association semantics |
| django-extensions | 3.2.3; inherited creation/modification clocks |
| django-guardian | 2.4.0; inherited permission and generic-object fields |
| django-typed-models | 0.14.0; discriminator, effective proxy classes and shared table ownership |
| django-celery-beat | 2.6.0; scheduler persistence |
| django-celery-results | 2.5.1; result persistence |
| django-waffle | 4.1.0; flags/switches/samples and inherited auth associations |
| django-elasticsearch-metrics | 2026.0.6 source version; metric document composition |
| elasticsearch-py | 8.19.3; document annotation dependency reference |

Exact revisions and license-file digests for all ten repositories appear in `source_repositories`.
The metrics repository has no matching release tag in the inspected public ref set; its pinned
checkout declares the required 2026.0.6 version. No dependency is installed or modified.
The source manifest hashes every cited model/contract/migration/schema file. The primary
application revision and previously recorded slice source hashes are preserved in `evidence.json`.

## Schema and identity decisions

`schema-core.garns` owns the canonical relational identity family. Every addon module and
`OsfCoreNavigation<core>` receives that same actual core instance. Direct assembly selection preserves sibling module argument identities;
[FINDINGS.md](FINDINGS.md) records the nested-assembly resolver limitation and admitted workaround.
The latter module holds association
queries and virtual descriptor providers, keeping the authored files inside the existing frontend
input budget. `schema-metrics.garns` models document identities outside document `_source` fields.
`schema-domains.garns`, `schema-structures.garns` and `schema-types.garns` provide enum wire codecs,
known document projections, recursive JSON and constrained scalar/codec domains.

`AbstractNode`, `AbstractProvider` and `BaseFileNode` are concrete typed-model table owners. Their
subclasses are effective proxies sharing the owner's table and discriminator, not independent
child tables with invented parent pointers. Owner fields include subclass contributions; subtype
records preserve their model-facing fields and discriminator restriction. Source abstract classes
and swapped Django User definitions do not acquire active resources. Empty enum foundations are
traits; concrete enum values and original wire values are inventoried separately.

Concrete many-to-many navigation reads the actual explicit or implicit association resource.
Abstract definitions expose host navigation contracts and list concrete owner bindings, without
inventing abstract join tables or stored owner arrays. Reverse FK/one-to-one navigation maps to
its actual forward identity relation. GenericForeignKey descriptors use real content-type/object-ID
columns and an optional external-resource host result. Missing targets return absence; lookup and
content-type errors remain source/host behavior. GenericRelation navigation and manager deletion
semantics remain explicit host contracts, with no fabricated SQL target foreign key or closed
runtime model union. A nonstored projection wrapper carries heterogeneous inverse results where
the frontend requires a value type inside a set.

Stored varchar lengths, integer widths/nonnegative ranges and numeric precision/scale bind the
actual field carriers. Array element lengths are retained. All 22 raw PostgreSQL ArrayField declarations permit NULL
elements in storage, independently of the outer column nullability and the child Field.null
validation setting; a child null=False remains an input-validation restriction. Source choices,
forms/full-clean/serializer validators and observed document facets remain validation contracts;
they do not become stronger unconditional database rules. The migration-only partial uniqueness
rules and the preferred institution-region condition have logical admission rules in their owning
resources, independently of the unsupported physical index declarations.

Defaults are written at the field. Constants such as `-1`, `"initial"`, `"Hidden"` and the notification
frequency list are literal values, resolved from the source rather than inferred from their types.
Creation and modification timestamps read `assigned now on create` and `assigned now on create,
update`. `now` is an explicit required value, not a new GARNS keyword: a lowering must supply it
for each relevant write/default evaluation. That binding lifetime is a contract documented here,
not a capability established by passing the current checker.

There is no `DefaultsHost`. Actual dynamic work uses named contracts: fresh BSON ObjectIds,
GUIDs checked against the blacklist and existing records, OAuth identifiers/secrets, and the
configured registration-provider lookup. Addons share the `ObjectIdentifiers` signature.
Configured endpoints, encryption defaults and the scheduler timezone remain named required
values. They are not frozen to their development defaults. `mailing_list_defaults` supplies the
known document `{"Open Science Framework Help": true}`; the current GARNS object-literal grammar
cannot spell its spaced key. A lowering must preserve per-record mutable-container independence.
Celery's `PENDING` constant is emitted as `"PENDING"`, verified against the
[Celery 5.3.6 source](https://github.com/celery/celery/blob/v5.3.6/celery/states.py#L120), matching
the application's lockfile. `mapping.json.default_decisions` records each translation.

Validation is separated by what it actually does. Bounds, statically resolved choices and array
child checks use readable predicates beside their records. These represent input-validation
steps, not unconditional row rules: Django `save()` does not automatically imply `full_clean()`.
The caller must preserve the source's required/blank handling and actual validation call sites.
Application checks such as `validate_title`, `validate_email`, cron parsing and document schema
validation retain named adapter contracts. Whole-document checks receive raw JSON, including
unknown keys; a dependency between fields is not a check of only the first field. These signatures
describe required behavior, not supplied implementations. The mapping identifies each use.
Unknown or unexpressed rules are explicit gaps, never hashed `validate_*` placeholders.

Encrypted, lowercase and datetime-aware JSON fields bind explicit codec formats. Recursive JSON
is the full null/Boolean/number/text/list/object domain. DateTimeAwareJSONField is a JSON subclass,
not a timestamp field; its tagged temporal/decimal codec is separately declared.

Public profile employment/education/social schemas, funding records, registration file-reference
answers, file storage-location requirements and all fixed-key search constructor objects have
named structures and typed projection contracts. Raw JSON stays open where the source permits
provider extensions, historical values or schema-dependent registration answers. File metadata
has observed optional hash/archive/vault facets; `bucket` is a provider-specific location key,
while the default folder-resource validator checks presence of service/folder/object. These source
schemas are application protocol definitions, not research-study exports.

## Persistence-facing behavior and remaining gaps

The separate contract ledger records 803 query, 403 mutation, 175 provider and 173 job boundaries
with source signatures, persistence operations and roles. It includes model methods, derived
search updates, addon storage/credential protocols and Celery tasks. This is recoverable source
contract coverage, not a reimplementation of every imperative path. Hosts retain lookup, guards,
authorization, sanitation, transaction/save behavior, signals, retry/error handling, manager writes,
remote effects and external bytes. No transaction across PostgreSQL, Elasticsearch, Celery and
remote file providers, exactly-once execution or durable task completion is implied.

All inventoried fields have structural or projection targets. Remaining constraint gaps include
physical indexes and ORM layout options, abstract/shared-owner key bindings, unresolved choice
domains, configured length bounds, document-identity computations and source annotations that
do not prove enforcement. `CollectionSubmissionAction` also declares integer fields with textual
choices; the corpus records that source inconsistency instead of inventing a conversion.
Their complete normalized source facts and enforcement loci remain in the ledger;
these gaps are not excuses to omit fields/defaults/associations. Backend numeric quantization,
codecs, identity allocation and host-provider execution still require concrete implementations.
Frontend admission cannot prove those implementations or migration replay equivalence.

Two source validation findings are recorded without changing dependencies: FILE_REFERENCE uses
`regex` and IRI format annotations while its Draft7 invocation supplies no explicit format checker;
and profile education/employment JSON repeat an `endYear` dependency key, so normal decoding
keeps the final dependency. The authored facts preserve effective source behavior and distinguish
it from intended URL/profile validation. Neither finding blocks the persistence inventory.

`research.garns` retains the original nine-record/eight-resource bounded projection, with its
small query/host/task examples. It is separate from the canonical expanded `OsfPersistence`
program and does not define its identity family or justify any comprehensive coverage claim.
Its scalar identifiers and opaque authorization adapter are historical example boundaries.

## Verification

From the `garns` member root, the supported checks are:

```sh
python -m garns check examples/public-applications/osf --json --require-complete
python tools/check_public_inventory.py examples/public-applications/osf --json --check-selections
```

The final strict frontend check returned `passed: true`, `complete: true`, zero diagnostics and
zero dependent obligations. The accounting/selection audit also passed with zero diagnostics:
4,602 field mappings, 4,470 modeled constraints, 725 explicitly recorded realization gaps,
and all 219 canonical resources selected. `evidence.json` and `audit.json` retain those results.
The accounting audit checks exact model/field/constraint bijections, authored targets and selected
resource reachability in the coherent world; source fidelity still depends on the separately
reviewed source facts. Strict frontend completion covers the admitted syntax/name/type/template,
relation and collection contracts. It is not database execution, host binding, application startup,
permission enforcement or proof that every business workflow was translated. All GARNS lines
fit 100 columns. Ten focused renderer regressions also pass, covering literal defaults, timestamps,
unknown-default rejection, direct bounds, whole-document arguments and quoted-string wrapping.
The renderer requires Python 3.13 to read current upstream Python syntax without executing it:

```sh
python3.13 examples/public-applications/osf/tools/render_schema.py
python3.13 examples/public-applications/osf/tools/test_render_contracts.py -v
```

The existing cached parser dependency is exposed with `PYTHONPATH`; no package installation,
compiler patch or runtime change was needed. Only OSF artifacts and their shared coverage-manifest
entry were updated. The source inventory, canonical resource families and other application
examples were preserved.
