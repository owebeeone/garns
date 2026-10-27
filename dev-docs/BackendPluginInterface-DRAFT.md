# Backend schema IR and plugin interface — review brief

Status: remediation round 1 prepared, 28 October 2026. Not accepted.

## Original authority

The user requested a backend directory inside GARNS, a shared plugin interface,
version-aware capability decisions and errors for unsupported requirements. They
then explicitly required PostgreSQL, MongoDB and SQLite to exercise the design
together, capability selectors rather than per-release matrices, GARNS test schemas,
and a logical database schema IR consumed by each backend. The latest instruction
is to review the IR design and plugin interface using the review loop.

This authorizes design review and bounded design revisions. It does not authorize
schema generation, database connections, frontend repair, dependency changes or
release operations. The existing Git standing rule still requires explicit
authorization for checkpoint commits. The user subsequently authorized the package
and bounded review-revision checkpoints without pushing; see the checkpoint ledger.

## Review object and boundaries

The controlling design is `dev-docs/BackendPluginInterface.md`, including its
logical-schema-IR section. This is a draft contract review, not an implementation
acceptance or production certification gate. The contract must give independent
backend implementers enough agreement to avoid inconsistent meanings. Its
readiness, limitations and unresolved decisions are reviewable; a design authored
by the implementer does not authorize extra prerequisites.

Editable outputs are this brief, the controlling design, and the filed review,
verdict and remediation documents under this member's `dev-docs/`. Backend code
and fixture tests are reference-only for this review; corrections to them need
an explicitly authorized implementation follow-up unless necessary to revise the
review package itself. Runtime architecture drafts are reference context, not
proof of implementation or newly mandatory requirements.

Reference implementation/evidence:

- `garns/backends/contract.py` and the three backend packages;
- `garns/backends/README.md`, `tests/test_backends.py`, `tests/backend_fixtures/`;
- `../docs/LoweredLibraryInterfaces.md`, especially C1/C2;
- `../docs/LoweredLibraryArchitecture.md` for architectural context;
- `dev-docs/BackendDiscoveryFindings.md` for the unrelated direct-insert coverage
  defect. It does not block a draft backend design review and is not repair scope.

The existing `garns/frontend/module_policies.py` working-tree edit is unrelated
and must not be included. The frontend, public application schemas, external
packages and all database services are reference-only.

## Process and review axes

Use `/Users/owebeeone/.claude/skills/review-loop/SKILL.md` and its canonical prompt
template. The GWZ-program-specific checkpoint/process documents named by that
skill are absent from this fresh workspace; repository AGENTS rules and this
brief bind the local process. Use GWZ for any authorized Git mutations.

Run exactly two peer-blind reviewers of the same committed revision:

- Consistency, including the API Surface mandate: schema meaning, interface
  completeness, compatibility with the stated architecture, original scope,
  version selectors, and whether the documented fixture claims match evidence.
- Safety: unsupported and unknown cases, configuration verification, admission
  versus executable readiness, semantic weakening, mixed-version behavior,
  lossless type/constraint/instance interpretation and artifact assumptions.

Both must check requirement provenance and scope. Reviewers are read-only, verify
the exact revision at start/end, and return complete reports. The owner files them
verbatim before merging verdicts. Any P0/P1/P2 blocks acceptance. At most two
reviewers per revision and two merged remediation rounds; apply the skill's stop
rule if a reviewer identifies a third new architectural root cause.

## Evidence and next gate

The initial capability implementation and instantiated fixture probes passed
`test_backends`, and the combined backend/reference/analysis run passed 42 tests.
These establish admission probes, not physical lowering or database execution.

Round 1's settled tuple and verbatim NO-GO reports are filed. The merged remediation
plan addresses both axes in one design patch. Its linked BackendSchemaIRSlice.md is
part of the revised design object. Because the shared input/evidence contract was
made explicit, a fresh replacement pair reviews the revised object, inheriting
the original counterexamples on each axis. This brief itself authorizes no Git
operation; the user's separate checkpoint authorization applies. No push, tag or
merge is authorized.
