# Resolver Application World Publication — STATE-AXIS REVIEW

**Review object:** GARNS `e1ba7df941ee2eeabaa77f0a97844c72a9a116ab..617a6ca8c89648754aaf50439af8d10de2e15d80`; controlling document `dev-docs/Resolver-Application-WorldPublication.md`, status implementation in progress, reviewed 2026-11-03.

**Baseline:** Workspace root `2c17f798518a4c9fb006a500563d13c42c879c86`; GARNS `617a6ca8c89648754aaf50439af8d10de2e15d80`; Taut `5b5280ec472e891b34b10029647c6cb0fb90a40a`. Source inspection used `git show HEAD:<path>` and the exact committed diff. The tuple matched at review start and end; GARNS working-tree status was clean.

**Date:** 2026-11-03

**Axis:** State semantics, immutable publication, import validation, identity retention, limits, cycles and failure recovery. Independent, adversarial, read-only. The other axis runs in parallel; nothing here relies on it. Filed verbatim by the lane owner.

**Verdict: NO-GO** — one P2 finding blocks. I pre-commit to GO on a revision that resolves P2-1 as specified, provided the focused regressions remain passing and the revision introduces no additional blocking defect.

---

## 0. Evidence base

Read the root/member `AGENTS.md`, root `AGENTS_GWZ.md`, the review-loop skill, and these controlling documents at the settled GARNS revision:

- `dev-docs/Resolver-Application-Phase3.md`: authority, supported route, work order and accepted earlier checkpoints.
- `dev-docs/Resolver-Application-WorldPublication.md`: publication bounds, retained binding contexts, resource/type links and review checkpoint.
- `dev-docs/Resolver-Application-Components.md`: constructor identity, effect boundaries, closedness and acceptance limits.

Inspected the committed change inventory and the relevant implementation:

- `native/resolver/src/application.rs`, complete.
- `native/resolver/src/resolved_graph/build/application.rs`, complete, particularly application publication at lines 7–72, component traversal at 75–201, resource publication at 204–354, owned record/field contexts at 365–490 and component context construction thereafter.
- `native/resolver/src/resolved_graph/import.rs`, complete, particularly binding import at 127–144, context construction at 287–298, linked validation at 300–393 and root/state validation at 414–565.
- `native/resolver/src/resolved_graph/mod.rs`, identity and ownership structures, binding-context traversal at 183–201, binding access at 356–371, world lookup and resource/type accessors.
- `native/resolver/src/resolved_graph/text.rs`, serialization, binding-sequence emission and contextual identity construction.
- `native/resolver/src/resolved_graph/json_profile.rs`, JSON category/profile conversion.
- Changed PyO3 publication/adapters and template snapshot/environment helpers.
- `tests/test_native_application_graph.py` and application Rust tests.
- Existing Python analysis closure logic and resource grammar as reference-only context.

Ran the authorized commands successfully:

| Check | Result |
| --- | --- |
| Rust `application_graph`, `resolved_graph`, `library_entry` integration suites | 10 + 18 + 5 passed |
| Rust `application::tests` | 4 passed; remaining tests filtered |
| Python `test_native_application_graph.py` | 14 passed |
| Python `test_resolved_graph_native.py` | 13 passed |
| Python `test_native_library_entry.py` | 7 passed |

These are 71 passing focused tests, not a full resolver matrix.

Ran stdout-only synthetic probes through the installed settled-source bindings:

- Binding removal and cross-component binding substitution: accepted incorrectly; P2-1.
- Dangling field type, resource-as-field-type, duplicate world path, duplicate inventory reference, missing owned field and invalid nested resource identity path: each rejected with `E_GRAPH_FORMAT`.
- Duplicate supplied document paths, including normalized `main.garns`/`./main.garns`: rejected.
- Recursive owned module creation: rejected with `E_INSTANCE_CYCLE`.
- Low depth bound: explicit limit error.
- Recursive record type: completed with reused identity.
- Retained field handle after dropping graph/world/record handles and collecting Python garbage: remained valid, with unchanged identity and declared type.
- Healthy resolution/import after failed requests: completed successfully.
- Nested world/build/deployment creations in a world: rejected by existing semantic restrictions; ordinary module creation round-tripped.

No files were edited. No current report from the other reviewer was accessed.

## Problem, requirement provenance, and scope

The operator’s requested outcome is to move Python check/analyze/graph consumers onto the Rust scheduler while preserving existing behavior and finishing the native publication/reporting required for that switch. The concrete gap addressed here is that selected native components did not yet supply the world/resource/type interfaces needed by those consumers.

The reviewed object is explicitly an additive preparatory entry. Production consumers remain Python, and this checkpoint does not claim whole-language checking or phase-three completion. That boundary is consistent across the controlling documents and implementation.

Authorized editable components are GARNS application selection/publication, existing native semantic services needed for that publication, PyO3/Python graph adapters, synthetic tests and evidence. The changed components fall within that boundary. Taut implementation/schema/compiler, parser/grammar behavior, dependency manifests and private downstream inputs remain reference-only.

No dependency or infrastructure change is presented as a prerequisite, and none appears in this diff. The existing route is concretely feasible: the rebuilt extension selects components through the existing scheduler and uses the existing generated transport records, with the focused suites passing. No broader dependency remedy is necessary for P2-1; a localized importer validation correction suffices.

Explicit unsupported publication errors are legitimate coverage bounds of this preparatory API. I have not treated unfinished reports, runtime constructs or the production switch as waived outcomes, nor reported their documented incompleteness as defects in this checkpoint. P2-1 instead concerns a malformed state accepted as a complete graph within the newly supported ownership/binding surface.

No optional external shortcoming was established as a blocker.

## 1. Findings

### [P2-1] Import accepts field bindings that contradict their owning record

**Location:** `native/resolver/src/resolved_graph/import.rs:127–144`, `287–298`, and `380–391`. The corresponding retained-owner contract is implemented in `build/application.rs:418–423` and `482–486`, consumed by `mod.rs:183–201`, and serialized through the shared binding sequence in `text.rs:127–138`.

**Violated invariant:** Supported owned fields inherit their record/component’s immutable binding context. The controlling publication document explicitly describes shared owned binding tables in memory and interned binding-sequence IDs in transport. Import checks field name/path ownership but does not check the binding context belonging to that ownership edge.

The importer independently copies every declaration’s transported bindings into a default `Context`, discarding owner traversal. Its field ownership validation checks category, name and path only. A field can therefore lose or replace its owner’s bindings while its already-resolved declared type remains unchanged.

**Minimal reproduction:** Run with the authorized installed bindings and repository on `PYTHONPATH`:

```python
import json
from garns.resolved_graph import (
    resolve_application_sources,
    from_graph_json,
)

source = (
    "world App[type T] {record Row {id:T}} "
    "create App[Text] as app "
    "build mainBuild {world app}"
)
document = json.loads(
    resolve_application_sources(
        {"main.garns": source}, "main.garns"
    ).to_json()
)
field = next(
    node for node in document["nodes"].values()
    if node.get("view") == "field"
)

# The field's arguments reference the existing empty sequence.
field["bindings"] = field["arguments"]

graph = from_graph_json(json.dumps(document))
row = graph.worlds()[0].find(("Row",))
print(graph.state)
print([(formal.name, actual.name) for formal, actual in row.bindings])
print(row.fields()[0].bindings)
print(row.fields()[0].declared_type.name)
```

Observed output:

```text
complete
[('T', 'Text')]
()
Text
```

A second `from_graph_json(graph.to_json())` also completes and retains the missing field bindings.

The stronger substitution probe used:

```text
world App[type T] {record Row {id:T}}
build Build {create App[Text] as app world app}
deployment Deploy {create App[Integer] as app world app}
create Build as mainBuild
create Deploy as mainDeployment
```

Replacing only the first field’s `bindings` reference with the second field’s valid binding-sequence reference produced a complete graph with:

```text
mainBuild/app:
  world T=Text
  Row T=Text
  Row.id T=Integer
  Row.id declared_type=Text
```

All reference targets and field paths remain valid; existing category and inventory checks do not detect the inconsistency.

**Impact:** Imported complete graphs expose contradictory binding information through supported read-only views. Missing capture state or another component’s capture state is accepted and survives serialization. This breaks the ownership/binding contract used to distinguish separately created component instances and makes the importer’s accepted-state grammar broader than the supported publisher’s coherent states.

This is a bounded correctness defect, not evidence of filesystem corruption or a production application cutover.

**Required correction:** Validate the binding context on supported owned record-to-field edges before publishing an imported graph. Missing, added or changed bindings must not produce a complete graph inconsistent with the owning record. Preserve or reconstruct the applicable shared context, or reject inconsistent transport with `E_GRAPH_FORMAT`. Do not require Taut/schema changes or semantic re-resolution.

**Closure/regression test:** Add Rust import and real-extension Python regressions using both original counterexamples:

1. Replace a bound field’s binding sequence with the empty sequence.
2. Replace it with the valid sequence from a separately created instance using a different actual type.

Both must reject before exposing a graph. Unmodified live/imported examples must retain equal owner/field binding identities and correct declared types, including recursive records, nested modules and resource row fields. Re-run the focused application, existing graph and library-entry suites.

## 2. Invariant analysis

**Publication boundary:** Construction keeps its mutable builder/session private and returns an immutable graph only after publication finishes. Application target errors prevent graph publication. The import path allocates identities and validates links before constructing the shared graph arena. The failed probes did not expose partially linked graph handles.

**Lifetime and identity:** Graph-local identities include owning graph identity. Retained declaration handles keep the immutable arena alive independently of the original Python graph handle. Existing and new tests establish distinct identities for separately created worlds/records/fields, shared scalar types and reuse of recursive record descriptors. My retained-handle probe held after garbage collection.

**Cycles and limits:** Component traversal uses a visited set, configured depth and the established per-world 1000-reference closure bound. Existing Python analysis confirms the closure bound is per world. Recursive owned creation failed explicitly; recursive record lookup reused published links without recursive evaluation. A deliberately insufficient depth bound failed explicitly, and subsequent healthy work succeeded. These attacks did not reveal a stuck shared session or leaked completion state.

**Transport categories and inventory:** Direct attacks on dangling references, wrong field-type categories, duplicate paths/references, missing owned fields and invalid resource identity paths failed closed. Root-role/selector corruption and resource field inventory corruption are also covered by passing focused tests. P2-1 is the remaining demonstrated gap: structural field ownership is checked without its retained binding context.

**Unsupported content:** Supported publication gates reject unsupported world members, resource constraints and unsupported selected record/field forms. The passing tests and inspected branches do not justify a whole-language success claim; the documents correctly avoid that claim.

**Durability and races:** This object introduces no deployment or filesystem writer. There is no new multi-write durable transition whose crash ordering needs validation. The relevant restart boundary is importing serialized graph state, and P2-1 concerns that boundary. Published arenas are immutable and shared by ownership; no additional mutable shared-state race was demonstrated.

**Existing behavior:** All named existing graph/library suites passed, including frozen golden behavior, stable transport, imported views, failed-root handling and absence of a Python semantic fallback.

## 3. Risks and next action

The focused evidence covers this preparatory surface only. Broader native application reporting, full language coverage and production consumer replacement remain required phase-three work under their existing authority; they are not accepted by this review.

The next action is one localized remediation for P2-1, with the two corruption regressions and focused gates, followed by originating State-axis closure verification against the revised settled tuple.
