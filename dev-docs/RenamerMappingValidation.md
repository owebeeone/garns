# Renamer mapping validation and proposal generation

Implemented 28 October 2026. This extends the earlier parser milestone; its
syntax remains unchanged. The operator authorized validation and proposal output,
with broken-path and separate-template-instance regressions, and no push.

## Scope

Editable components are GARNS's semantic frontend, naming support, analyzer CLI,
synthetic tests and documentation. Database adapters, the migration executor,
external dependencies and the pre-existing module policy edit remain unchanged.
This increment does not generate physical schemas, apply migrations, adopt files,
or verify a live database. No dependency changes are required.

## Use

A concrete deployment selects an exported renamer using the ordinary import:

```garns
deployment mainDeployment {
    create Application<Text> as application
    world application
    store main = backend("postgresql", "18")
    import "names.garns" as Mapping select {Names}
}
```

The initial names.garns can be only:

```garns
export renamer Names {
    proposal "names.proposed.garns"
}
```

Run read-only validation or explicitly write the proposed artifact:

```sh
python -m garns analyze main.garns --json
python -m garns analyze main.garns --json --write-renamer-proposals
```

The JSON `renamer_proposals` records include proposed GARNS text, exact selected
reference IDs and their bound environments, entries, destination, backend/version,
`naming_valid`, and `writable`. Normal analysis never writes a file. The explicit
flag writes review proposals even when mapping reconciliation is incomplete;
those diagnostics still make the command exit 1. This is useful output, not a
successful deployment. Semantic graph failures or invalid naming contracts block
writing. The ordinary coverage diagnostics remain independent of naming.

Output paths are relative to the defining renamer file. The writer creates new
files only: it refuses every existing destination, input path, symlink, hardlink
or duplicate destination. It publishes a complete temporary file with an atomic
create-if-absent operation. Repeated generation requires a fresh proposal filename
or deliberately removing the previous proposal. The writer never replaces an
accepted map. Multiple outputs are preflighted before publication; a later I/O
failure can leave an earlier complete output, but never a partial published file.

## What is validated

A renamer requires exactly one store and a registered naming contract. The initial
contracts are `garns.postgresql`, `garns.sqlite` and `garns.mongodb`, mapping format
1. PostgreSQL/SQLite expose `relation.table_name` and `field.column_name`; MongoDB
exposes `relation.collection_name` and `field.document_name`. These are separate
closed vocabularies owned by the naming contract. Unknown roles, wrong node kinds,
wrong target/backend/lowerer, unsupported format versions, empty anchors, malformed
baseline mode/pin combinations and invalid names are errors.

The graph inventory contains owned resources in the deployment's selected worlds
and selected components, including inherited members and only the chosen template
specialization. Unselected definitions, sources and derived views do not allocate
physical names here. Fields are addressed through their relation, including
resource-owned fields and synthetic identity keys. Separate creations remain
distinct even with identical type arguments. Aliases of one selection share one
object; assigning a role through two aliases is a duplicate, not two allocations.
Inspecting mappings does not count as a query, mutation or type usage.

Full mapping paths must match a concrete object in that inventory. Each current
object needs one mapping for its required role. Object anchors cannot be assigned
to distinct objects. Table names collide within the declared namespace; field
names collide within their owning relation. PostgreSQL names are case-sensitive
quoted identifiers and must fit 63 UTF-8 bytes without truncation. SQLite compares
ASCII case-insensitively and reserves sqlite_ table names. The initial MongoDB
naming contract rejects dollar signs, dotted field names and system. collection
names. None of these contracts substitutes for complete physical lowering.

## Broken paths and proposals

Valid existing entries retain their paths, anchors and physical names. A broken
old path produces a positioned `E_RENAMER_PATH` diagnostic and remains in the
proposal as `unresolved`, preserving its anchor and physical name. Newly found
objects get separate `unmapped` entries with suggested names and provisional
anchors. Existing unmapped entries with missing values also receive suggestions,
while staying unmapped until review. Broken relation mappings still reserve their physical names, so a new
proposal cannot silently reuse a name whose ownership is unresolved.

No similarity matching repairs paths. A person must decide whether a new path
continues an old object or introduces a new one. Editing the old entry's path and
retaining its anchor/name expresses the former; accepting a new allocation
expresses the latter. Remaining old entries must be reconciled; this increment
has no retirement or physical-rename operation. `proposed` files are never silently
treated as accepted, and incomplete entries remain errors even inside a file
marked accepted. The proposal writer performs no adoption.

Bootstrap proposal bindings distinguish source targets and backend selectors;
new anchors derive deterministically from that binding and full concrete path.
Existing accepted anchors are retained rather than recalculated after source
edits. Compiler reference IDs are diagnostic identities, not persistent database
identities. Manual continuity edits are explicit decisions, not proof that the
physical transition is supported.

## Evidence boundaries and remaining integration

`naming_valid` means the accepted file covers the selected naming graph without
naming errors. It does not mean database readiness. Reports explicitly retain
`baseline_verified=false` and `lowering_verified=false`. Baseline digests are
validated for shape/mode and carried forward, but are not authenticated against a
previous release or a live database marker. The proposed `model` digest identifies
`garns.selected-naming-graph.v1`, not a complete schema IR or a physical-schema
fingerprint. Source spans and concrete binding evidence are present in the
selected-reference graph; its diagnostic IDs can change with source locations.

Inherited storage which the semantic frontend cannot address under its visibility
rules is diagnosed instead of silently omitted. Those schemas need an accessible
stable path (or a future explicit lowerer-owned role) before they can produce a
complete map. This does not block the worked examples or instance-isolation tests.

The next physical lowerer must supply additional generated roles (indexes,
constraints, join tables, flattened fields), the actual namespace/binding,
version-specific admission and physical-name verification. It must connect the
existing migration baseline/marker gates before any database changes. This
increment deliberately exposes those missing proofs rather than claiming that
well-formed predecessor hash strings establish continuity.

## Regression evidence

Synthetic tests cover broken paths retained beside new proposals, independent
instances with different and identical arguments, aliases, reused record shapes,
selected specializations, synthetic keys, backend mismatch, invalid properties,
name collisions, baseline shape, proposed-state rejection, unchanged coverage,
read-only default, explicit CLI writes and no-clobber filesystem behavior.
Commands:

```sh
PYTHONDONTWRITEBYTECODE=1 python tools/run_tests.py unit -v
PYTHONDONTWRITEBYTECODE=1 PYTHONPATH=.:tests python -m unittest test_renamer_mapping -q
```

The final focused mapping run passed 29 tests in 2.675 seconds. A broader run
passed 418 database-free tests in 152.874 seconds before the last naming refinements;
the final full-suite result is recorded below. The CLI regression invokes the real
import loader, proves ordinary analysis does not write, writes a proposal explicitly,
and verifies a second write fails without changing either file. Static AST and
whitespace checks passed. No database integration suites were needed: adapter and
migration implementation files were unchanged.

Final current-code validation: **421 database-free tests passed in 152.973 seconds**,
including all 29 mapping regressions and the real-loader CLI output regression.
`git diff --check` passed. No commit or push was performed for this increment.
