# Schema identity, saved models and physical naming

Status: discussion proposal, 28 October 2026. This does not amend the reviewed
backend/IR contract or implement migration, naming or snapshot behavior.

## Scope

The user requested readable instantiated-model output, links from lowered files
back to source, stable names across template expansion and schema changes, and a
way to relate a new schema to what was built previously. This proposal concerns
artifact and identity design only. Compiler/backend code, current schemas and
external dependencies are reference-only. No Git operation is implied.

## Save meaning and mapping separately

Clarification from the user: the readable generated GARNS snapshot should itself
contain structured identity and physical-mapping metadata, primarily for relations
and their table/collection names. Separation below is conceptual; it does not
require independent files or a separate ledger as the only design.

Save a versioned, canonical resolved semantic model as the machine-readable truth.
Generate a readable instantiated-GARNS/model view from the same data for review;
it is not a second independent source of semantics or an identity oracle.
Retain template origins, chosen specializations, bindings and source mappings even
though the model contains concrete selections rather than open templates.

Save a per-deployment physical manifest alongside it. For each concrete logical
object and lowering role, record the store, namespace, actual physical name,
representation/codec, backend profile and relevant compiler/plugin revisions.
This includes auxiliary indexes, constraints, sequences, presence markers and
routines, not only tables/columns. Link both artifacts by checked version/digests.

The generated GARNS view can embed this manifest in versioned metadata sections:
for each instantiated relation, retain its continuity ID, authored and expanded
qualified names, owner-instance identity, template origin/selected specialization
and arguments, plus mappings keyed by deployment/store and lowering role. Each
mapping names the actual table or collection and relevant backend/profile.
Keep metadata machine-readable and round-trippable; comments alone must not carry
the only identity record. No concrete annotation grammar is selected here and the
current parser does not yet support such a generated-snapshot format.

Embedding these sections lets the prior generated GARNS be a self-contained
analysis input, not just a display. Pin its artifact-format revision and semantic
digest and link it to the selected physical deployment baseline. Do not overwrite
the previous released snapshot when generating a candidate version. A separate
IR encoding or sidecar may still be useful, but must agree with the embedded data
and cannot independently reinterpret its identities.

The baseline must be explicitly selected. A successful candidate compilation is
not proof it was deployed. Future migration execution must also verify applied
history and actual state, as described in the existing migration draft.

## Author mappings in the build

The user selected the build as the likely authoring location for baseline selection,
approved old-to-new relation continuity mappings and naming hints/overrides. The
world remains the reusable logical definition. The build selects which lineage
and decisions apply; its generated resolved snapshot saves the effective mapping
metadata. A deployment/store-specific physical manifest still records how each
selected target realizes those decisions. Choosing build ownership for authoring
does not imply one table name across every database namespace or deployment.

Heuristic and AI-assisted matches are proposals. They must pass a review loop
before becoming accepted build mappings when continuity is uncertain; compilation
must not silently promote a guess. Store the accepted decision and baseline
reference so later builds do not repeat the same ambiguity. Explicit retained-ID
continuity can carry forward automatically; it does not waive compatibility checks.
Concrete syntax and the mapping-review command/workflow are not yet defined.

Build mappings can refer to relations by their full qualified paths through the
selected world and components. Resolve the old endpoint in the pinned baseline
snapshot and the new endpoint in the current selected graph. Each endpoint must
resolve to a concrete relation, not an open template, module or similarly named
field. Preserve the resolved logical IDs in the generated metadata; paths remain
human-readable locators and can change without becoming new identities.

Illustrative endpoint references, not a proposed mapping statement grammar:
baseline `oldApplication.crm.Company`, current `application.sales.Companies`.
An approved continuity mapping links their logical identities and retains the
prior physical table name. A requested physical table rename is separate.

The user also proposed generating a reusable mapping module that the build imports
and composes. This keeps generated continuity information inspectable and separate
from the reusable world. Whether composition uses ordinary module selection or
inheritance, and the precise binding syntax, remain design choices; the current
grammar does not yet define these mapping declarations.

If a referenced relation disappears or its template contract changes, report a
positioned mapping diagnostic. Analysis can propose a new qualified endpoint or
the additional argument needed to instantiate the mapping module. A suggestion is
not accepted merely because it resolves: resolve both sides against pinned
snapshots, check ownership/identity, bound types and required structural contracts,
then preserve or request explicit semantic-continuity approval as appropriate.

AI-generated repairs are reviewable source changes, not authority or proof. The
compiler can establish declared structural/type/identity obligations, but matching
shapes alone does not establish business intent or data compatibility. Accepted
decisions must be tied to the compared snapshot digests and relevant mapping
assumptions; a changed input requires revalidation and, where meaning changed,
renewed review. Future migration execution needs separate actual-state/data
verification and application authority. No claim of absolute correctness follows
from a heuristic suggestion, an LLM review, or compilation alone.

## Unified build/deploy target: proposed shape

The user subsequently requested collapsing build and deployment into one node.
This revises the earlier split: one concrete target owns the selected world,
code-generation settings, backend/version/configuration, baseline and mapping
module selection. Build and deploy become actions on that selection. Reusable
templates can produce test and production targets; they can share logical
continuity mappings while supplying different store locations and physical
namespaces. An action must not silently select a different mapping revision.

This is a design sketch only. The existing grammar still has separate build and
deployment declarations and file-scope imports. The spelling of the unified node,
scoped imports, mapping statements and version references is not settled. The
following YAML is explanatory notation, not executable GARNS:

```yaml
target: Main
world: application
generation:
  language: Python
database:
  backend: PostgreSQL
  version: "17"
mapping:
  module: "mappings/customer-schema-v2.garns"
  revision: "customer-schema-v2"
  baseline: "snapshots/customer-schema-v1.garns"
actions: [analyze, build, deploy]
```

The mapping module is selected inside the target's scope. A scoped import is the
user's proposed mechanism; it must have explicit binding and name-resolution rules
rather than textually injecting declarations. Pin the module's content digest and
baseline digest in the resolved output; a revision label alone cannot detect a
changed file. Do not overwrite the prior released mapping when creating a candidate.

### Repair a mapping after adding a template argument

Suppose the baseline relation `oldApplication.crm.Company` has retained continuity
ID `company-relation` and table name `companies`. Its previous current endpoint no
longer resolves because the selected CRM template now requires an account type.
Analysis reports an error at that mapping endpoint, with the missing parameter and
template declaration as related context. No output eligible for deployment is
produced by silently dropping the broken mapping or allocating a replacement name.

The author binds the template parameter, selects the resulting concrete relation,
and records a new mapping revision. Illustrative data, not GARNS syntax:

```yaml
revision: "customer-schema-v2"
continues:
  baseline_relation: oldApplication.crm.Company
  current_relation: application.sales.Companies
  current_bindings:
    AccountType: AccountId
  retain_identity: company-relation
  retain_table_name: companies
```

The current endpoint is resolved after applying the target's actual bindings;
listing bindings in a report cannot independently instantiate or override it.
Validate both endpoints, ownership, concrete bindings, structural obligations and
one-to-one continuity claims. A new alias can provide a readable endpoint, but it
cannot itself prove continuity or collapse distinct created instances. The
accepted revision retains the old identity and table name; a physical rename is
a separate explicit decision for future migration analysis.

Completeness needs explicit accounting: every selected stored relation must have
either a validated continuation or an explicit new-object allocation. Every prior
relation must be continued or have an explicit removal/disposition decision.
New relations have no old endpoint, and intentional removals have no current
endpoint; neither should require a fabricated match. Missing or broken required
entries are errors. This describes desired validation, not implemented checks or
permission to execute removals. Analyze may still return a partial report with
errors to support repair.

## Database-side mapping precondition

The user proposed storing the active mapping identity/digest in the database
itself, using a GARNS metadata table or backend-equivalent collection/record.
This supplies an applied-state precondition instead of relying solely on which
mapping file happened to be supplied at compilation. The metadata is scoped to
the managed database/namespace and application binding, not a single global
version for every application sharing a database.

An application artifact records the mapping/state digest it expects. Before
serving database work it checks that the active database marker matches; missing,
mismatched or in-progress state refuses readiness. A migration artifact records
both expected prior and resulting state digests. It must check the prior state
under exclusive migration coordination before applying changes, then publish the
resulting state only after all required schema/data steps and verification succeed.
Checking first and later running without coordination permits a race and is not
sufficient. Existing application sessions must be drained or fenced while an
incompatible migration runs; startup checks alone do not protect live processes.

Where the backend supports the required transactional boundary, commit changes
and the resulting marker together. Otherwise retain explicit in-progress/failed
state and recovery information; do not advertise success after partial work.
The old marker must not authorize ordinary operation against a half-changed
database. Initial installation explicitly creates the first marker after successful
creation/verification; a missing marker on an existing managed database must not
silently trigger initialization. Runtime coordination and recovery implementation
remain deferred migration work.

A mapping digest identifies the names/identities used; it does not detect every
schema or behavior change. Preserve a separate canonical schema-state digest (or
a versioned state manifest digest covering schema and physical mapping), because
two schemas may retain exactly the same names. Record the digest format and scope.
The marker is an assertion of successfully applied state, not proof against manual
database edits; introspection or other drift checks remain separate. A checksum
does not provide authenticity or data-correctness proof.

For the initial strict design, runtime requires an exact active-state match.
Supporting rolling upgrades or several compatible application versions later
would require an explicit compatibility policy, not silently accepting different
hashes. The full map can stay in the saved artifact, with its digest and artifact
reference in the database; storing the full map there is optional. A complete
revision chain is not a prerequisite for this expected-old-to-new transition.

## Required transition mechanics before general migrations

The user now requires migration mechanics to guard mapping use even while general
migration planning/transformation is unavailable. Every newly lowered candidate
must be compared with the selected applied baseline before it can be activated.
Different source text or IR serialization alone does not demand database changes:
compare canonical deployment-relevant schema and physical-mapping state, excluding
diagnostic provenance, formatting and other nonsemantic differences. A changed IR
may also require application artifact updates without changing database state.

The minimum mechanism describes initial installation, an unchanged-state no-op,
and a transition with expected-old and resulting-new state digests. Initial install
requires an explicitly new managed namespace and successful creation/verification.
A no-op requires matching verified state and makes no schema change. A changed
database contract requires a validated transition plan; if the necessary migration
operation is not implemented or supplied through a supported reviewed route,
refuse activation with an unsupported-transition diagnostic. Never replace a hash
just to make a new artifact's readiness check pass.

Use the same scoped metadata record, coordination, in-progress/failure handling
and post-success publication rules described above. Analysis and offline lowering
may still produce candidate artifacts and explain required transitions without
connecting to a database or claiming deployment readiness. The desired mechanics
are now a requirement for safe activation; this document records that requirement
but does not implement a migration runner, backend drivers or automatic transforms.

### Initial supported migration: revision-only transition

User clarification: the first supported migration should be a null migration that
updates the recorded hash through the migration mechanism. Treat this as an
explicit transition, not a bypass or merely an unrecorded no-op. Distinguish the
canonical candidate/release revision digest from the physical schema-and-mapping
fingerprint: a new resolved revision can retain the same physical contract.
The database metadata records both, with their digest formats and scopes.

The null migration verifies the expected prior revision and physical fingerprint,
requires the proposed physical fingerprint to remain unchanged, and atomically
advances the revision digest under migration coordination. Its only database
change is the GARNS metadata update; it emits no application-schema or data
transformation. If the physical contract differs or comparison cannot establish
equality, reject it as requiring an unsupported migration. A new hash alone never
establishes that equality. Application readiness checks the expected recorded
revision and physical contract according to the strict policy above.

This supersedes describing every physically unchanged candidate as only a no-op:
an identical already-active revision is a no-op, while a different revision with
an unchanged physical contract uses the explicit null migration. Initial schema
installation is separate bootstrap work. General schema/data-changing migrations
remain unsupported in this first migration slice. These are design requirements;
no runtime migration mechanism has been implemented here.

### Bootstrap, additive tables and declared zero state

The user expanded the proposed initial migration slice beyond null transitions:
support first installation and creation of new tables, including explicitly
declared initial data. This supersedes the earlier null-only boundary as a design
requirement; it does not authorize implementing a general migration engine here.

Bootstrap transitions from an explicitly uninitialized managed application binding
to its first recorded revision. Verify the selected namespace is suitable and
that managed objects do not unexpectedly already exist; absence of a hash alone
does not prove an empty database. Create the selected physical objects in dependency
order and establish declared initial data, then publish the successful revision
and physical fingerprint. Existing unrelated database objects need not make the
whole database unusable, but must not be silently adopted or overwritten.

An additive transition must preserve all existing managed physical contracts and
names. Its permitted changes are new owned tables/backend-equivalent resources,
their supported dependent objects and their declared initial data. References to
existing resources require capability/constraint validation. Changes to existing
tables, destructive changes, and population derived from existing application data
remain outside this initial slice unless separately designed. Adding a table is
not automatically safe merely because its name is new.

The zero-state declaration specifies initial rows/documents and stable logical
seed keys for newly created resources. Empty is an explicit valid initial state;
ordinary field defaults describe values for inserted rows and do not imply a row
exists. Resolve seed values through concrete types, required fields, identities,
constraints and cross-seed references. Order dependent inserts or reject cycles
that the backend cannot support. Keep reproducible declared seed values separate
from environment-supplied inputs; never embed deployment secrets in snapshots.
Exact seed declaration syntax and permitted value expressions remain undecided.

Treat initial data as a versioned installation action, not desired contents that
are reapplied on every application startup. Retrying after interruption must use
recorded transition/seed progress or rollback semantics, preserving exactly which
initialization succeeded; never overwrite subsequent user edits to make a retry
appear successful. Include the initialization specification in the release/plan
digest while keeping its one-time action distinct from the ongoing physical
schema fingerprint. Backend-specific atomicity or recovery requirements still
apply, and publish the active marker only after creation and initialization succeed.

The resulting first design scope is: explicit bootstrap, identical-state no-op,
revision-only null migration, and validated additive-resource migration. General
schema alteration and data transformation remain deferred. No initializer,
migration runner or new GARNS syntax is implemented by these notes.

## Persistent identity mechanism

### Pin lineage as well as contents

The user requires accidental mapping replacement to fail rather than start a new
name allocation. Give each mapping lineage a persistent identity scoped to the
target/store binding. Each immutable revision records its canonical content digest,
the exact predecessor revision digest, and the semantic/physical snapshot it was
based on. Labels and filenames are human locators, not sufficient revision checks.

The target's checked-in baseline selection (or separately pinned release record)
states the expected predecessor lineage and digest. Validate the supplied mapping
against that expectation before lowering; do not let the mapping file itself be
the only authority for which predecessor was expected. For deployment, future
applied-state verification must additionally compare the actual environment's
baseline. A build-only check cannot establish what was deployed.

Bootstrap is explicit: an initial target has a declared new lineage and no prior
baseline. A missing mapping on an existing lineage is an error, not an implicit
bootstrap. Wrong lineage, unexpected predecessor, modified pinned contents,
conflicting continuations or unexplained retained-name changes produce errors.
Parallel candidate revisions may share a predecessor; they do not become one
linear history until a successor is explicitly selected. Do not silently take
the file with the largest version label or newest timestamp.

An intentional switch is a reviewable source change recording the expected old
baseline, proposed new mapping and continuity/name differences, with explicit
decisions for changed objects. Revalidate the resulting mapping against both
snapshots. Approval is tied to those digests, so changing either input invalidates
that approval. This detects accidental substitution relative to the pinned record;
hashes alone do not establish authorization, business intent or correctness if
someone also changes that record. Normal review/access controls remain relevant.

The first binding allocates logical IDs; subsequent bindings retain them from the
chosen baseline snapshot. A checked-in identity ledger was an initial option, not
a requirement: embedded generated-GARNS metadata can carry the same record. Paths
and names are locators for authoring and diagnostic suggestions, not proof of
continuity. Rebinding a moved/renamed declaration records an explicit old-ID-to-new
declaration decision. Source hints could also express continuity; their exact
syntax and its relationship to generated metadata remain open.

Keep definition/member continuity IDs and owned-instance slot continuity IDs
separate. A concrete stored object's ID can be derived from the persistent owner
slot lineage, member continuity ID and explicit logical role. Two independent
creates retain distinct owners even with identical arguments. Explicit sharing
retains the existing owner. File offsets, declaration order, carrier equality,
display names and hashes of template arguments alone are not persistent identity.

A specialization can preserve a member's logical role through an explicit
continuity anchor; equal spelling across specialization bodies is insufficient.
Changed bindings/specializations may preserve ownership identity while changing
the resolved type or behavior: those differences still require compatibility
analysis and potentially a transformation. Retaining an ID does not prove that
data is compatible or waive migration review.

## Carry physical names forward

### Lowering returns the realized mapping

The user clarified that the lowerer must report its chosen names. The lowering
input supplies retained mappings and explicit naming decisions; a successful
result returns a structured physical-object manifest alongside generated artifacts.
The compiler must not reconstruct actual names from source paths or SQL text.
For each object, record logical continuity ID, lowering role, target/store binding,
backend profile, namespace and actual identifier. Auxiliary objects also need roles
so one relation can map to a collection/table plus indexes, constraints or other
backend-specific objects without assuming a one-to-one physical representation.

Prior names are scoped to the relevant database/deployment binding and namespace.
Logical continuity can be shared across test and production or different backends;
equal physical names across those lowerings are neither required nor sufficient
to establish that continuity. Validate retained names against the selected backend's
identifier and collision rules. An invalid retained name produces a diagnostic or
an explicitly approved naming change, not a silently substituted name.

Save the returned mapping into the candidate generated-GARNS snapshot, linked to
the exact target, input mapping revision and generated artifact digests. Future
builds can feed it back as the retained-name input. A lowering result records what
was generated, not evidence that those objects were successfully deployed; actual
application state remains a separate record. This return contract is proposed
design only and does not implement lowering or change the accepted backend API.

Prioritize relation/table/collection continuity. The same mechanism can later
cover fields and other generated objects without making all column-naming design
decisions a prerequisite for the first relation-mapping slice.

Match a new resolved object to its prior persistent ID first. Reuse the selected
deployment manifest's physical name for a continued role unless an explicit
physical-rename decision is supplied. A source rename alone does not rename a
database object. For a genuinely new object/role, assign a backend-valid name once
and persist it. A readable label plus stable suffix is one possible initial
allocator, not an identity mechanism or permission to recompute old names.

Compiler checks should reject duplicate IDs, inconsistent continuity mappings,
physical namespace collisions and unexplained attempts to repurpose a retained
ID. Removed versus renamed objects may yield suggestions based on source origin,
names, shape and template context; ambiguous similarity must not silently choose
continuity. A genuinely new object can look identical to a removed one.

Manual mappings are first-class expected inputs. A simple relation continuation
maps one old relation ID to one new selected relation and retains its physical
name unless explicitly renamed. Reject duplicate/conflicting claims, nonexistent
baseline IDs and attempts to merge two distinct old owners through a simple rename.
Splits and merges need an explicit richer mapping/transformation and are outside
simple continuity; do not infer them from similar shapes. A mapping records intended
identity, not proof of data compatibility or permission to apply a migration.

Example: rename a GARNS field from fullName to displayName while explicitly
retaining its field ID. Its physical column remains full_name. Renaming that
column to display_name is a separate physical change. Removing fullName and adding
a same-shaped unrelated field must not silently reuse the old ID or stored data.

## Navigate both ways

Generate comments where the target format permits them and a sidecar mapping
where it does not. Map generated object/statement IDs and output ranges to logical
IDs, project-relative source spans, selected instance paths and bound arguments.
The reverse index maps a logical/source object to all generated objects for it.
Avoid machine-absolute paths. Keep provenance/formatting differences distinct from
semantic/physical changes so moving a source file does not imply a database rename.

## Limits and next design questions

An expanded text snapshot improves human comparison but cannot infer intention
where two histories have the same shape. Explicit continuity supplies that missing
information. This proposal does not yet settle ledger encoding, annotation syntax,
branch-merge rules, physical-name length/quoting algorithms or migration transforms.
Those need scoped design and tests before implementation.

Reference: [existing migration architecture](../../docs/MigrationArchitecture.md)
already separates semantic snapshots, physical manifests, compatibility and
applied-state evidence. This proposal makes the identity/naming discussion more
concrete without claiming that architecture is implemented.
