# Tactical RMM public-source inventory

This directory is an independently authored GARNS study and source inventory. It contains no
application records, private schemas, upstream implementation copies or captured output. Only this
application directory is implementation scope. The application, public dependency checkouts,
frontend, grammar, runtime, databases and services remain reference-only; none was installed or run.

The pinned public source is [amidaware/tacticalrmm at 86f95324][source]. Root `LICENSE.md` identifies
Tactical RMM License Version 1.0 and explicitly says it is not an open-source software license.
`api/tacticalrmm/ee/LICENSE.md` has separate EE terms. Public availability is not an open-source
license classification. EE persistence facts are independently inventoried without copying code.

[source]: https://github.com/amidaware/tacticalrmm/commit/86f95324e3e17a79823500ae7d8ed49c6aff7e6d

## Evidence and scope

`inventory.json` records stable repository/path/declaration identities, complete declared field
lists for discovered ORM models, inherited and implicit fields, association rows, defaults,
generation, relationships, constraints, source locations, migration operations and persistence
contracts. `mapping.json` accounts for every inventoried field and constraint against an actual
GARNS target or an individually evidenced gap. These counts are source declarations and fragments,
not a deployed-table count. `discovery.complete` closes the explicitly declared pinned-source
profile; frontend acceptance and runtime enforcement remain separate claims.

Application model entrypoints are `api/tacticalrmm/{accounts,agents,alerts,automation,autotasks,
checks,clients,core,logs,scripts,software,winupdate}/models.py`, plus `ee/reporting/models.py`.
They declare 42 concrete application models, including six reporting models, and abstract audit
contracts. Public framework contributions come from the pinned Django 4.2.30, allauth 65.2.0,
DRF 3.15.2 and Knox 4.2.0 sources. Optional debug/admin facts include Silk 5.4.0 and Django admin.
Django Extensions 4.1 ships no installed concrete model in its `models.py`. Exact dependency
revisions, URLs and license-file hashes are in the inventory.

`AUTH_USER_MODEL=accounts.User` swaps the framework User; sites is not installed; admin and debug
models are optional configured branches. Their declarations remain independently named record
contracts rather than phantom default tables. Reporting follows the shipped `not DEMO` branch.
The migration ledger includes shipped migration operations; field-name state is reconciled through
its dependency DAG without executing migrations.

`docker/docker-compose.yml` pins MeshCentral 1.3.1 as a separate service. Its public source revision
is `f436143527458d56da0336ea3047c006703fb4e4`; license evidence is recorded independently. The
bounded writer audit covers 15 root runtime JavaScript files with persisted writes. Migration
utilities, browser/API response objects and executable fixtures are excluded from the deployed
profile. Construction fragments and interpreted credential/permission structures are distinguished
from physical provider tables and collections.

## Authored program

`persistence.garns` is the canonical ORM field graph, with physical association resources and
read-only navigation queries over their authoritative through rows. `fleet.garns` inherits that
same family for its fleet queries and host job contracts; policy/task mutation behavior remains an
unimplemented obligation. `application.garns`
creates and selects the inherited family in a durable world placed on PostgreSQL. A second independent instance
cannot satisfy these identity references.

`documents.garns` expresses known MeshCentral construction/projection structures. Recursive
DocumentValue retains scalar, object and list structure and nominal BSON ID/binary/time carriers;
these records do not invent separate collections for every node, command or report subtree.
Construction shapes are named for their writer and discriminator, with distinguishing fields;
identical rendered shapes share a declaration while source sites retain separate audit identities.
`mesh-providers.garns` keeps the eight physical SQL tables in each MariaDB, SQLite and PostgreSQL
alternative in separate modules, selected worlds and deployments. Those 24 declarations are
three alternatives, not 24 simultaneous MeshCentral tables, and are separate from Tactical SQL.

Literal defaults include the Windows platform list and terminal shell choices. Clock and UUID
contracts are shared across equivalent fields but evaluated at each declared create, update or
default event. Task-name generation and framework request IDs remain separate host contracts. Django choices, maximum lengths and
validators have separate validation contracts; scalar blank and known choice checks are predicates;
time-zone lookups, framework format checks and array element validation remain host obligations; they are not blanket persisted-state invariants.
Django deletion policies express managed ORM-collector behavior, not a claim that raw SQL foreign
keys use ON DELETE CASCADE. Explicit SQL provider foreign-key actions retain their database locus.
Task dispatch and policy updates are unimplemented host obligations; source `.delay()` calls do
not establish transaction-on-commit dispatch.

## Remaining audit and gaps

The bounded source profile is reviewed: shipped ORM/framework declarations and implicit joins,
current migration field names/options, the 15 MeshCentral runtime writer files, and configured
provider schemas/indexes. Mongo/MongoJS retain 21 index definitions; NeDB has its distinct 12-index
profile. SQL provider variants remain separate. Dynamic mutable maps retain native recursive value
contracts and known source projections; external input does not become an invented closed schema.

All 40 PostgreSQL array fields distinguish outer column NULL from element NULL. PostgreSQL admits
NULL elements independently of Django base-field validation. Nine integer arrays use signed
16/32/64-bit carriers; VARCHAR elements retain native length bounds. Declared child null/positive
validation and array maximum-size validation remain separate from stored-state admission.

Individual mapping gaps distinguish unfinished authoring, provider realization, configured source
variants and source defects. Physical nonunique index DDL is not native resource syntax. SQLite
noninteger PRIMARY KEY null admission differs from a total logical identity and is recorded
explicitly. MariaDB/PostgreSQL text fields now use native stored-width intents. The provider still owns
CHAR padding, input truncation and collation equality, recorded as exact codec/comparison gaps.
SQLite CHAR/VARCHAR length annotations impose no invented length CHECK. These distinctions follow
[PostgreSQL character types](https://www.postgresql.org/docs/current/datatype-character.html),
[MariaDB CHAR](https://mariadb.com/docs/server/reference/data-types/string-data-types/char) and
[SQLite type affinity](https://sqlite.org/datatype3.html). Physical index lowering retains explicit
gaps.
No missing runtime is treated as proof that literal defaults or recursive values are inexpressible.

Source persistence-facing queries, mutations, jobs and providers are a separate contract inventory;
it does not claim to reimplement every imperative branch. Celery/Redis contracts are supported by
`tacticalrmm/celery.py`, settings and compose. MeshCentral Mongo storage remains a service boundary.
The report's alleged node/session/command collections and cross-store hardware joins are not
established merely by those service declarations. Its 35–40 SQL-table range is not a coherent
installed total once framework, EE and implicit join contributions are counted.

## Validation

Run from the `garns` member using the existing supported environment:

```sh
python -m garns check examples/public-applications/tacticalrmm --json --require-complete
python tools/check_public_inventory.py examples/public-applications/tacticalrmm --check-selections
```

Strict frontend admission and inventory/selection accounting pass with zero diagnostics. The
frontend is complete under `--require-complete`. Admission checks
names, identities, types, query dependencies, declared effects and selected-world reachability;
it does not execute a database, RPC, Celery, MeshCentral or a connector, or establish source
closure. No upstream script, installer or application was executed.

### Relationship translation

Django's abstract permission fields and swapped user declaration map to the
selected user navigation queries. Their membership comes from the association
rows. Silk, the inactive Django user and the framework site use external
identity contracts. These contracts add no selected storage tables. The Silk
response has a unique request link. Profile queries traverse the profile/query
association in both directions. The concrete reverse name is `profile_set`,
while the abstract declaration retains its own inventory name.
