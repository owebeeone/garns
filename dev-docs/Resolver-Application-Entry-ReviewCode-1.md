# Native library-root discovery remediation 1 — CODE-AXIS REVIEW

**Review object:** GARNS `130593ee78abc7be2283df0c1fc1e3f66ff4e9fc`, focused correction from `8f9fb347272478706e981ca66e507a94df8fc637`; controlling `dev-docs/Resolver-Application-Phase3.md`, first checkpoint and remediation 1, phase three still incomplete.

**Baseline:** Workspace `f7199827aca858591493f68b787ecb7d4c350d18`; GARNS `130593ee78abc7be2283df0c1fc1e3f66ff4e9fc`; reference-only Taut `5b5280ec472e891b34b10029647c6cb0fb90a40a`. Sources read from the clean working tree against the committed delta. All three HEADs matched at start and end.

**Date:** 2026-11-03

**Axis:** Code: originating-finding closure, publication/import compatibility, and preservation of the previously reviewed API surface. Independent, adversarial, read-only. The other axis runs in parallel; nothing here relies on its current report. Filed verbatim by the lane owner.

**Verdict: GO** — both original P2 findings are closed; no new findings. This accepts the bounded native library-entry checkpoint only.

---

## 0. Evidence base

Read the original Code report, `Resolver-Application-Entry-RemPlan-1.md`, the controlling phase-three document’s amendment, and the committed implementation/test delta.

The production correction consists of:

- `native/resolver/src/resolved_graph/build.rs:457–465`: nominal category validation before identity-cache reuse.
- `native/resolver/src/resolved_graph/import.rs:356–360`: module-root validation against transported arguments and bindings.
- Regression additions in `native/resolver/tests/library_entry.rs` and `tests/test_native_library_entry.py`.

Executed both authorized commands against the installed real extension:

```text
PYTHONPATH=/Volumes/projects/limbo/garns-wz-resolver-unification/garns /tmp/garns-graph-bindings-venv/bin/python -m unittest discover -s tests -p test_native_library_entry.py -v

PYTHONPATH=/Volumes/projects/limbo/garns-wz-resolver-unification/garns /tmp/garns-graph-bindings-venv/bin/python -m unittest discover -s tests -p test_resolved_graph_native.py -v
```

Results: **7 entry tests and 13 existing graph tests passed**.

Inspected supplied `/tmp/garns-phase3-rem1-{rust,python-entry,python-graph,wheel}.log` evidence. The Rust log records 5 library-entry and 18 existing graph tests passing; the wheel log records a CPython 3.14 build retaining `cp310-abi3`. These build/Rust results were not independently rerun.

No files were written, builds performed, or current-round peer reports consulted.

## Problem, requirement provenance, and scope

The original operator-authorized outcome remains migration of application consumers to Rust while preserving supported contracts. This checkpoint supplies native declaration discovery through the existing linked Core and scheduler; production command switching and complete application publication remain unfinished.

The remediation addresses two concrete failures in that claimed library surface: ineffective contextual-module root validation and cache-dependent acceptance of record aliases. Both changes remain within authorized GARNS publication/import validation and synthetic tests. They introduce no Taut, grammar, dependency, loader, or infrastructure prerequisite.

For record aliases, consistent explicit rejection is the localized remedy authorized by the existing coverage boundary. Expanding their representation was unnecessary and was not implemented. For module roots, validation now uses represented data rather than a defaulted internal field.

The plan explicitly acknowledges that the existing transport cannot distinguish contextual forms without any encoded distinction. It does not infer contextual status from opaque IDs or introduce a schema change. This satisfies the original finding’s requirement to address that representation limit.

## 1. Prior-finding closure

| Finding | Verification | Disposition |
|---|---|---|
| **P2-1 — Imported context defaults make the module-root restriction ineffective** | The real-extension test mutates the existing `defaults` fixture into the original applied `Pair` root and requires `E_GRAPH_FORMAT`. Its second subcase removes arguments while retaining bindings and also requires rejection. Both pass. Source inspection confirms validation reads both transported collections. Ordinary discovered module round-trip and existing contextual alias-target tests pass. | **Closed** |
| **P2-2 — Discovery can return complete record aliases whose JSON cannot be imported** | The real-extension test exercises both record-before-alias and alias-before-record programs, each including a healthy sibling. Both now raise `E_GRAPH_UNSUPPORTED`. Source inspection confirms the category gate precedes cache lookup, preventing a previously published record identity from bypassing coverage. The supplied native regression also passes. | **Closed** |

No new findings.

## 2. Invariant analysis

The correction preserves the previously reviewed architecture: one native construction path, Core-owned inventory, scheduler-owned resolution, immutable graph publication, and no Python semantic fallback. No public signature, default depth, binding registration, or lifecycle shape changed.

The importer retains authored selector/path equality checks. Its new arguments/bindings conditions apply specifically to module roots; they do not reject contextual module nodes retained as supported alias targets.

The nominal category check removes publication-order dependence without adding record-alias support. Supported scalar aliases and module applications retain their behavior, confirmed by the existing real-extension suite and fixed golden comparisons.

Positive discovery round-trips, shared type identity, unused private failure retention, explicit native unavailability, frontend-import isolation, handle lifetime, and graph-local identity all pass the permitted suites.

## 3. Risks and next action

The wire format still cannot establish distinctions it does not encode; the remediation records that limit instead of treating defaulted internal roles as evidence. Full native application publication, reports, production consumer switching, and Python-oracle isolation remain separate phase-three responsibilities.

The focused suites and inspected Rust evidence support closure of this bounded correction; no fresh full-resolver matrix is claimed.

Next action: merge the independent verdicts and record acceptance of this library-entry checkpoint at the verified tuple.
