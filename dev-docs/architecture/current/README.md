# Captured resolver-lane architecture and development evidence

Captured 3 November 2026. This is the next-phase account of the existing GARNS
resolver/application transition, **not an implementation change or completion verdict**.
The [first-phase capture practice](../README.md) and its reviewed sources are unchanged.

Historical implementation evidence resolves against the resolver-unification lane,
not the root workspace. The phase-one capture remains local. The manifest and each
source artifact name the appropriate evidence root; original content hashes remain
unchanged. These observations are not claims about the greenfield implementation.

## Read selectively

Start with the subject relevant to the decision. Do not load every file into an LLM
context by default. Each new text file is at most 150 lines; authoring files peak at 108.
Numbered files continue one subject when its retained source passage needs more space.
The assembly files contain references, not duplicated subject data.

| Question | Start here |
| --- | --- |
| What outcome and boundary govern this work? | [purpose](capture/purpose/outcomes.gyld.py), [capture boundary](capture/purpose/boundaries.gyld.py) |
| What are the approved resolver quality requirements? | [R1](capture/requirements/quality_r1.gyld.py), sibling `quality_r2` through `quality_r8` files |
| What language/causal requirements remain in force? | `capture/requirements/language_*`, `causal_*`, pack diagnostics, exclusions and acceptance |
| What must the application expose? | [application requirements](capture/requirements/application.gyld.py), `api_coverage*`, `contracts/*` |
| Where is meaning decided? | [responsibilities](capture/architecture/responsibilities.gyld.py), [semantic distinctions](capture/meaning/distinctions.gyld.py) |
| Which decisions are adopted versus open? | [adopted](capture/decisions/adopted.gyld.py), [open](capture/decisions/open.gyld.py), `alternatives*`, [supersession](capture/decisions/supersession.gyld.py) |
| What does current source establish? | [production routing](capture/observations/production.gyld.py), publication/tooling observations, [goldens](capture/observations/goldens.gyld.py) |
| What did tests actually establish? | `capture/evidence/review_tests*`, [acceptance limits](capture/evidence/acceptance_limits.gyld.py) |
| What defects and work remain? | `capture/findings/review_f*`, `capture/delivery/*` |
| What did we discover retrospectively? | `capture/retrospective/lessons*`, `capture/risks/*` |
| What products and checks does the work serve? | `capture/products/*`, `capture/checks/*` |
| What did the capture-gap review change? | [review](REVIEW.md), `capture/findings/capture_review.gyld.py` |

[The root](capture/current.gyld.py) assembles the complete model through small inherited
slot sets. The [manifest](manifest.json) identifies module, annotation, source and
record-index shards. `metadata/records/` maps every named record to its subject file.
Use links/query inspection to follow relevant evidence; inverse relationships can be
queried without maintaining duplicate reverse assertions or cyclic module imports.

## Content and authority

- 480 authored records: outcomes, requirements, contracts, distinctions, decisions,
  alternatives, assumptions, observations, evidence, findings, work and retrospective
  lessons, plus source-qualified passage continuations and provenance.
- Full R1–R8 clauses, D1–D8/H1–H6 language passages, pack diagnostics/acceptance/exclusions,
  187 named causal ledger rows (the original 186 plus the dated added row), graph
  contract sections, API coverage rows and ranked review findings are retained.
- The 37 source artifacts remain at their existing paths. Content pins identify the
  exact saved documents/code inspected. Detailed causal cells and wider language/API
  references are linked, not independently re-adjudicated by this capture.
- The approved scheduler and one-format decisions supersede conflicting historical
  recursive-driver/fallback/compatibility passages. Saved draft headers, acceptance
  tuples and later dirty clarifications are not conflated.
- Source-backed requirements are obligations, not proof they are satisfied. Target
  architecture, observed source, review recommendations and owner rulings remain
  distinct record kinds/statuses. See `CoverageDeclaration` and `CaptureLimits`.

The corpus is bounded to the current resolver/application transition and its linked
language/public contracts. This is not a fresh audit of every GARNS feature, database
backend, old document or test. It does not claim every historical cell has been
reconciled with the current implementation. The detailed source remains inspectable.

Revision two adds explicit products, required checks and scoped evidence links; it
retains the comparison's boundary/demand/row trade-offs and the enum-context finding.
The [pre-edit revision](evidence/revisions/capture-r1.json) preserves all original
capture files in a verified archive. Seven capture findings were recorded; complete
requirement-to-test coverage remains unknown. The product/check vocabulary is local
authored data, not a new Gyld engine or an executable readiness policy.

## Important current distinctions

Fresh static inspection confirms that production check/analyze/graph entries still
route to Python semantics, and the nonempty occurrence-publication path is a stub.
All 22 existing graph JSON goldens still carry version 1. No snapshots were rewritten.

The nine Rust suite results are attributed to the independent architecture review's
execution and dirty snapshot. They are **not rerun or relabelled as current passes**.
Python acceptance on the current combined tree remains unverified. The accepted
phase-two zip repair has incremental evidence and no newly claimed wheel result.

Open decisions include use-view encoding, receipt retrieval, boundary outcomes,
Surface status and token-comparison admission. Their reviewer preferences are not
owner selections. IdentityRole publication has no invented dependency on the use-view
choice. A migration defect does not by itself reopen the one-format ruling.

D-32(a) already requires pending applications, symbolic inputs/bindings, origins and
dependent declarations. The review's suggestion to narrow pending-root coverage would
require an owner scope amendment. The capture makes that conflict visible rather than
silently accepting a weaker completion contract.

## Reproduce without changing anything

The declarations are inert data; do not import them as Python application modules.
The helper below only loads the pinned inputs and calls the existing Gyld authoring
API. It is a reproducibility check, not an early-warning or policy engine.

```sh
PYTHONPATH=/Volumes/projects/limbo/gyld-wz/gyld/src python3 -B verify_capture.py --negative
```

Run from this directory. Expected: 481 occurrences including root, 642 assertions,
identical repeated encoding, matching selected dirty-source inventory/document pins,
and rejection of corrupt indexes, stale annotations, unresolved evidence and wrong
product target types. Manifest counts are checked against the actual model. Nothing
is installed, generated, regenerated or written by this command.

[verification.json](verification.json) binds those checks to the capture inputs and
snapshot digest. `evidence/source-pins/` records 484 selected native/Python/tool/grammar,
manifest and golden files, including uncommitted/untracked source. A commit ID alone
is not the identity. Verification detects additions, deletions and content changes
within that declared selection, not arbitrary excluded material.

Source or capture changes intentionally invalidate the reproduction claim. Preserve
an assessed capture revision before revising it. Do not merely refresh pins to hide a
changed premise. Reassess or rerun the relevant evidence as appropriate. No independent
review of this model or semantic proof is implied by structural validation.

## What was not done

No production fixes, consumer switch, golden migration, broad test rerun, MCP server,
Gyld core change, new dependency, reviewer dispatch, commit, push or release. Proposed
work packages are a source-qualified remaining-work account, not new implementation
authority or a promised schedule. New normative choices still need their proper owner.
