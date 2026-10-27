# SchemaIdentityAndSnapshots — CONSISTENCY-AXIS REVIEW

**Review object:** `dev-docs/SchemaIdentityAndSnapshots.md`, discussion proposal dated 28 October 2026, at GARNS commit `4f0630b20a12689ac8b881ad017c6b7572ed150a`.

**Baseline:** GARNS `4f0630b20a12689ac8b881ad017c6b7572ed150a`; workspace `103a412c7d988a68f0f1af1deb74cbbc186ad38e`. The design and controlling documents were read through `git show` at these revisions.

**Date:** 28 October 2026.

**Axis:** Internal consistency, controlling-document agreement, supersession, requirement provenance, and proposed user-facing shape. Independent, adversarial, read-only. Nothing here relies on the other axis. Filed verbatim by the lane owner.

**Verdict: GO** — no P0, P1, P2, or P3 findings established. This verdict covers the discussion design only; it does not approve implementation, freeze syntax, or amend the backend/IR contracts.

---

## 0. Evidence base

The following were read:

- The canonical generated Consistency prompt.
- `/Users/owebeeone/.claude/skills/review-loop/SKILL.md` and its canonical prompt/report reference.
- Workspace `AGENTS.md`, `AGENTS_GWZ.md`, and member `AGENTS.md`.
- At GARNS commit `4f0630b20a12689ac8b881ad017c6b7572ed150a`:
  - `dev-docs/SchemaIdentityAndSnapshots-DRAFT.md`, complete.
  - `dev-docs/SchemaIdentityAndSnapshots.md`, lines 1–452.
  - `dev-docs/BackendPluginInterface.md`, complete.
  - `dev-docs/BackendSchemaIRSlice.md`, complete.
- At workspace commit `103a412c7d988a68f0f1af1deb74cbbc186ad38e`:
  - `docs/MigrationArchitecture.md`, complete, including artifact separation, planning, recovery, coexistence, reversibility, and validation.
- A targeted `rg` inspection of README, backend documents, backend sources, and grammar for existing migration and persistent-identity claims. This was contextual evidence only; the verdict concerns the committed design.

At both review start and review end:

```text
git rev-parse HEAD
4f0630b20a12689ac8b881ad017c6b7572ed150a

git -C .. rev-parse HEAD
103a412c7d988a68f0f1af1deb74cbbc186ad38e
```

The tuple remained unchanged. No files were written, no Git state was mutated, and no builds, tests, or network commands were run.

## Problem, requirement provenance, and scope

The controlling DRAFT records the operator’s requested outcome: persistent relation continuity, lowerer-returned physical mappings, readable generated snapshots, source navigation, reviewed continuity repairs, one build/deploy target, scoped mapping selection, database state guards, and an initial migration design covering null transitions, bootstrap, additive resources, and declared initial data.

The concrete problem is that source paths, equal shapes, revision labels, and successful compilation do not establish persistent object identity or what was deployed. Recomputing names after a rename or template change can sever continuity. Supplying the wrong mapping can produce a plausible candidate against the wrong baseline. A mapping hash alone also cannot distinguish every schema change.

The proposed mechanisms address those problems within the authorized design boundary:

- Persistent IDs and explicit continuity distinguish renames from unrelated replacements.
- Independently pinned lineage and predecessor digests detect accidental mapping substitution.
- Returned physical manifests preserve actual backend naming decisions.
- Separate revision and physical fingerprints distinguish release transitions from physical changes.
- Scoped database markers and coordinated publication guard activation against the wrong applied state.
- Recorded initialization progress or rollback semantics address interrupted bootstrap and additive seeding.

No dependency or infrastructure change is made a prerequisite for accepting this document. The design expressly permits embedded snapshot metadata rather than requiring a separate ledger, does not require a complete revision chain, and permits offline analysis without deployment readiness. These are localized alternatives to broader infrastructure.

Editable scope is GARNS design documentation and review evidence. Compiler/backend implementation, dependencies, current schemas, the unrelated frontend edit, and existing backend/IR contracts remain reference-only. The proposal repeatedly identifies future behavior as proposed rather than implemented. I found no concrete unauthorized expansion or missing necessity evidence that blocks this discussion-design deliverable.

No optional external shortcoming is promoted to a current blocker.

## 1. Findings

None established.

## 2. Invariant analysis

### Identity and physical names remain distinct

I attacked the design with a source rename, an unrelated same-shaped replacement, two independent template creations with identical arguments, and a specialization change.

The rules survive these cases:

- Paths are locators rather than identity proof, lines 70–75.
- Mapping repair resolves actual target bindings and checks one-to-one ownership, lines 163–169.
- Definition/member continuity and owned-instance slot continuity remain separate, lines 361–366.
- Retaining identity does not prove compatibility, lines 368–373.
- A continued role retains its selected physical name unless an explicit physical rename is supplied, lines 406–411.
- Simple continuity cannot merge distinct owners or silently infer splits and merges, lines 419–425.

These rules agree with the IR slice’s nominal selected-owner identities. The IR slice, lines 16–17, explicitly defers persistent cross-version identity; this proposal adds a future continuity mechanism without claiming that the existing IR already supplies one.

### Wrong or broken mappings cannot become fresh allocations silently

For an existing lineage, substitute another mapping file, retain a familiar revision label, or break an endpoint by adding a required template argument.

The design requires:

- Positioned repair diagnostics rather than silently dropping the mapping, lines 140–169.
- Explicit accounting for continued, new, and removed relations, lines 171–178.
- An independently selected expected predecessor lineage and digest, lines 324–335.
- Errors for missing mapping, wrong lineage, unexpected predecessor, modified pinned contents, and conflicting continuation claims, lines 337–343.

The mapping file cannot authenticate its own expected predecessor. Simultaneous deliberate modification of both mapping and pinned authority is correctly identified as requiring normal review/access controls rather than being prevented by hashing.

### Revision changes are not physical changes

The transition classification is coherent:

| Candidate versus applied state | Required treatment |
| --- | --- |
| Same active revision and verified physical state | No-op |
| Different revision, demonstrably equal physical contract | Explicit coordinated null migration |
| New supported resources preserving existing contracts | Validated additive migration |
| Changed existing contract outside supported operations | Unsupported-transition refusal |

Lines 249–272 distinguish release revision from physical fingerprint and explicitly supersede treating every physically unchanged candidate as a no-op. Lines 306–313 put initialization specifications in release/plan identity while keeping their one-time actions distinct from the ongoing physical fingerprint.

A new hash alone cannot establish physical equality, and unchanged names cannot establish unchanged schema. This closes the counterexamples of changing a field contract while retaining all names or changing only release metadata.

### Bootstrap and additive initialization are recoverable obligations

For first installation, the design requires explicit uninitialized binding state and verification that managed objects do not unexpectedly exist, lines 281–287. Missing metadata alone cannot authorize adoption or initialization, lines 199–205.

For an additive table:

- Existing managed contracts and names must remain unchanged.
- References and dependent objects require validation.
- Existing-table changes and population derived from existing application data remain outside the initial slice, lines 289–295.

For interrupted seeding, lines 306–313 require recorded progress or rollback semantics, prohibit overwriting later user edits to manufacture successful recovery, and withhold publication until initialization succeeds. The design does not claim a backend-independent atomic DDL boundary: lines 199–206 preserve explicit failed/in-progress recovery where a transaction is unavailable.

These obligations agree with the migration architecture’s distinction between submitted, committed, verified, and published work. They are discussion-level requirements, not evidence that a runner already satisfies them.

### Supersession does not leave competing effective scopes

The document preserves historical progression but identifies the operative revisions:

- Unified target ownership explicitly revises the earlier build/deploy split, lines 104–112.
- Null migration explicitly supersedes the physically-unchanged-means-no-op interpretation, lines 267–272.
- Bootstrap and additive resources explicitly supersede the null-only boundary, lines 274–279.
- Lines 315–318 enumerate the resulting initial scope.

The surviving general-migration deferral therefore does not prohibit the expressly admitted additive slice. Explicit removal accounting also does not authorize removal execution.

### Existing backend and migration contracts remain controlling

The backend interface separates schema-only generation from executable-operation readiness and requires operation-plan admission. This proposal does not replace that gate: its database marker is an applied-state precondition, not a claim that matching hashes prove all runtime readiness.

The physical-manifest return is expressly proposed rather than presented as an implemented amendment, lines 395–400. Backend-specific representations and auxiliary lowering roles remain possible, lines 379–386.

The linked migration architecture’s separation of semantic snapshots, physical manifests, compatibility, and applied-state evidence is preserved. Its broader online, multi-store, and transformation proposals do not become mandatory prerequisites for this bounded discussion design.

### Surface walkthrough

The proposed design was read before its controlling technical documents. No executable command family or frozen option set is claimed, so I did not invent a CLI or require unavailable help output.

The first-use walkthrough is coherent:

1. Select one concrete target with explicit mapping and baseline inputs.
2. Bootstrap an explicitly uninitialized binding after checking namespace suitability.
3. Reuse the active revision as a verified no-op.
4. Advance a physically unchanged release through a null migration.
5. Add a validated new resource and initialize it once.
6. Refuse an invalid old mapping until its concrete endpoints and continuity decisions are repaired.

Analyze, build, and deploy are actions on the same selection, lines 106–112; they cannot silently choose different mapping revisions. Missing mappings do not acquire an implicit bootstrap default. No implicit rollback or uninstall is promised: destructive changes and general inverse migrations are outside the admitted slice, consistent with the migration architecture’s treatment of post-commit reversal as a separate plan.

## 3. Risks and next action

Encoding, digest canonicalization, scoped name resolution, backend recovery protocols, and executable syntax remain unresolved implementation work. The design acknowledges these limits; this review supplies no runtime or database evidence.

The next action is for the lane owner to merge the independent verdicts for this exact tuple. A combined acceptance should state that it accepts the discussion design only.
