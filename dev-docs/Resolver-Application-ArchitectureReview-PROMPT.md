# Prompt: consolidated architectural review of the current phase-three tree

Perform one critical architectural review of the current GARNS source tree following the latest resolved-graph JSON redesign.

## Deliverable and write boundary

Write the complete, standalone Markdown review to:

`/Volumes/projects/limbo/garns-wz-resolver-unification/garns/dev-docs/Resolver-Application-ArchitectureReview.md`

That report is the only repository file you may create or modify. Do not implement fixes, alter source/design documents, regenerate goldens, commit, push, or delegate to other agents. Do not overwrite an existing report; preserve it and use a numbered sibling if necessary. Your final chat response should only identify the report file and briefly state the verdict. The report itself must be in the file, not solely in chat.

This request authorizes investigation and findings, not another redesign or implementation.

## Workspace and review object

Workspace: `/Volumes/projects/limbo/garns-wz-resolver-unification`

GARNS repository: `/Volumes/projects/limbo/garns-wz-resolver-unification/garns`

Read the workspace `AGENTS.md` and `AGENTS_GWZ.md`, then the member `AGENTS.md`.

Review the **actual saved working tree**, including modified tracked files and untracked implementation/test files. Most phase-three implementation is uncommitted. Reviewing HEAD or `git diff` alone will miss substantial code.

Record HEAD, branch, working-tree status and the files actually inspected. The last accepted source checkpoint before this implementation is `c340bfc7f0d11026401b8ac0f0e48559b99a5f5d`. Use that baseline to establish the scope of changes, not as an assumption that all older behavior is correct. Implementation workers have stopped with edits preserved. Some final saves are untested.

## Purpose

Determine whether this implementation follows a coherent architecture and can be completed safely, or whether substantive structural repair or redesign is necessary. Do not assume soundness because design reviews passed, or infer architectural failure from code churn alone. Establish conclusions from code, contracts and concrete counterexamples.

The intended outcome is:

- Python check, analyze and graph consumers obtain semantics from the Rust scheduler.
- The complete supported resolved graph is published through GARNS-owned Taut definitions and generated Rust/Python records.
- Identity, sharing, bindings, ownership, diagnostics, pending results and source observations survive JSON round trips.
- Production has no Python semantic fallback.
- Existing supported schema programs remain correct.

## Starting documents

Read selectively under `/Volumes/projects/limbo/garns-wz-resolver-unification/garns/dev-docs/`:

- `Resolver-Application-Phase3.md`
- `Resolver-Application-NamespaceReferenceTransport-DRAFT.md`
- `Resolver-Application-NamespaceReferenceTransport-OperatorDecision.md`
- `Resolver-Application-NamespaceReferenceTransport-ReviewVerdict.md`
- `RustResolver-ImplementationPlan-DRAFT.md`
- `Resolver-Scheduler-Phase2-ReviewVerdict.md`

Prior GO verdicts concern document designs or earlier checkpoints. They do not establish acceptance of the working implementation. Follow additional historical references only where necessary to verify a specific claim.

## Current decisions and boundaries

There is **one supported current graph format, version 2**. The operator rejected dual compatibility paths. Old readers, writers, downgrade routes and parallel v1 golden corpora are to be removed. All 22 existing graph JSON goldens require migration while retaining their semantic assertions.

Taut is the installed `taut-proto==0.11.1` release in `/Volumes/projects/limbo/garns-wz-resolver-unification/garns/.venv`. The local Taut source checkout was detached. Taut implementation, parser/grammar behavior and unrelated dependencies are reference-only. The existing `serde_json` `arbitrary_precision` feature was explicitly authorized to preserve exact large JSON integers.

Production Python check/analyze/graph consumers have **not switched**. The installed native wheel predates current source changes. Do not judge current source correctness using that stale wheel.

## Architectural questions

### 1. Responsibilities and semantic authority

Trace the actual data flow: CST → declaration core → scheduler/semantic services → retained checked facts → graph publisher → Taut records/JSON → importer → Rust/PyO3/Python views.

Identify which component owns each semantic decision. Are report generation and graph publication consuming authoritative results, or independently resolving, rebinding, inferring or rechecking meaning? Distinguish necessary native producer hooks from duplicated semantic machinery and report-driven domain models.

### 2. Identity, context and ownership

Examine canonical task/result sharing versus caller-specific access and diagnostics; canonical declarations versus use-specific occurrence records; `semantic_reference`, `referent` and `role_owner`; physical ownership versus namespace membership and semantic relationships; actual binder environments/defaults/forwarding/nested argument origins; and stable IDs independent of allocation order, coordinates and traversal history.

Check for guessed context, first-match selection, fabricated bindings, incompatible reuse of fields, growing context copies, and cycles in provenance links. Determine whether the original scheduler architecture and performance invariants remain intact.

### 3. Representation completeness

Examine Source/View relations, governed targets and rowless keys; Surface projections and negative lookup outcomes; complete versus pending namespaces; definition/creation/selected-body/shared-provider distinctions; authored versus computed builtin bindings; IdentityRole's role owner versus its identity-carrier target; and raw literal observations versus normalized typed constants.

Can the schema express these distinctions without incompatible field meanings? Can import validate its promised relationships without rerunning resolution or trusting arbitrary identity claims?

### 4. Implementation integrity

Check unused-record validation, ownership/inventory/domain closure, partial publication, error recovery, unsupported/pending/failed distinctions, legitimate sharing and recursive links, lifetimes across Session/owned graph/Python views, and fidelity of public API classes and observations.

Assess changes to the resolver itself, beyond serialization. The old Python implementation is evidence, not an unquestionable oracle: intentional corrections need contract evidence, rather than silent parity changes.

## Known incomplete areas to verify

These are handoff observations, not substitutes for investigation:

- Occurrence publication still contains placeholder behavior for nonempty arguments/bindings.
- ConceptApplication publication and scalar actual declaration views are incomplete.
- IdentityRole graph encoding and authored/computed builtin binding receipts remain unresolved.
- Pending/Surface handling has an importer/producer disagreement.
- Some final context and Surface integration saves are untested.
- Goldens migrated: 0/22.
- No fresh-wheel schema acceptance or production cutover has occurred.

## Last reported evidence

These results belong to intermediate snapshots; verify relevance rather than treating them as fresh validation:

- Graph units: 41 passed.
- Rust codec: 10 passed; Python codec/CBOR: 9 passed.
- Checked source views: 13 passed, 7 failed.
- Native components: 40 passed; composition: 15 passed.
- Original-bound growth: 10 passed in 13.38 seconds.
- Resources: 54 passed; five focused native fact tests passed.
- Callables: 30 passed; Concepts: 6 passed; source events: 7 passed.
- Native provenance proofs: 4 passed.

A new provenance self edge caused two growth tests to hang. It was fixed and the original gate subsequently passed. Assess the underlying provenance invariant, not merely the passing test result.

Prefer static inspection. If essential, run bounded focused checks, recording exactly what ran and its duration. Do not launch broad test matrices, install dependencies, modify expected outcomes or regenerate snapshots. Keep temporary check artifacts outside the repository. Separate recorded claims from independently reproduced evidence.

## Required report contents

1. **Executive judgement:** coherent architecture with unfinished implementation; coherent direction requiring bounded structural repairs; architectural redesign required; or insufficient evidence. Explain basis and confidence.
2. **Actual architecture map:** concise component responsibilities and data flow.
3. **Ranked findings:** exact file/line references, violated requirement or invariant, concrete failure path/counterexample, impact, smallest credible correction, and closure test/proof. Distinguish architectural defects, implementation bugs, explicit unfinished scaffolding and unproven risks. Preferences are not defects.
4. **Preservation/disposition table:** KEEP / REPAIR / REVERT / REDESIGN / UNPROVEN. Recommend only; execute none.
5. **Minimum acceptance evidence:** what is required before production cutover, and whether another redesign is actually necessary.
6. **Limitations and execution record:** files inspected, checks and durations, evidence not verified. State configured model/reasoning only if runtime metadata exposes it; otherwise mark unverified.

The operator is concerned about fragility, repeated redesign and quota use. Be critical, concrete and economical. Do not invent a problem to justify a rewrite, and do not soften a real problem because substantial work has already been invested.
