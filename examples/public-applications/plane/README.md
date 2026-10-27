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
Django resources; `scheduler.garns` owns beat resources. `persistence_types.garns` supplies exact
scalar carriers, recursive JSON and typed host protocols. `persistence_shapes.garns` expresses
known JSON defaults as records. `complete.garns` selects all concrete canonical resources in
`CompletePlaneExample` / `CompletePlaneWorld`. Its shared aliases use `CanonicalPlane`,
`CanonicalDjango` and `CanonicalScheduler`; cross-module references use those same instances,
so declarations do not accidentally allocate a second nominal identity family. Ten canonical
association queries navigate actual through rows without duplicate stored columns. Mapping entries
identify both the selected instance and assembly resource path.

Source SQL nullability, primary/unique keys, conditional uniqueness, native integer ranges,
nonnegative integer checks, decimal precision, varchar limits and foreign identities are
modeled. Label uniqueness preserves the source's global name key for project-null live labels
and `(project, name)` for project-associated live labels. Choices, blank, ArrayField size and
custom validators instead belong to separately named input-validation contracts; they do not
silently narrow states admitted by SQL or Django bulk writes. Editable flags remain form
metadata. Source delete collector policies and relationship inverses are explicit.

Literal defaults retain their values. Per-insert UUIDs, timestamps, filenames, and source helper
callbacks use invoked typed host factory methods at the relevant lifecycle boundary. They are
not fixed module values or pure wall-clock/random functions. Exact codec, validation-policy,
object-path and lifecycle provider bindings remain host obligations. Declaring these logical
contracts does not provide an ORM or a database driver.

There are 620 explicit mapping gaps: 618 physical index facts and two source `DO_NOTHING`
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

The retained `domain.garns` and `operations.garns` provide an illustrative action facade:
Membership and IssueGrouping templates factor repeated relationships, while PlaneBundle supplies
one shared family. Move, assignment, archive and comment actions take persisted identities and
explicit permission snapshots; invoked Clock context supplies operation timestamps. Board and
AssignedToMe query dependencies are explicit. AssignedToMe scans assignments and joins the
unique issue identity, preserving multiple assignees per issue. This facade's simplified roles
and selected workflow policies are examples; exhaustive source state mapping belongs to the
canonical persistence files rather than these illustrative projections.

Backend source evidence in `settings/common.py`, `celery.py` and `bgtasks/` identifies PostgreSQL,
Redis, S3-compatible object storage and AMQP/Celery workers, including activity, notifications,
webhooks, imports, exports and cleanup. The source Issue.save sequence allocator uses a
PostgreSQL advisory lock. Declarative uniqueness does not implement that lock, task delivery,
permission refresh, transactional execution, object storage, or those provider adapters.
These are runtime realization limits, distinct from the 620 native-expression gaps above.

From the `garns` member root, the supported validation commands are:

```sh
python -m garns check examples/public-applications/plane --json
python -m garns check examples/public-applications/plane --json --require-complete
python tools/check_public_inventory.py examples/public-applications/plane --check-selections
```

The admitted frontend check covers eight GARNS files and 2,978 declarations: ordinary check
exits 0 with `passed=true`, zero diagnostics and `complete=false`. Strict mode exits 3 for
three retained open-definition obligations: PlaneWork's `require module Tenancy.S == S`,
PlanePlanning's `require module Work.S == S`, and PlaneActions.Board's
`<instantiated read dependencies>`. All 22 read-dependency records, including Board, AssignedToMe
and canonical association
navigations, are `fully_instantiated=true`; no obligation originates in a canonical concrete
persistence instance. These counts describe frontend evidence, not backend execution or proof of
complete
source discovery. The cached Lark environment supplies the existing supported route; no
frontend or dependency modification was needed.

The inventory accounting check with `--check-selections` exits 0 with zero diagnostics.
All 110 canonical resources are reachable from `CompletePlaneWorld`; the feature dictionaries
are bijective with the 1,796 inventoried fields and 4,282 constraints, including recorded gaps.

The canonical persistence entry point also passes strict completion independently:

```sh
python -m garns check examples/public-applications/plane/complete.garns --json --require-complete
```

This command exits 0 with `passed=true`, `complete=true`, zero diagnostics and zero dependent
obligations, selecting `CompletePlaneWorld`. It admits the canonical persistence program and its
imports; the whole-directory check still includes the three open illustrative template
obligations recorded above. `inventory.json` records both admission results separately.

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
