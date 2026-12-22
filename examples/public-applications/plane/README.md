# Plane public persistence corpus

This directory contains independently expressed GARNS definitions and a source-fact inventory
for the pinned public Plane application. Its files are the implementation boundary. Upstream
sources, the frontend, grammar, runtime, and dependencies remain reference-only.

Public identity: [makeplane/plane](https://github.com/makeplane/plane), inspected from a fresh
public depth-one clone on 26 October 2026. The unchanged source revision is
`d9726d5c9615756135f3d6cd512ece8e2dd42902`; its license is AGPL-3.0-only (`LICENSE.txt`
and source SPDX notices). No upstream implementation, private data, application output, or old
scratch material is included here.

The pinned `apps/api/uv.lock` also identifies these framework sources. Public source archives
were SHA256-verified and inspected statically; none was installed, imported, or executed.

- Django 5.2.17, BSD-3-Clause; SHA256:
  `9d4d93be539a18ab80d058eb515900e10951e04c537c5a6b394fc49528d3251f`.
- django-celery-beat 2.9.0, BSD; SHA256:
  `92404650f52fcb44cf08e2b09635cb1558327c54b1a5d570f0e2d3a22130934c`.
- django-timezone-field 7.2.2, BSD-2-Clause; SHA256:
  `a004d0b19fe10bf5964cb21a65b36324b16a61879e4711c0dafdf8d6253e8ebc`.

`inventory.json` records repository URLs, revisions, discovery roots, exclusions, inheritance,
implicit fields, exact source locations, source enforcement loci, and migration evidence.
`mapping.json` accounts for every inventoried field and constraint with an authored target or
a precise gap. These are static source facts, not a database dump or a claim that historical
migrations have been executed successfully.

The inventory contains 181 models and value shapes, 1,796 fields and 4,282 constraint facts:

- 110 tables or implicit association tables: 98 Plane tables, six Django tables including the
  dynamic migration recorder, and six Celery beat tables.
- Ten abstract shapes, including inherited audit, soft-delete, authentication and session bases.
- Nineteen source enums, preserving wire values and labels separately from GARNS enum names.
- Forty-two nested default-value shapes with 270 explicit keys. Recursive JSON remains available
  beside known shapes because a default object does not close the stored JSON domain.

Discovery traverses all `apps/api/plane/db/models/` modules recursively, including the seven
integration models, `db/mixins.py`, and four `plane/license/models/instance.py` tables. Installed
applications in `settings/common.py` determine framework contributions. Swapped Django User is
excluded in favor of Plane User; auth permissions/groups, content types, sessions, implicit
joins and the migration recorder are included. Celery results is locked but not installed and
contributes no table here. Framework AutoField/BigAutoField selection and implicit field limits
are recorded from the pinned source/configuration.

`persistence.garns` owns the connected Plane resource graph. `framework.garns` owns contributed
Django resources; `scheduler.garns` owns beat resources. `persistence_types.garns` supplies
scalar carriers, recursive JSON and typed host protocols; `persistence_shapes.garns` expresses
known JSON defaults. `complete.garns` selects `CompletePlaneSource`, a world containing the
Django, Plane and scheduler components. Plane receives the selected Django component so its
authentication foreign keys refer to the same resource identities. Ten association queries
navigate actual through rows without duplicate stored columns. Mapping entries identify selected
resource paths.

Source SQL nullability, primary/unique keys, conditional uniqueness, native integer ranges,
nonnegative integer checks, decimal precision, varchar limits and foreign identities are
modeled. Label uniqueness preserves the source's global name key for project-null live labels
and `(project, name)` for project-associated live labels. Choices, blank, ArrayField size and
custom validators instead belong to separately named input-validation contracts; they do not
silently narrow states admitted by SQL or Django bulk writes. Editable flags remain form
metadata. Source delete collector policies and relationship inverses are explicit.

Literal defaults retain their values. Per-insert UUIDs, timestamps, filenames, and source helper
callbacks use invoked typed host factory methods at the relevant lifecycle boundary. They are
not fixed module values or pure wall-clock/random functions. The random-color defaults share the
source `get_random_color` callable, and the webhook, exporter and API token defaults share
`generate_token`; the API label uses its separate `generate_label_token` callable. Celery timezone
comes from its configuration-dependent provider. Each invocation is evaluated at the field default
event. Exact codec, validation-policy, object-path and lifecycle provider bindings remain host obligations. Declaring these logical
contracts does not provide an ORM or a database driver.

One construction gap brings the total to 621. SocialLoginConnection.medium
accepts None during Django initialization (`apps/api/plane/db/models/social_connection.py:15–24`).
The host must supply a value before storage in the required column.
The other 620 gaps cover 618 physical index facts and two source `DO_NOTHING`
delete policies (`IssueActivity.issue` and `IssueActivity.issue_comment`). The current language
has no physical index declaration or registered no-action delete policy. Identities and inverse
relationships for those two fields remain modeled; neither a false cascade nor a false restrict
policy replaces the source behavior. Index facts include implicit/field metadata and must not
be read as 618 distinct physical indexes. There are no broad unclassified field placeholders.

The separate contract inventory contains 983 statically recoverable persistence-facing query,
mutation, job and provider boundaries, with source signatures and receiver-qualified roles.
Dictionary-only and unqualified call candidates are excluded. Evidence from 167 migration files
is retained separately from current declarations. This inventory does not translate every
imperative handler, prove dynamic dispatch completeness, or replace source/runtime review.

The source contract inventory records persistence-facing query, mutation, job and provider
boundaries. These remain source references and unimplemented obligations, not claims of executable
handlers, authorization or runtime guarantees. The previous illustrative facade has been removed.

Backend source evidence in `settings/common.py`, `celery.py` and `bgtasks/` identifies PostgreSQL,
Redis, S3-compatible object storage and AMQP/Celery workers, including activity, notifications,
webhooks, imports, exports and cleanup. The source Issue.save sequence allocator uses a
PostgreSQL advisory lock. Declarative uniqueness does not implement that lock, task delivery,
permission refresh, transactional execution, object storage, or those provider adapters.
These are runtime realization limits, distinct from the 620 native-expression gaps above.

From the `garns` member root, use `python -m garns check examples/public-applications/plane
--json --require-complete` and `python tools/check_public_inventory.py
examples/public-applications/plane --json --check-selections` with the pinned Lark environment.
These checks concern frontend admission and static accounting; they do not execute upstream code.
The earlier cached strict frontend check passed with six files, 2,644 declarations and no diagnostics or
open obligations. Selected accounting passed with all 110 resources reachable and no diagnostics;
that historical run recorded 620 constraint gaps.

IssueActivity and IssueComment attachment arrays bind each stored URL element to Text with a
200-character limit, matching the implicit Django URLField varchar width. URL validation and
the ten-element limit belong to separate input contracts; neither is a database URL-pattern
or stored-array-cardinality invariant.

PostgreSQL array elements remain nullable even when Django's child URLField has `null=False`:
the stored types are `list<optional<BoundedText200>>`. The child nonnull rule is enforced only
by the separate input URL contract. Outer array-column nullability is unchanged.

The same PostgreSQL null-element distinction applies to ExporterHistory.project and
IssueVersion.assignees, labels and modules: UUID elements use an optional wrapper in persisted
arrays; separate named input shapes retain nonnull UUID children. Outer column nullability and
nominal UUID representation remain unchanged.
