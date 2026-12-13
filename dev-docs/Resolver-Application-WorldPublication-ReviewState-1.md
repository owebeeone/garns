# Resolver Application World Publication — STATE-AXIS REVIEW — REMEDIATION 1

**Review object:** GARNS remediation `617a6ca8c89648754aaf50439af8d10de2e15d80..c340bfc7f0d11026401b8ac0f0e48559b99a5f5d`; controlling document `dev-docs/Resolver-Application-WorldPublication.md`, status implementation in progress and awaiting reviewer closure.

**Baseline:** Workspace root `6741a452e7f134ee99be25e22f536c82004bb70a`; GARNS `c340bfc7f0d11026401b8ac0f0e48559b99a5f5d`; Taut `5b5280ec472e891b34b10029647c6cb0fb90a40a`. Committed sources were inspected with `git show HEAD:<path>` and the exact remediation diff. The tuple matched at review start and end; GARNS working-tree status was clean.

**Date:** 2026-11-03

**Axis:** State semantics, immutable publication, import ownership/binding consistency, failure recovery and regression of retained graph behavior. Independent, adversarial, read-only. The other axis runs in parallel; nothing here relies on its current re-review. Filed verbatim by the lane owner.

**Verdict: GO** — State P2-1 is closed. Zero open P0, P1 or P2 findings were established in this re-review. This accepts the bounded preparatory publication checkpoint on this axis, not production consumer migration or phase-three completion.

---

## 0. Evidence base

Retained the original State review context and reviewed these legitimate prior-round inputs:

- `dev-docs/Resolver-Application-WorldPublication-ReviewState.md`.
- `dev-docs/Resolver-Application-WorldPublication-ReviewCode.md`.
- `dev-docs/Resolver-Application-WorldPublication-RemPlan-1.md`.
- Updated `dev-docs/Resolver-Application-WorldPublication.md`.

Authority remains the original operator directive, `Resolver-Application-Phase3.md`, constructor acceptance scope in `Resolver-Application-Components.md`, applicable root/member instructions and the review-loop skill read during the initial review.

Inspected the complete remediation diff and these corrected ranges:

- `native/resolver/src/application.rs:179–318`: explicit consumer-clause classification, scheduler resolution of owned creations, selected-world membership validation and positioned unsupported diagnostics.
- `native/resolver/src/resolved_graph/import.rs:300–315`: world-inventory owner index.
- `native/resolver/src/resolved_graph/import.rs:329–350`: resource row ownership and binding validation.
- `native/resolver/src/resolved_graph/import.rs:409–448`: record-owned field binding comparison and record-valued field ownership validation.
- `native/resolver/src/resolved_graph/import.rs:799–823`: component ownership and binding comparison helpers.
- Added Rust and Python regression coverage in `native/resolver/tests/application_graph.rs` and `tests/test_native_application_graph.py`.

Independently ran the authorized focused gates:

| Check | Result |
| --- | --- |
| Rust application graph integration suite | 12 passed |
| Rust existing graph integration suite | 18 passed |
| Rust library-entry integration suite | 5 passed |
| Rust `--lib application::tests` | 4 passed |
| Python application graph suite | 19 passed |
| Python existing native graph suite | 13 passed |
| Python native library-entry suite | 7 passed |

All commands exited successfully: **78 focused tests passed**, comprising 39 Rust and 39 Python tests. These are focused checks, not a full resolver matrix.

Independently reran both exact original State counterexamples through the corrected installed bindings. Also tested additional owner/field binding inequality, valid binding identities before and after JSON import, retained field lifetime after garbage collection, and healthy import after rejected corruptions.

No files were modified. No current re-review output from the other reviewer was read.

## Problem, requirement provenance, and scope

The operator requires native application semantics and publication sufficient to move Python check/analyze/graph consumers onto the Rust scheduler while retaining supported behavior. The current object remains an additive preparatory entry: production consumers are unchanged, complete application reports remain unfinished, and no full-language acceptance is claimed.

The concrete State defect was narrower: imported fields could omit or substitute their owning record’s captured bindings while the graph was accepted as complete. The correction compares the transported field and record binding tables before graph publication. That directly addresses the observed failure without semantic re-resolution or dependency changes.

The merged correction also addresses the prior Code findings through explicit consumer coverage checks and import-time component ownership validation. Those changes remain within the authorized GARNS application/publication and validation boundary. The inventory index reconstructs the already supported owned closure; it does not add shared or external record semantics.

The changed file inventory contains GARNS resolver code, synthetic tests and review/evidence documents. It contains no Taut implementation/generated-output changes, grammar/parser behavior changes, dependency-manifest changes or production-consumer changes.

No dependency or infrastructure prerequisite is asserted. The existing scheduler and transport route remains demonstrably feasible through rebuilt-extension probes and passing focused gates. Local validation is sufficient; broader schema or dependency work is unnecessary.

Unsupported coverage rejection remains a preparatory bound, not a waiver of unfinished phase-three outcomes. No optional external shortcoming is being promoted to a blocker.

## 1. Prior-finding closure

| Prior finding | Verification on corrected tuple | Disposition |
| --- | --- | --- |
| State P2-1: imported field bindings contradict owning record | Both original corruptions now raise `E_GRAPH_FORMAT: field bindings disagree with their owning record`. Rust and real-extension Python regressions pass; valid owner/field formal and actual identities remain equal. | **Closed** |
| Code P2-1: selected consumer declarations silently skipped | Read the bounded correction and prior counterexamples. Passing Rust/Python tests exercise invalid records, aliases and unused creations in build/deployment bodies, defining-file positioning and retained normal selection. | No State objection; originating Code-axis closure remains that reviewer’s responsibility. |
| Code P2-2: imported cross-component record links admitted | Read the world-owner index and link checks. Passing regressions cover cross-world and sibling-component links, including distinct worlds with identical paths/bindings, plus valid nested/recursive links. | No State objection; originating Code-axis closure remains that reviewer’s responsibility. |

### State P2-1 original counterexample verification

The original minimal source was unchanged:

```garns
world App[type T] {record Row {id:T}}
create App[Text] as app
build mainBuild {world app}
```

After resolving and parsing its JSON, the original mutation was repeated:

```python
field = next(
    node for node in document["nodes"].values()
    if node.get("view") == "field"
)
field["bindings"] = field["arguments"]
from_graph_json(json.dumps(document))
```

Previously this returned a complete graph with `Row T=Text` but no field bindings. On the corrected tuple it raises:

```text
E_GRAPH_FORMAT: field bindings disagree with their owning record
```

The stronger original source was also unchanged:

```garns
world App[type T] {record Row {id:T}}
build Build {create App[Text] as app world app}
deployment Deploy {create App[Integer] as app world app}
create Build as mainBuild
create Deploy as mainDeployment
```

Replacing the `mainBuild` field’s binding-sequence reference with the `mainDeployment` field’s reference now raises the same `E_GRAPH_FORMAT` error. It no longer exposes `Row T=Text`, field `T=Integer`, declared type `Text` as a complete graph.

Additional probes confirmed that unequal owner/field tables are rejected when a field has bindings absent from its owner or lacks its owner’s bindings.

For unmodified live and imported graphs, both separately created worlds retained:

- Equal owner/field formal identities.
- Equal owner/field actual identities.
- The expected distinct `Text` and `Integer` declared types.

A retained field remained valid with unchanged identity after dropping the graph handle and collecting Python garbage. A healthy import after the rejected corruptions returned `complete`.

The new Rust `imported_owned_bindings_and_record_links_must_be_coherent` and Python `test_import_rejects_foreign_or_missing_owned_context` tests encode both original corruptions. They pass alongside the required application, existing graph and library-entry gates.

## 2. Changed-range and invariant analysis

**Binding consistency:** The importer now compares the full owned field binding table against its record’s table. Length equality rejects missing or extra bindings, and formal-to-actual lookup rejects substitutions. Existing duplicate-formal rejection occurs earlier. This closes the demonstrated mismatch without depending on sequence ordering or requiring evaluation of authored source.

**Ownership validation:** The owner index uses world node identity independently of logical path and binding equality. The subsequent component-prefix check distinguishes sibling created components inside one world. The passing equal-path/equal-binding tests show that separate worlds are not merged merely because their displayed names and captures match. Record-valued field and resource-row links outside the admitted owned component fail before publication.

**Consumer coverage:** The changed selector no longer silently continues over arbitrary declarations. Supported creation dependencies resolve through the existing scheduler and must select published worlds; unsupported clauses return positioned errors. Closed build selectors are distinguished from reference-bearing configuration. This is bounded coverage enforcement, not an additional evaluator or successful whole-application report.

**Publication and recovery:** Validation remains before immutable graph publication. Rejected corruptions produced errors, and later valid imports completed. No partial graph was returned. The correction introduces no filesystem writer, durable multi-write transition, lock protocol or mutable shared arena.

**Identity, recursion and compatibility:** Existing and application suites continue to verify distinct component-owned records/fields, shared scalar types, resource field identity, nested and recursive type links, retained handles, stable graph goldens and existing library-root behavior. No transport/API shape changed. External IDs remain opaque.

**Scope and conditional boundaries:** The remediation modifies two resolver source files and focused tests/documents. It adds no conditional compilation section or new mutation boundary. No source/interface/dependency expansion was found.

**Architectural-root classification:** No new architectural root cause was identified. The remediation is a bounded validation and coverage correction within the existing scheduler, publisher and transport architecture. The two-remediation cap is not triggered by this re-review.

## 3. Risks and next action

Import validation establishes consistency of the supported transported ownership edges; it does not prove that arbitrary imported type choices reproduce authored source semantics. The remediation plan states that distinction explicitly. Shared/external record ownership and the other documented unsupported forms remain unfinished coverage, not newly accepted semantics.

The focused evidence does not establish complete native application checking, full reports or readiness to replace production consumers.

The next action is to merge the independent re-verdicts. If the Code axis also reports GO on this exact tuple, record acceptance of this preparatory checkpoint and continue the remaining authorized phase-three work.
