# CAPEv2 public-source inventory

This directory contains an independently authored GARNS source inventory and program. It contains
no malware, executable samples, traces, application records, copied implementation or test fixtures.
Only this application directory is implementation scope. Public sources, dependencies, frontend,
grammar, runtime, databases, machinery and processing engines remain reference-only.

The pinned public source is [kevoreilly/CAPEv2 at 5eead011][source]. Root `LICENSE` identifies GNU
General Public License version 3; source notices remain authoritative. Exact public framework
revisions, repository URLs, source paths and license-file hashes are recorded in `inventory.json`.
Django 5.1.14 and allauth 65.13.0 follow `poetry.lock`, alongside DRF 3.15.2 and the shipped
Django Extensions 3.2.3 contribution (no installed concrete model in `models.py`).

[source]: https://github.com/kevoreilly/CAPEv2/commit/5eead011d13d74cf0e8699967d36bf91e1a86db4

## Inventory and authorities

`inventory.json` separates actual ORM/association declarations, inherited/framework fields,
enum domains, document constructors/mutations, source constraints, migration operations and
persistence-facing query/mutation/job/provider contracts. `mapping.json` accounts for every
inventoried field and constraint using actual declarations or individually evidenced gaps.
`discovery.complete` closes the declared pinned-source profile; compiler acceptance and runtime
enforcement remain separate claims.

Core entrypoints are `lib/cuckoo/core/data/{task,samples,machines,guests,db_common,guac_session,
audit_data}.py`, plus AlembicVersion in `lib/cuckoo/core/database.py`. There are 13 core mapped
classes, three core association tables and separate schema bookkeeping. `dist_db.py` contributes
Node, Machine, Task, ExitNodes and worker_exitnodes in a separate service database. Web models
are Tenant/UserProfile and ApiKey, plus installed framework contributions and implicit joins.
These must not be combined into a single claimed deployed-table total.

There are three independent SQL authorities. Core supports configured PostgreSQL or SQLite
fallback. `web/web/settings.py:110` keeps Django auth in `siteauth.sqlite`. Distributed defaults to
`sqlite:///dist.db` in `conf/default/distributed.conf.default:12`, with its own connection option.
The authored deployments preserve all three stores; a PostgreSQL core does not turn the web
database into PostgreSQL. Field-name migration state is reconciled through the shipped Django
dependency DAG without executing migrations. Alembic operations remain separate inventoried facts.

Mongo reporting writes `analysis`, `calls` and `cuckoo_schema`; SCHEMA_VERSION is text, not an
integer. MongoDB and Elasticsearch reporting are disabled in the shipped reporting template.
BrokerJobItem is an external DynamoDB/HTTP job-directory interface keyed by job_id, not a fictional
application-owned SQL table. Artifact storage uses object keys/container paths through local or
S3-compatible adapters, separately from the report document model.

## Authored program and source flow

`persistence.garns` supplies canonical row resources and physical joins. `analysis.garns` inherits
that family for source-supported task/sample/lineage queries, timestamped task mutations and
scheduler/report host roles. `application.garns` creates that family in the selected durable `CapeApplication` world and places
resources on their actual core, web or distributed store. Read-only M2M queries use authoritative
join rows; ORM navigation is not an additional array column.

`documents.garns` records known literal structures and literal-key mutation facets from 29
processing files, the actual Mongo/Elasticsearch writers and report_doc, plus Signature.as_result,
file metadata and persisted statistics/feeds contributions. `lib/cuckoo/core/plugins.py:324–328`
wraps Processing.run output under its plugin key; line 367 merges it into results. report_doc copies
that report, creates screenshot/count fields and replaces process calls with chunk references.
This path distinguishes persisted payloads from unrelated report formatter/API dictionaries.
Document shape and mutation names describe their producer or fields; source locations remain in
the mapping and inventory rather than being part of GARNS declaration names.
Native recursive DocumentValue includes nominal BSON binary, ID and time carriers: report_doc
explicitly preserves Binary and can produce bytes during UTF-8 normalization. Actual SQL JSON
columns retain the separate pure recursive Json contract.

The actual `analysis` source retains an open BSON map in `AnalysisDocument.payload`; `_id` is a
source-key projection, not a second physical document field. The provider decode/encode contracts
preserve every raw key and value. `known_reports` binds the auxiliary `AnalysisReportRoot` view to
that payload. Every known key has an explicit presence slot: `present` means wire-key existence,
so present-null remains distinct from absence. An absent slot's value is ignored; projection never
inserts a missing key into the raw payload. Typed slot projections are populated only for values
admitting their known shape, otherwise remain null while the raw value survives. These host codec
postconditions are declared obligations, not an implemented reporting engine. `reportTaskId` returns
null for absent/noninteger info.id, so the report query does not manufacture an identifier.

The Task route uses null for no override. The source Boolean false at
`lib/cuckoo/core/data/task.py:71` is retained as `source_literal` in the inventory.
In `lib/cuckoo/core/analysis_manager.py`, `route_network` reads the configured
route when the task has no override. Text `"false"` is a distinct explicit route.
This normalization describes the application contract. Database coercion of the
original Boolean into a string has not been verified.

Literal defaults and per-row host factories are represented explicitly. The task status default
is the source constant `pending`; shared text predicates describe Django field validation,
without adding a database constraint. Non-null Boolean, integer, timestamp and identity carriers
exclude Django empty values by their types; their mapping notes retain field-validation locus.
JSON blank validation remains a host contract because empty lists and objects are meaningful.
Clock contracts distinguish Django time, naive UTC, and the distributed local clock; each call
remains at its declared default or lifecycle event, with supplied-value behavior unchanged. SQLAlchemy native Enum
admission is a PostgreSQL/provider protocol; the SQLite fallback is not assigned an invented enum
CHECK. Django choices and validators are validation contracts, not automatic database state rules.
SQLAlchemy FK ondelete comes from the actual ForeignKey, while relationship cascade/delete-orphan
remain ORM lifecycle facts. Django on_delete describes the ORM collector. Raw SQL behavior and
managed operations must not be conflated by a future adapter.

The pending-task query illustrates status/priority ordering but omits the source options substring
exclusion and optional category filters. The trusted timestamp input does not invent a pure clock.
The special distributed_completed marker updates source completion time without becoming a
persisted status enum member. Scheduler claiming/locking and that marker remain host behavior.
Host run_analysis/process_report roles correspond to Scheduler, AnalysisManager, MachineryManager
and processing responsibilities, not evidence of Celery. There is no cross-store transaction claim.

## Remaining audit and report corrections

The reviewed source profile closes shipped ORM/framework declarations and joins, current Django
migration names/options, the five-file active core Alembic chain, 27 Processing classes with 25
root keys, additional root mutations and the actual Mongo/Elasticsearch persistence transforms.
The producer graph records nested network/behavior output, None and empty branches, temporary
exclusions, partial/pruned reports and MT-only metadata. Known TTPS, family-detection, statistics
and feed-path structures have typed projections. Imported CAPE_REPORT/custom plugin values remain
native open document interfaces where the source itself accepts them. Physical index and provider
codec/lowering gaps remain individually evidenced; no missing runtime implies native defaults,
values or relationships are inexpressible. Persistence-facing behavior contracts do not reproduce
every API branch or claim a complete executable reporting engine.

The report's 25–30 PostgreSQL tables and 10–14 Mongo collections are not established as coherent
installed totals. Report subtrees are not collections. Alleged guest_snapshots, routing_interfaces,
task_parent_links and yara_signatures_index are not these core ORM declarations; actual lineage
uses sample_associations and the task tag table is tasks_tags. The claim that Celery/Redis own VM
snapshot/detonation work is contradicted by inspected scheduler/manager ownership and unsupported
by the application dependencies. PostgreSQL and Mongo are configuration choices, not proof that
every installation runs both.

## Tag membership

The two keyless resources preserve the association tables declared in
`lib/cuckoo/core/data/db_common.py` lines 46–60. Neither table declares a primary key or
a uniqueness constraint on the pair. Both retain their nullable endpoints. Task links retain
the source cascades. Four membership queries test existence in both directions, preserving
the same core deployment bindings. Multiple matches leave the existence test true.
See `machines.py` lines 185 and 293–296 and `tasking.py` lines 359–360 in the same directory.
The translation describes reads. It does not assign link identities or execute writes.

## Validation

Run from the `garns` member using the existing supported environment:

```sh
python -m garns check examples/public-applications/cape --json --require-complete
python tools/check_public_inventory.py examples/public-applications/cape --check-selections
```

Strict frontend admission passed with no diagnostics and no dependent obligations. The
selected-world inventory audit passed for 205 models, 1,018 fields, and 1,319 constraints,
including 126 recorded constraint gaps. All 42 mapped resource declarations are reachable
from the selected world. Frontend admission checks names,
identities, types, query dependencies and declared effects; accounting checks actual targets and
selected-world reachability. Neither proves exhaustive source fidelity or runtime enforcement.
No upstream installer, script, database, VM or analysis was run. GARNS lines are at most 100 columns.

### Relationship translation

The abstract Django user and permission mixin inherit their group and
permission navigation through the selected user's two association queries.
The unique join pairs remain the sole stored representation of membership.
