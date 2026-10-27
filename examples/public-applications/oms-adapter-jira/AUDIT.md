# OMS Jira adapter source audit

Scope authorization: comprehensive application persistence/schema and recoverable source contracts,
restricted to this example directory. Public dependency clones under ignored reference space close
specific schema questions; no dependency, frontend, grammar, runtime or upstream edits occur.

## Inventory and authority

Both ORM modules, all three migration versions, all production Pydantic classes (including command
seed inputs), outbound dictionary construction, consumed webhook members, services, tasks,
endpoints, seed command, configuration and locked dependency versions were inspected. Recorded
HTTP cassettes and seed contents were not imported or replayed.

Inventory/mapping bijection: 65 shapes, 220 fields, 93 constraint records. This is four concrete
application SQL tables, one abstract SQL model, one SQL enum, eighteen Pydantic wire/seed records,
six wire enums, sixteen constructed/consumed document shapes, eighteen Redis/provider value shapes
and one migration-framework SQL table. A provider nested record does not count as an application
table or collection. Every field and constraint has a target or exact gap, including inherited
id/mp_id/jira_id and the dependency-owned alembic_version.version_num.

Source authority is current models plus migration head81e0a4381b6c, not initial migration alone.
Historical mp_id uniqueness is explicitly removed. project_id and parent_id are not SQL foreign
keys. CommentType has Project/ProjectItem enum labels. DateTime defaults to timezone=False.
No application secondary indexes or check constraints are declared beyond the listed keys/domain.
No application Mongo model, bearer-token cache or report-invented table is supported by discovery.

Framework evidence is pinned and digested: Flask-SQLAlchemy2.5.1 resolves inherited abstract models
and default table names; SQLAlchemy1.4.17 resolves integer autoincrement/nullable/DateTime defaults;
Pydantic1.8.2 resolves Optional defaults and class-valued non-fields; Alembic1.6.5 owns version_num
VARCHAR32 primary key. The exact locked Celery5.1.0, Kombu5.1.0 and redis-lock3.7.0 sources define
Redis provider data. All these references are read-only and unregistered with the workspace.

Redis application locks derive from REDIS_BROKER (default database3), while task broker/results
use REDIS_HOST (default Redis database0). Singleton acquisition polls every second, has no lease
expiry and releases by token in finally. Signal lists expire after the default1000ms. Celery's
result metadata default expiry is one day. Queue priority lists, routing sets, unacked hash and
sorted time index, plus restoration mutex are provider data; none proves durable business jobs,
remote idempotency or exactly-once processing. Only two source application tasks are present.
Testing config uses eager tasks; non-testing config selects Redis. Extended result metadata and
callback/signature shapes are conditional provider values, not enabled application features.

Known records, enums, nested lists and arbitrary dictionary values are all authored. Recursive
JsonValue is supported and is used only where source actually declares arbitrary dict/JSON.
Forty-seven constraint mappings retain exact codec, Pydantic-coercion, loading/lifecycle or source
mismatch boundaries. No missing runtime is misreported as inability to express a record shape.
Configured Jira key expressions, native Redis data types and tuple/base64 encodings have explicit
host/physical-boundary gaps; same-key literal dictionary shapes are directly modeled.

## Confirmed source mismatches, outside implementation scope

- JiraClient._handle_project_item_event adds ProjectItem without required project_id
  (services/jira.py:54; model and migration require it). Impact: the shown create path cannot
  satisfy the database constraint. Suggested follow-up: isolated synthetic SQL event-path test.
- The project update branch queries ProjectItem using project mp_id (services/jira.py:45);
  project-item update only constructs a query (line59). Impact: wrong/missing mapping or no
  external update. Suggested follow-up: reconcile update paths with intended resource dispatch.
- comment_updated accesses mp_id on an unmaterialized SQLAlchemy Query (tasks/jira.py:24).
  Impact: normal Query has no mapped-row mp_id. Suggested follow-up: materialize and test lookup.
- Event.timestamp is assigned the datetime class, not annotated (services/mp.py:37). Pydantic's
  untouched-type discovery excludes it (pydantic/main.py:217,311). Impact: task cursor assignment
  receives a class-valued attribute rather than the response datetime. This is source mismatch,
  not a language datetime limitation; no repaired field is invented.
- create_comment_jira2mp supplies None for one required-int MPMessage owner field
  (services/jira.py:129-136; services/mp.py:77-78). Impact: the declared Pydantic wire constructor
  rejects the shown mutually exclusive owner pattern. Suggested follow-up: reconcile requiredness.
- MPClient.list_message accesses response.messages before Pydantic parsing and places that access
  inside the HTTP-get expression (services/mp.py:294-301). Impact: the raw response contract is
  inconsistent with the declared list wrapper. Suggested follow-up: isolated client contract test.
- update_issue_jira2mp sends local project_item.id rather than mp_id (services/jira.py:109).
  Impact: local and remote identifiers need not coincide. Suggested follow-up: verify request ids.
- SO-OfferType's id receives the entire selection dictionary (services/mp.py:142-144).
  Impact: it differs from the scalar voucher-selection shape. The exact dictionary is retained
  in GARNS; upstream API compatibility requires a separate synthetic request test.
- Seed accepts project_items/comments but persists only projects and cursor
  (commands/seed.py:37-53). Impact: accepted inputs are not restored. Suggested follow-up: document
  or implement the omitted seed branches under separate authorization.

These findings do not block public source schema authoring. No upstream corrections or additional
business collections are authorized by discovery. Other deployment compose service-name mismatches
remain infrastructure findings, not evidence that the application stores Mongo documents.

## Verification

The supported strict check exits0 with passed=true, complete=true, zero diagnostics and zero
dependent obligations. Inventory/model/field/constraint sets have exact bijections; AST comparison
covers every annotated production Pydantic field, including nested classes and command inputs.
All GARNS lines satisfy100 columns. Source and inspected dependency file digests are retained.

Semantic selection checks resolve all four application SQL resources and framework AlembicVersions
to OmsAdapterWorld through OmsAdapterProgram; no canonical SQL resource remains unselected.
The canonical strict invocation is
`python -m garns check examples/public-applications/oms-adapter-jira/program.garns --json --require-complete`.
It also exits0 with passed=true, complete=true and zero diagnostics/obligations.

The existing cached Lark1.3.1 environment was used without installing anything. No upstream
application, SQL database, Redis worker or remote API was executed. Compiler acceptance is
frontend admission only; physical provider encodings and observed defects remain explicit.
