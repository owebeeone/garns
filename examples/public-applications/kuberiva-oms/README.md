# KubeRiva OMS: comprehensive public persistence corpus

Public reference: [KubeRiva/OMS](https://github.com/KubeRiva/OMS), revision
`953f243f3e7a096262710481fa82fd12f1e47936`, inspected 2026-10-26. The existing fresh,
depth-one public checkout remains pinned. Its license is Apache-2.0. These are independently
expressed schema definitions and normalized source facts, with no application implementation copied.

The editable boundary is this example directory. Upstream, the GARNS compiler, grammar, runtime and
all dependencies remain reference-only. No application imports, scripts, installs, services,
migrations, environment files, private material or repository history were used.

## Inventory closure and authority

`inventory.json` inventories the declared source profile: PostgreSQL models and initialization DDL,
Mongo index/read/write sites, Elasticsearch mappings, Redis/object-storage boundaries, Settings,
known embedded persisted payloads, and persistence-facing router/service/worker contracts. Its
`discovery.complete` means this source profile was reviewed to closure; it does not claim observed
production state or infer unavailable fields in arbitrary user JSON/BSON documents.

| Source family | Models | Coverage |
| --- | ---: | --- |
| SQLAlchemy tables | 46 | 636 columns, 77 navigations, 5 computed properties |
| Source enums and constant domains | 45 | Both independently declared PaymentTerms vocabularies |
| Abstract framework base | 1 | Registry only; contributes no persisted columns |
| Settings | 1 | 35 fields; 5 computed properties |
| Mongo collections | 10 | Driver `_id`, observed writer/read/index fields and nested values |
| Elasticsearch document mappings | 2 | Declared properties, nested lines, `_id` and `_index` |
| Native Redis and object stores | 2 | Cache entries and object metadata/body |
| Embedded persisted shapes | 61 | Configuration, events, proposal/context/cache payloads |
| **Total** | **168** | **1,376 fields; 1,922 constraints** |

The 46 table classes cover AI proposals/experiments/attributes/widgets/outcome labels; users,
groups, API keys and brand roles; B2B accounts/contacts/addresses; brands/configuration/nodes;
connectors/events/inventory mappings; customer profiles/addresses; inventory/items/adjustments/
reservations; invoices/lines/payments/credit memos; lifecycles/steps; fulfillment nodes;
orders/items/allocations/shipments/webhook endpoints/events; organizations/environments/roles;
returns/items/refunds; and distribution groups/members/sourcing rules. Each has an exact source
identity, field facts, constraints and evidence in the inventory.

All ten observed collections are represented: `order_events`, `product_catalog`,
`webhook_deliveries`, `error_events`, `error_issues`, `sourcing_outcomes`, `sourcing_patterns`,
`node_performance_metrics`, `account_events`, and `notifications`. Index-only or read-only evidence
is identified separately from an observed writer. Optional provider schemas do not establish that a
store is configured or populated.

The source uses SQLAlchemy 2.0.30, motor 3.4.0 / pymongo 4.7.2, Elasticsearch client 8.13.0,
Redis 5, Celery 5.4, Pydantic and optional boto3. Exact dependency and server evidence is recorded
in `external_dependencies`. `Base.metadata.create_all` and additive DDL in `postgres.py` and
`env_registry.py` are separate authorities; Alembic is declared but no migration revision chain is
shipped. The inventory preserves 135 DDL occurrences, normalized storage variants, and 17
nullability differences. Canonical SQL definitions follow the current ORM/fresh-schema profile;
legacy deployed layouts are not guessed from additive statements. See [findings](FINDINGS.md).

## Authored schema and selected programs

`mapping.json` accounts for every source model, field and constraint. Targets identify actual
record fields, resource keys/uniqueness clauses, queries and their owner parameter, nominal domain
bindings, rules or typed lifecycle events. No field is silently omitted. Selection metadata
identifies the canonical assembly, world and actual resource instance.

- `carriers.garns` defines UUID/ObjectId and native date/decimal codecs, recursive JSON and BSON.
- `relational.garns` owns all 46 SQL resources in one identity family. It represents declared keys,
  nullability, literal defaults, foreign keys/deletion rules, bounded strings/integers/numerics,
  enum bindings, reverse queries, scalar projections and computed properties.
- `documents.garns` defines all document/configuration/embedded shapes. SQL JSON and open Mongo
  values retain recursive alternatives alongside available structured shapes; an observed writer
  shape does not become an invented database shape constraint.
- `providers.garns` declares object/cache resources and read-only search sources.
- `deployment.garns` selects `OmsSql.database` in `OmsSqlWorld`, `OmsMongo.documents` in
  `OmsMongoWorld`, `OmsObjectStorage.objects` in `OmsObjectWorld`, `OmsRedisCache.cache` in
  `OmsCacheWorld`, and `OmsSearchProjection.provider` in `OmsSearchWorld`. These separate worlds
  preserve incompatible storage/transaction boundaries. Search owns its immutable document shapes
  and source rows; its nested line shape is shared from the document module.
- `domain.garns` preserves the earlier, explicitly illustrative fulfillment study. Its proposed
  safeguards and simplified operations are separate from the exhaustive canonical source model.

Factories generate UUID/ObjectId values separately on each omitted insert. PostgreSQL `now()` uses
transaction time. ORM-only onupdate, parent-delete cascade and delete-orphan behavior uses typed,
row-addressed lifecycle contracts, invoked during the current write when the source trigger applies.
An explicit
supplied timestamp bypasses the omission hook. Those hooks do not claim SQL DDL enforcement or
Celery delivery. All 73 FK deletion policies are separately audited: 22 database cascades, four
SET NULL actions and 47 implicit NO ACTION policies represented as restrict. All 21 ORM
parent-delete cascades have separate child-deletion callbacks alongside association-unlink
delete-orphan callbacks. Scalar inverse projections do not invent missing SQL uniqueness.
PaymentTerms string columns remain bounded Text with their defaults: a separately documented enum
vocabulary does not turn them into database enum columns.

Native numeric domains preserve precision/scale and PostgreSQL NaN through a tagged wire codec;
input normalization rounds to scale before checking precision. Host functions for codecs, BSON
values, list projections and binary64 arithmetic are explicit contracts, not claims of implemented
provider execution. Generation uses effectful factory methods, never a falsely pure random/clock
function. Source enforcement locus is preserved: SQL state, ORM lifecycle, API validation, provider
protocol and documentation are distinguished in metadata.

## Behavioral inventory and remaining gaps

The 455 contracts are separate from model coverage: 124 mutations, 94 queries, 107 persistence
helpers, 92 provider boundaries and 38 Celery jobs. Their signatures, defaults, decorators,
operations and evidence are retained. The canonical module declares the jobs as host task
boundaries. This inventory is not an imperative reimplementation of every route, integration,
retry policy, routing decision, authorization check or workflow.

All 1,376 fields have modeled targets. Of 1,922 constraints, 1,753 are fully represented,
18 have modeled logical uniqueness with an explicit physical-index subgap, and 151 have only a
native-policy gap. Thus 1,771 constraints retain logical modeled targets and 169 have some recorded
native-policy gap. The physical policies are 116 SQL index declarations, 52 Mongo index declarations
and one Redis expiration policy. Mongo gaps distinguish ordered/text/TTL/multikey policies;
scalar uniqueness is modeled where its source field domain is known. Arbitrary BSON/array index
keys are not falsely reduced to scalar uniqueness. Every gap retains exact source evidence and
semantics. These policies require native declaration/lowering/provider work; their absence does
not imply missing logical models, recursive JSON support, defaults or domain constraints.

Provider correctness, codecs, external stores, queue execution and deployed migration state have
not been executed or proved. [FINDINGS.md](FINDINGS.md) records source discrepancies and the small
frontend finding separately; no out-of-scope implementation is included.

## Validation

From the GARNS member root, with the existing cached Lark dependency on `PYTHONPATH`:

```sh
python -m garns check examples/public-applications/kuberiva-oms --json --require-complete
python tools/check_public_inventory.py examples/public-applications/kuberiva-oms \
  --json --check-selections
python examples/public-applications/kuberiva-oms/audit_inventory.py \
  ../scratch/public-applications/OMS
```

The strict frontend check returned exit 0, `passed: true`, `complete: true`, six files, 1,972
declarations, zero diagnostics and no dependent obligations. The closure audit independently
checks the pinned source and all ORM members, value domains, named tables, Mongo collections,
model/feature bijections and authored formatting. The shared accounting check verifies exact
target existence and canonical world reachability. These checks admit supported static semantics;
they do not prove upstream behavioral equivalence or execute providers. All GARNS lines are at
most 100 columns and have no trailing whitespace. No content was discarded to pass compilation.
