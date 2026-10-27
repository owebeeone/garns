# veo312-web: comprehensive public persistence inventory

Pinned public source: [veo312-web](https://github.com/Chojikun/veo312-web),
revision `4ad153b2e1b2ff8a09255e500466a6ee5001d48e`. Inspected on 2026-10-26.

The primary factual model is [persistence.garns](persistence.garns), supported by
[inventory.json](inventory.json) and [mapping.json](mapping.json). The older
`domain.garns` remains a secondary synthetic exemplar; its invented fields, guards,
sequence uniqueness and workflow choices are not evidence about the source schema.

Scope permits changes only within this application directory. Source checkouts,
frameworks, frontend, grammar, compiler, runtime and dependencies remain reference-only.
No upstream application scripts, installation, provider requests or services were run.
Public facts are independently expressed; no source implementation or comments are copied.

The inventory has **17 models/document shapes, 88 explicit field entries,
89 constraints/semantic facts and 11 persistence-facing contracts**.
Abstract/inherited entries repeat inherited fields deliberately, with provenance; these
counts must not be read as a count of deployed tables. Every inventory field and
constraint has exactly one mapping. A mapping marked `gap` still points to the explicit
carrier/shape wherever possible, then states the source semantics that GARNS cannot
realize. There are 0 field-semantic gaps and 16 constraint-semantic gaps. Compiler
acceptance is not evidence that those gaps have been implemented.

The source declares two application Django models: `VideoProject` (11 fields,
including implicit BigAutoField id) and `VideoGenerationLog` (6 fields, including id).
All fields are retained: owner, title/description/prompt, nullable image and video URL,
status, GCP path, timestamps; log project, status/message, nullable API response and time.
Project status choices are pending/processing/completed/failed; log status is free text
and actual worker writes also include error/warning. Choices are Django validation,
not an invented database enum. Foreign keys, CASCADE/SET_NULL, inverse accessors,
blank versus null, lengths, implicit/default/callable values and indexes are inventoried.
The nullable JSON response retains recursive `Json`; `GenerationApiResponse` is a known-key
projection, which explicitly captures
all source-accessed keys (generation_id/status/video_url/error). The recursive `Json` domain
retains arbitrary unknown keys and unvalidated JSON values;
the .get accessor view intentionally collapses missing and null, matching source behavior.

`requirements.txt` pins Django **4.2.7**, resolved to public tag commit
`fd1fb92ebd4967aa89f1325df995fb0fa07350c1`. Static `git show` inspection of that tag
provided exact source definitions; no checkout change or dependency install was needed.
The inventory pins the BSD license digest, source digests and every installed contrib
migration file. It includes User, Group, Permission, ContentType, Session and LogEntry;
three implicit auth association tables; and the migration-recorder operational table.
Four abstract base shapes are separately inventoried. `User` explicitly flattens all
AbstractBaseUser, PermissionsMixin and AbstractUser persisted fields. Session likewise
retains its inherited key/data/expiry fields. Many-to-many navigation uses read-only query
projections;
their actual storage is in the separately modeled keyed, pair-unique association tables.
Contrib AppConfigs retain AutoField; application models and the recorder use the
project BigAutoField default. The recorder creates its own table, outside normal
migration files. An existing deployment could retain an earlier recorder schema.

No application migration directory or initial migration is shipped. Current model
source is the intended application schema authority; this does not establish a deployed
schema. Django installed migrations are explicit framework authority. Dashboard tutorial
dictionaries are transient presentation data. MongoDB settings do not demonstrate a
Mongo collection, and no collection has been invented. Redis broker/result persistence
is a separate Celery provider boundary.

Actual persistence contracts cover submission, owner-filtered list/detail/status,
Celery generation and provider calls. The task transitions processing/completed/failed,
appends logs, optionally uploads an image, starts a generation, polls up to 60 times
at five-second intervals, downloads output and uploads it to GCP. Generated object keys
are `generated_videos/{project.id}_video.mp4`; image upload keys are
`video_images/{project.id}_{project.image.name}`. GCP uploads make blobs public and save
the public output URL/path. The provider contract includes deletion by object path;
no model-deletion hook invokes it. GARNS queries preserve owner filtering and log order;
the generation task is an explicit host requirement, not an invented retry protocol.

Confirmed limitations, outside implementation scope: prompt enhancement is a deterministic
placeholder rather than implemented Vertex inference; database inserts and Celery dispatch
have no declared atomic publication protocol; no application migrations are supplied.
These do not block an exhaustive source inventory, but deployment or operational claims
must account for them. The README claims MIT but the checkout has no LICENSE file;
terms for upstream expression reuse remain unverified. No-license status has not been
used to omit public schema facts.

Validation from the GARNS member root, using an environment with the project's
required Lark dependency available:

```sh
python -m garns check examples/public-applications/veo312 --json --require-complete
```

Both factual and secondary synthetic files pass together: exit 0, zero diagnostics,
`passed: true`, `complete: true`, zero dependent obligations. An independent structural
audit matches every inventory field/constraint key to its mapping and every target
record/field or read-only membership query to authored GARNS. This proves static admission and
audit coverage only;
Literal defaults, nominal domains, generated keys and invoked host timestamp/UUID factory
contracts are
expressed in GARNS. Django lengths/choices, declared host validators and deletion policies
are modeled where supported. Index DDL, migration authority, file storage and object-key
absence distinctions are separately accounted; static declarations are not runtime proofs.

Canonical resources are selected once through `VeoSource.Data` in the exported
source world. Every mapping includes this selected path; all foreign-key references
therefore use the same module-instance identity family. Synthetic resources are not
part of this source assembly.

Django choices and URL/email/username validators are separate optional validation
predicates. They do not narrow stored rows: `save()` and bulk SQL need not call
`full_clean()`. Persisted text intents enforce only actual storage lengths; integer
range checks retain their database locus. Each validation mapping records this locus.

Fresh generation uses typed host methods invoked at each declared create/update/save
boundary. Object IDs, UUIDs and timestamps are not module-lifetime scalar requirements.
Callable Django defaults invoke the clock separately on each default evaluation.

The latest common inventory audit also passes with `--check-selections`: every
canonical resource resolves to an instantiated identity reachable from its exported
source world, with zero dependent obligations. Source-field policy coverage and
strict per-application compilation both pass after the factory-lifetime repairs.

Remaining annotation categories (mapping entries, not counts of missing grammar features):

- Provider realization: 13 index entries, including inherited/implicit index facts.
  Evidence: application models.py:36; Django sessions/base_session.py:29 and
  db/models/fields/related.py:1283. These concern index execution, not missing field coverage.
- Abstract inheritance accounting: 2 constraint annotations. AbstractUser username uniqueness
  and AbstractBaseSession session-key identity are modeled on concrete UserRows/SessionRows;
  the abstract shapes do not own independent tables (Django auth/models.py:344;
  sessions/base_session.py:27).
- Source query behavior: 1 ordering annotation, application models.py:27. MyProjects requests
  the actual descending order; generic Django default-order application remains a host contract.

The nullable length-bounded ImageField path is fully modeled. Its external image-byte
storage/lifecycle obligation is a provider annotation, rather than an unmodeled field.
The GenerationApiResponse view matches source dict.get access at tasks.py:80/:99/:109/:155;
that view intentionally conflates missing keys and null. Its getter fallbacks are read
facts, not persisted defaults. The raw api_response Json authority preserves all source
keys and values. There are zero remaining field/projection gaps and zero demonstrated
grammar-wide impossibility findings.

Many-to-many navigation is implemented only by read-only membership queries over
GroupPermissionsRows, UserGroupsRows and UserPermissionsRows. Owner records and abstract
shapes carry no duplicate stored permissions/groups lists. Empty membership means no
through rows, rather than a second stored-list default. Mapping metadata records the
canonical strict/audit commands and latest successful results.
