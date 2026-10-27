# Backend-specific renamer modules

Implementation follow-up: [RenamerMappingValidation.md](RenamerMappingValidation.md)
records concrete naming validation and proposal output. Physical lowering, baseline
verification and adoption in this design remain future work.

Status: proposed concrete design and worked example, 28 October 2026. Not parser
syntax or an implemented lowering API. This document specializes the reviewed
[identity discussion](SchemaIdentityAndSnapshots.md); it does not amend the
accepted backend interface by implication.

Subsequent parser milestone: [RenamerParserSyntax.md](RenamerParserSyntax.md)
records the operator's concrete-deployment-only restriction and the implemented
braced entry states. It supersedes this draft's entry spelling and template-host
suggestion. Other lowering/adoption portions below remain unimplemented proposals.

## Authority and boundary

The operator chose full concrete paths, a new rename entry node, lowering-defined
properties and values, output as importable GARNS, proposed-file review, and a
separate deployment/renamer for each lowering implementation. They requested this
worked design and authorized a local design-checkpoint commit without pushing.
Editable scope here is this document and its checkpoint record. Compiler, grammar,
migrators, dependencies and live databases remain reference-only. The separate
live-backend migration work is not completed or expanded by this document.

## Ownership and meanings

One concrete unified target selects one backend lowering implementation, one
profile, one logical application selection and one accepted renamer module. Build
and deploy are actions on that target. PostgreSQL and SQLite targets can use the
same world definition; they do not share their physical renamer modules. Their
independent world creations also retain distinct selected-owner identities.

A rename entry assigns a lowering-defined physical property to a full concrete
logical-node path. It does not rename a GARNS declaration or execute ALTER TABLE.
A source path repair can preserve the old table/column name. A changed physical
value is a proposed physical change, subject to migration admission; the initial
migrator still rejects altering or renaming existing tables.

The compiler owns path resolution, selected-instance identity, baseline checks,
module import and diagnostics. The plugin owns its property vocabulary, value
validation, physical roles and emitted names. Plugins receive resolved IR nodes;
they do not parse arbitrary GARNS or independently resolve paths.

## Proposed surface

The following is proposed GARNS syntax, unsupported by the current parser. It
chooses `target` for the unified build/deploy node and restricts the new scoped
import to renamer modules inside that node. This does not enable general nested
imports throughout modules or textual inclusion.

```garns
module CRM<type Id> {
    public record Company { id: Id name: Text }
    public resource Companies of Company { identity(id) supplied }
}
world Application<type Id> {
    public create CRM<Id> as crm
}

target PostgresMain {
    create Application<Text> as application
    world application
    backend postgresql version "18.1"
    lowerer "garns.postgresql" mapping version 1
    namespace "public"
    baseline "names/postgresql.accepted.json"
    import "names/postgresql.garns" as Mapping select {Names}
    language python
}

target SQLiteMain {
    create Application<Text> as application
    world application
    backend sqlite version "3.50.4"
    lowerer "garns.sqlite" mapping version 1
    namespace "main"
    baseline "names/sqlite.accepted.json"
    import "names/sqlite.garns" as Mapping select {Names}
    language python
}
```

These examples exercise naming only: Text does not thereby become admitted by the
initial bounded-integer logical IR slice. Its tagged contract and backend admission
must be implemented before this whole application could be lowered. The surface
also does not add an implementation of either target or renamer grammar.

Ordinary imports with `select {Names}` bind the exported renamer directly in a
concrete deployment's member scope. The package alias alone does not select it.
Discovery uses declaration kind; no special import or use-renamer clause exists.
A deployment may have other ordinary imports, but distinct selected renamers are
ambiguous. Aliases of one renamer count once. Renamer modules have one exported
container and cannot contain executable bodies, arbitrary type creation or imports
of further modules in this first slice.

Import paths are relative to the deployment source. The renamer owns a literal
proposal destination resolved relative to its own file; it is output-only and is
not read as another import. An initial renamer may contain only this destination,
without accepted mappings or a baseline. Proposal generation remains explicit and
grants no deployment readiness. Output must differ
from the accepted input, including normalized/symlink-equivalent paths. Missing
input is an error in ordinary analysis/build/deploy. Initial generation is a
separate explicit bootstrap-proposal operation: it permits no accepted input,
produces only a proposal, and grants no deployment readiness. The concrete CLI
spelling is deferred; it is not an implicit missing-file fallback.

A target template may declare these settings, but operations require a fully
selected concrete target. Full entry paths address that selected target by name;
there are no implicit template arguments or shortened relative relation paths.
Existing build/mainBuild and deployment/mainDeployment behavior is unchanged
until an explicit syntax/default-discovery migration is implemented. No automatic
conversion, ambiguous mixed-mode selection or new CLI default is implied here.

Entry paths are resolved in the importing target's selected-program context, not
as lexical references within the generated file. Thus the generated file need not
import the application back and cannot create an import cycle just to name it.
The first path component must identify that concrete target. Traversal follows
selected components/inherited members and ends at a relation or a field projected
through that relation's concrete record type. A standalone record-field path does
not substitute for the stored field. Unknown or latent/unselected paths refuse;
there is no filesystem lookup or backend SQL identifier lookup inside these paths.

## Generated PostgreSQL file

Illustrative file after successful proposal adoption:

```garns
export renamer Names {
    format "garns.renamer" version 1
    state accepted
    target PostgresMain
    lowerer "garns.postgresql" mapping version 1
    backend postgresql
    namespace "public"
    proposal "postgresql.proposed.garns"

    rename PostgresMain.application.crm.Companies
        object "relation:company"
        property "relation.table_name" = "companies"
    rename PostgresMain.application.crm.Companies.id
        object "field:company-id"
        property "field.column_name" = "company_id"
    rename PostgresMain.application.crm.Companies.name
        object "field:company-name"
        property "field.column_name" = "company_name"
}
```

The SQLite file has its own target/lowerer/backend/namespace envelope and uses
SQLite-owned properties, for example `relation.table_name` and `field.column_name`
with values `company_rows`, `id` and `name`. Equal property spellings do not make
the two plugins' vocabularies or maps interchangeable. Importing either module
into the other target is an error before physical generation.

A generated file additionally has a structured `baseline` metadata block with
format revision, accepted-input digest (or explicit bootstrap-none), prior applied
state/physical-manifest digest, selected-model digest, target binding and the
plugin's mapping-format identity. Digests are versioned canonical SHA-256 values,
not revision labels. The block's fields are mandatory and generated; the example
omits concrete hash values because those depend on complete fixture artifacts.
The file is therefore a complete naming example, not a standalone validated
release snapshot. A future parser fixture must supply actual matching digests.

The exact proposed metadata shape is:

```garns
baseline {
    mode continuation
    accepted "sha256:<accepted-input-payload>"
    applied "sha256:<prior-applied-state>"
    physical "sha256:<prior-physical-manifest>"
    model "sha256:<current-selected-model>"
    binding "development/crm/postgresql"
}
```

Angle-bracket portions above are documentation placeholders for 64 lowercase hex
digits, not allowed literal digest values. Bootstrap instead uses `mode bootstrap`
and `accepted none`, `applied none`, `physical none`; model and binding remain
required. Bootstrap proposals are not ordinary imports. The binding identifies
the concrete deployment lineage, not a connection secret or machine path.

The independently pinned JSON record selected by `baseline` has exact keys
`format` (garns.renamer-pin.v1), `binding`, `lowerer`, `mapping_version`,
`accepted_digest`, `applied_state_digest`, and `physical_manifest_digest`.
Digest fields are SHA-256 strings in the encoding above. The applied fields are
null only before first installation. A missing pin is permitted only for explicit
bootstrap proposal/adoption. Publishing a new accepted map changes accepted_digest;
applied fields advance only after verified migration success, so adopting a file
does not pretend the database already changed. The same distinction applies when
there are several accepted candidate revisions against one applied baseline.

The canonical file digest is computed over the parsed semantic payload, including
its metadata, excluding comments, whitespace and the digest's own external value.
The target's independently pinned baseline record stores that digest and the
expected prior applied state; a file cannot declare its own expected authority.
Proposal metadata records the exact accepted input and selected model on which it
was based. A file edit changes its payload digest and requires renewed adoption.

`object` is the retained continuity anchor from the baseline. It is not a hash of
path spelling, source offsets or template arguments. The compiler checks its
baseline existence/owner, one-to-one continuation and destination identity.
Initially allocated objects receive fresh anchors in bootstrap/new-object proposals.
A changed alias spelling never merges independent created instances. Fields are
addressed through the selected relation, not only through a reusable record type.
Parent relation ownership is part of a field anchor's continuity check.

## Plugin property descriptor and API seam

Each lowerer describes its mapping-format revision and a closed property registry.
Each property descriptor declares eligible logical-node kinds, a tagged literal
value type, physical role, requiredness, uniqueness/collision domain and whether
changing it implies a physical migration. Names are strings in this slice; no
backend expressions or executable callbacks may be embedded in a file. Future
non-string properties need explicit tagged value contracts, not string coercion.

The proposed request/result additions to the backend contract are:

- Input: resolved logical IR; target/profile; validated imported renamer entries
  keyed by exact logical-node ID and property role; pinned baseline identities.
- Output: physical program; complete effective physical manifest; proposed
  renamer payload; diagnostics; provenance linking properties to IR/source nodes.
- Validation: reject unknown plugin/property/format, wrong node kind, invalid
  identifier, missing required property, conflicting continuity or collisions.

The plugin may request names for tables, columns, document fields, indexes,
constraints or other generated roles. Multiple auxiliary objects use stable role
keys owned by that plugin, scoped to a resolved logical node; they do not invent
fake source fields. A role cannot silently change meaning across mapping-format
revisions. Unsupported old revisions fail explicitly unless a separately specified
mapping-format conversion is selected and reviewed. Plugin implementation upgrades
need not reject an old mapping when its declared format is still supported.

The compiler detects duplicate assignments after path resolution: two aliases of
one node cannot assign the same property twice. Collision checks use the backend's
actual namespace/case/truncation rules. A name unusable under a new profile yields
a diagnostic and proposal, never silent replacement of an accepted physical name.
A database version change triggers revalidation, not unconditional name regeneration.

## Proposed-file lifecycle and repair example

1. Explicit bootstrap proposal allocates names/anchors and writes the proposed
   filename without creating or modifying the database. Review/adoption establishes
   the first accepted file and independently pinned baseline record. Installation
   then creates physical objects/initial data under the migration state guard.
2. Later lowering reads the accepted map before choosing physical names. It
   preserves valid assignments and emits a separate proposed file plus a structured
   change report. Accepted input is never overwritten during lowering.
3. Suppose CRM now requires a new type argument and Companies becomes Accounts.
   The application binds the new argument explicitly in its create declaration.
   The old map path fails resolution; ordinary lowering is blocked at that entry.
4. Repair analysis can propose replacing the full path with
   `PostgresMain.application.crm.Accounts`, retaining `relation:company` and the
   physical string `companies`. Its field entries use the corresponding new
   full paths and retained field anchors/column strings. Suggested matches remain
   unapproved; equal shape or an LLM suggestion is not continuity proof.
5. If a required argument is still missing, report it at the selected creation and
   mapping entry. A proposal cannot silently bind an argument or choose another
   specialization. Once concrete, verify ownership, nominal/bound type contracts
   and compatibility separately from whether the names resolve.
6. A proposal carries `state proposed`. Broken/unmatched entries stay visible with
   diagnostics in the change report; the proposal is not eligible for activation.
   Adoption validates the candidate against the exact current graph and baseline,
   obtains explicit decisions for uncertain continuity, and rejects unresolved or
   conflicting entries. It checks that accepted input is still the expected digest.
   Stale proposals must be regenerated/revalidated rather than overwrite new work.
7. Adoption writes an accepted file and its pin as one logical publication. The
   implementation must either publish them atomically through one authoritative
   manifest/pointer or detect every interrupted mismatch and fail closed. This
   design does not assume that two ordinary file writes are atomic. Prior accepted
   artifacts remain recoverable. Adoption authorizes mapping selection, not DB DDL.
8. Compare the new physical manifest with the applied database marker. Unchanged
   physical names/contract may permit the existing null transition; an actual
   table/column rename still requires an explicitly supported migration. The
   current migrator refuses unsupported changes even after map adoption.

Every selected stored node/required role needs a continuation or explicit new
allocation; prior roles need continuation or explicit disposition. Deletion from
the file is not authorization to drop data. Report removed roles rather than
quietly forgetting their old physical objects. Shared IR nodes emit one entry per
physical target/role; independently created equal-shaped nodes remain distinct.

## Diagnostics and acceptance cases

Proposed codes, with a primary entry/import location and related target, binding,
baseline and declaration locations:

| Code | Condition |
| --- | --- |
| E_RENAMER_BACKEND | Wrong target/backend/lowerer or unsupported mapping format |
| E_RENAMER_BASELINE | Missing accepted input, wrong digest/state, stale proposal |
| E_RENAMER_PATH | Full concrete logical-node path does not resolve |
| E_RENAMER_UNBOUND | Required template argument or selected specialization unresolved |
| E_RENAMER_PROPERTY | Unknown property, wrong node kind or value contract |
| E_RENAMER_CONFLICT | Duplicate role/anchor claim or physical namespace collision |
| E_RENAMER_INCOMPLETE | Required role lacks a mapping or prior role lacks disposition |
| E_RENAMER_MIGRATION | Adopted mapping implies an unsupported physical transition |

Implementation acceptance uses synthetic schemas and actual computed baselines:
bootstrap proposal/adoption; successful unchanged import; retained relation and
field names after explicit source-path repair; independent template instances;
wrong PostgreSQL-versus-SQLite import; wrong field owner; unknown plugin property;
missing argument; stale proposal; conflicting aliases/anchors; new and removed
roles; failure between accepted-file/pin publication; and refusal of an actual
physical rename by the current migrator. None of these tests may silently weaken
an unsupported logical type or backend requirement to obtain a passing fixture.

No implementation, import grammar, migration execution or acceptance review is
claimed by this checkpoint. The next review should examine this proposed surface
and plugin seam before they become a compiler contract.
