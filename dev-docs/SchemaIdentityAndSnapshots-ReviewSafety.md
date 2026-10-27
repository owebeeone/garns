# SchemaIdentityAndSnapshots — SAFETY-AXIS REVIEW

**Review object:** `dev-docs/SchemaIdentityAndSnapshots.md`, discussion proposal dated 28 October 2026, at GARNS commit `4f0630b20a12689ac8b881ad017c6b7572ed150a`.

**Baseline:** GARNS `4f0630b20a12689ac8b881ad017c6b7572ed150a`; workspace `103a412c7d988a68f0f1af1deb74cbbc186ad38e`. Reviewed committed documents using `git show`, not working-tree copies.

**Date:** 28 October 2026.

**Axis:** Safety — degraded paths, mapping substitution, migration coordination, partial initialization, recovery and unintended scope expansion. Independent, adversarial, read-only. The other axis runs in parallel; nothing here relies on it. Filed verbatim by the lane owner.

**Verdict: GO** — no P0, P1, P2 or P3 findings. This accepts the discussion design only; it does not certify implementation, executable syntax or backend recovery behavior.

---

## 0. Evidence base

Read:

- Canonical `SchemaIdentityAndSnapshots-PromptSafety.md`.
- `/Users/owebeeone/.claude/skills/review-loop/SKILL.md` and its canonical prompt/report template.
- Workspace `AGENTS.md` and `AGENTS_GWZ.md`.
- Committed `dev-docs/SchemaIdentityAndSnapshots-DRAFT.md`, including operator requirements, authorized boundaries and review gate.
- Committed `dev-docs/SchemaIdentityAndSnapshots.md`, lines 1–452:
  - Snapshot and deployment-baseline separation, lines 14–51.
  - Continuity decisions and repair, lines 53–178.
  - Database-state preconditions and coordination, lines 180–247.
  - Revision-only transitions, lines 249–272.
  - Bootstrap, additive resources and initial data, lines 274–318.
  - Persistent lineage and identity, lines 320–373.
  - Returned physical mappings and retained names, lines 375–430.
  - Provenance and deferred questions, lines 432–452.
- Committed `dev-docs/BackendPluginInterface.md`, particularly admission, schema-only versus executable artifacts, live-binding verification and artifact identity.
- Committed `dev-docs/BackendSchemaIRSlice.md`, particularly nominal identity, completeness, presence and initialization.
- Workspace `docs/MigrationArchitecture.md` at the recorded workspace SHA, particularly applied-state evidence, immutable plans, recovery, publication and maintenance migration routes.

At both review start and end:

```text
git rev-parse HEAD
4f0630b20a12689ac8b881ad017c6b7572ed150a

git -C .. rev-parse HEAD
103a412c7d988a68f0f1af1deb74cbbc186ad38e
```

The tuple remained unchanged. No files were modified, no tests or builds were run, and no git mutation was performed. The other reviewer's report was not inspected.

## Problem, requirement provenance, and scope

The requested outcome is persistent relation continuity across expansion and schema changes, inspectable generated snapshots containing physical mappings, one build/deploy selection, explicitly selected mapping revisions, and guarded database transitions. The DRAFT records the subsequent operator expansion from null transitions to bootstrap, additive resources and declared initial data.

The concrete failure modes addressed are identifiable: losing a previous physical name during a source rename; treating similar shape as continuity; selecting a candidate snapshot as though it were deployed; accepting the wrong mapping file; updating a database hash despite an unsupported physical change; and publishing success after partial initialization.

The proposed mechanisms address those failures within the authorized design boundary. Baseline pins, independent lineage expectations, explicit continuity decisions, returned physical manifests and database markers each guard a distinct ambiguity. None requires changing dependencies or infrastructure as a prerequisite for accepting this discussion design.

Localized alternatives remain available. Embedded generated metadata can replace a separate identity ledger; a complete historical chain is not mandatory; initial execution can use strict version matching and a bounded maintenance route; offline analysis can proceed without database connectivity. These choices avoid turning broader infrastructure or rolling-upgrade support into prerequisites.

Editable scope for this gate is GARNS design documentation and review evidence. Compiler/backend code, external dependencies, current schemas and the unrelated `garns/frontend/module_policies.py` edit remain reference-only. The proposal repeatedly distinguishes intended future behavior from implemented or accepted backend contracts. I found no concrete unauthorized expansion or unsupported prerequisite blocking this deliverable.

## 2. Invariant analysis

### Mapping continuity cannot silently become fresh allocation

I traced disappearance of a mapping endpoint after a template gains an argument. Lines 140–178 require a positioned error, resolution through the target's actual bindings, validation of ownership and one-to-one claims, and complete accounting of selected and prior stored relations. Silently dropping the entry or allocating a replacement name cannot yield deployment-eligible output.

I also traced substitution of a plausible mapping file from another lineage. Lines 324–351 require an independently pinned expected predecessor, content checks and explicit handling of an intentional switch. A mapping cannot establish its own expected history merely by asserting it. The document correctly limits this protection: changing the independent pin as well requires ordinary review/access controls; hashes do not establish intent.

### Identity retention does not authorize incompatible data use

Lines 361–373 distinguish definition/member identity from owned-instance identity. Identical template arguments cannot merge independent creates. Changed bindings or specializations still require compatibility analysis even when continuity is retained.

Lines 419–425 reject conflicting claims and simple-rename merges. The proposal therefore does not permit same-shaped replacement, aliasing or retained IDs alone to establish data compatibility.

### Revision-only migration cannot disguise a physical change

I traced a candidate with a new revision digest and unchanged physical fingerprint, then one with changed physical state. Lines 258–265 permit the former only after checking the expected prior revision and fingerprint under coordination. They reject the latter, including when equality cannot be established.

This is distinct from both an identical-state no-op and bootstrap. Lines 267–279 explicitly supersede the earlier boundaries as the requested scope evolves. The later additive section does not grant arbitrary schema alteration.

### Compilation and marker equality are not deployment proof

Lines 49–51, 189–214 and 395–400 distinguish generated artifacts, applied-state assertions and actual database verification. A returned name manifest does not establish successful deployment. A marker does not establish authenticity, semantic correctness or freedom from manual drift.

This preserves the referenced migration architecture's separation between intended state and applied-state evidence.

### Concurrent migration and application use cannot authorize half-applied state

I traced two migration attempts checking the same predecessor, and an existing application process remaining live during an incompatible transition. Lines 192–197 require exclusive migration coordination for the predecessor check and application, plus draining or fencing of existing incompatible sessions. Checking before acquiring coordination is explicitly insufficient.

Lines 199–205 require transactional publication where supported, otherwise explicit in-progress/failed state and recovery information. The old marker must not authorize ordinary operation against a half-changed database. Strict matching in lines 216–219 prevents implicit mixed-version compatibility.

### Bootstrap and additive creation do not authorize adoption or transformation

A missing marker in an existing database does not establish an empty installation: lines 203–205 and 281–287 require explicit bootstrap and verification of managed-object absence. Unrelated objects may coexist but cannot be silently adopted or overwritten.

For additive transitions, lines 289–295 preserve existing managed contracts and names, restrict the slice to new owned resources and supported dependencies, and require capability/constraint validation for references to existing resources. A new name alone is not sufficient admission. Existing-table changes and population derived from existing application data remain outside this slice.

### Initial data remains a recoverable one-time action

I traced interruption after some seeds succeed but before publication, retry after a lost acknowledgement, and a subsequent user edit. Lines 297–313 require stable seed keys, validation of concrete values and dependencies, recorded progress or rollback semantics, and preservation of successful initialization without overwriting subsequent edits.

The initialization specification participates in release/plan identity while remaining distinct from the ongoing physical fingerprint. Publishing the active marker requires both creation and initialization to succeed. Startup is not a license to reapply desired seed contents.

### Snapshot provenance does not require deployment-secret disclosure

Lines 302–303 explicitly separate reproducible seed declarations from environment-supplied inputs and prohibit embedding deployment secrets in snapshots. Lines 434–439 use project-relative provenance rather than machine-absolute paths. No concrete disclosure path required by this design was established.

## 3. Risks and next action

Recovery journals, fencing implementation, digest encoding, seed-expression admission and actual backend atomicity remain future implementation obligations. This review establishes that the discussion text requires safe outcomes; it does not prove those mechanisms exist or work. Backend-specific crash, retry and live-session tests will be necessary when that implementation is scoped.

No separate external defect was established during this review.

The next action is to file this report verbatim and merge it with the independent Consistency verdict for the same tuple. Acceptance, if both axes report GO, should remain explicitly limited to this discussion design.
