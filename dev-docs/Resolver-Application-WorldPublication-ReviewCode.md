# Native application world publication — CODE-AXIS REVIEW

**Review object:** GARNS `e1ba7df941ee2eeabaa77f0a97844c72a9a116ab..617a6ca8c89648754aaf50439af8d10de2e15d80`; controlling DRAFT `dev-docs/Resolver-Application-WorldPublication.md`, status “implementation in progress; not reviewed or complete,” at the reviewed SHA.

**Baseline:** Workspace root `2c17f798518a4c9fb006a500563d13c42c879c86`; GARNS `617a6ca8c89648754aaf50439af8d10de2e15d80`; Taut `5b5280ec472e891b34b10029647c6cb0fb90a40a`. Sources were read from the clean GARNS checkout and compared through `git diff e1ba7df..HEAD`. The exact tuple was verified at review start and end and did not move.

**Date:** 2026-11-03

**Axis:** Code: architecture, interfaces, call graphs, and compatibility reality, including the cold public-surface check. Independent, adversarial, read-only. The other axis runs in parallel; nothing here relies on it. Filed verbatim by the lane owner.

**Verdict: NO-GO** — two P2 findings block. I pre-commit to GO on a revision that resolves P2-1 and P2-2 as specified, preserves the existing passing behavior, and introduces no new blocking defect.

---

## 0. Evidence base

Read before implementation details:

- `garns/resolved_graph/native.py`, lines 1–126.
- `garns/resolved_graph/api.py`, lines 1–320.
- `garns/resolved_graph/__init__.py`, lines 1–26.

Read authority and scope:

- Workspace `AGENTS.md`, `AGENTS_GWZ.md`, member `AGENTS.md`.
- `/Users/owebeeone/.claude/skills/review-loop/SKILL.md`.
- The complete generated Code review prompt.
- `Resolver-Application-Phase3.md`, including authority, supported route, work order, accepted library checkpoint, and constructor progress.
- `Resolver-Application-WorldPublication.md`, complete.
- `Resolver-Application-Components.md`, including constructor contract, coverage bounds, remediation, and acceptance.

Read implementation and tests:

- `native/resolver/src/application.rs`, lines 1–417.
- `native/resolver/src/resolved_graph/build/application.rs`, lines 1–580.
- Changes to graph construction, immutable views, import validation, JSON projection, and transport writing in `build.rs`, `mod.rs`, `import.rs`, `json_profile.rs`, and `text.rs`.
- PyO3 graph changes in `native/parser/src/resolved_graph.rs`.
- Changes to component snapshot retention, scheduled application entry, and creation-path inspection in the templates implementation.
- `native/resolver/tests/application_graph.rs`.
- `tests/test_native_application_graph.py`.
- Relevant grammar declarations as reference-only evidence.
- Existing Python adapter and graph call sites as reference-only evidence.

Executed successfully:

- `cargo test --manifest-path native/Cargo.toml -p garns_resolver --test application_graph --test resolved_graph --test library_entry`: **33 passed**.
- `cargo test --manifest-path native/Cargo.toml -p garns_resolver application::tests`: **4 selected tests passed**, command exited successfully; other tests were filtered out.
- Rebuilt-binding Python application tests: **14 passed**.
- Existing Python native graph tests: **13 passed**.
- Python native library-entry tests: **7 passed**.

Ran stdout-only inline Python probes through the supplied installed bindings for:

- Unsupported members in selected consumer bodies.
- Cross-component resource-row and field-type references on JSON import.
- Nested-world and nested-consumer creations.
- Scalar resource rows.
- Existing supported live/imported world behavior.

No files were edited. GARNS remained clean at the final tuple verification. No current report from the other reviewer was accessed.

## Problem, requirement provenance, and scope

The operator’s requested outcome is to move Python check/analyze/graph consumers onto the Rust scheduler while preserving existing language behavior and consumer contracts. The observed gap is that production consumers still use Python semantic resolution; the previously accepted constructor does not publish application worlds or complete application reports.

This checkpoint is explicitly preparatory. It adds native target selection, selected-world publication, resource and record views, transport admission, and Python/PyO3 adapters. It does not claim production cutover or complete language checking. Those bounds are legitimate, but the controlling authority also requires unsupported content to fail explicitly: incomplete coverage cannot silently become a successful graph.

The changed components fall within the authorized GARNS native application/publication, graph-adapter, synthetic-test, and evidence boundary. The changes under `native/parser` concern bindings, not grammar or parser behavior. The reviewed diff contains no dependency-manifest or Taut implementation changes. No external infrastructure prerequisite or unauthorized dependency expansion was identified.

The existing supported route is demonstrated feasible by the rebuilt bindings and passing source-to-graph tests. Both findings have localized remedies within that route. Neither requires Taut, grammar, dependency, or production-consumer changes. Explicit coverage rejection is sufficient where full implementation remains unfinished.

No optional external shortcoming is being treated as a prerequisite or current-deliverable blocker.

## 1. Findings

### [P2-1] Selected consumer bodies silently discard unsupported declarations

**Location:** `native/resolver/src/application.rs:179–239`, particularly the unconditional `continue` at lines 180–189; `native/resolver/src/resolved_graph/build/application.rs:20–22`.

**Violated invariant:** Unsupported authored content in selected application bodies must fail explicitly. A preparatory entry may reject incomplete coverage; it must not silently accept that content and return a complete graph.

The target selector inspects only `build_property` or `deployment_property` clauses beginning with `world`. Every other body node is skipped. The publisher then consumes only `selected.worlds`; it never validates the selected consumer’s remaining body.

**Reproduction:** Using the reviewed rebuilt bindings:

```python
from garns.resolved_graph import resolve_application_sources

source = """
world App {}
create App as app
build mainBuild {
    world app
    record Row {id:Missing}
}
"""
graph = resolve_application_sources({"main.garns": source}, "main.garns")
print(graph.state, graph.worlds()[0].declarations())
```

Observed:

```text
complete ()
```

Replacing the record with either of these also returns `state == "complete"`:

```garns
alias x=Missing
```

```garns
create Missing as unused
```

Thus the issue is not merely a missing record-type diagnostic. The entire unsupported declaration is unobserved. This behavior differs from selected-world bodies, where corresponding unsupported members are deliberately rejected.

**Impact:** A caller can add invalid or unsupported declarations to a selected application target and receive the same successful graph as if they were absent. The checkpoint’s explicit coverage boundary becomes unreliable. The fact that this API is not a complete application-success report does not authorize silent body omission.

**Required correction:** Validate coverage of the selected build/deployment body before publishing its worlds. Explicitly classify admitted selection/configuration clauses and supported creation dependencies. Reject other authored members with a positioned unsupported-coverage error until their checking/publication path exists. Do not require full application reporting to close this defect.

**Closure/regression test:** Add Rust and rebuilt-binding tests for the three counterexamples above. Each must either report the native semantic failure through an implemented checking path or fail explicitly as unsupported; none may return a complete graph. Include a deployment counterpart and retain successful ordinary world selection and consumer-owned world creation.

### [P2-2] Import admits cross-component record links despite the ownership coverage boundary

**Location:** `native/resolver/src/resolved_graph/import.rs:309–327` and `374–378`; the relevant resource parsing at lines 146–185 checks row-field agreement but not component ownership.

**Violated invariant:** Supported resource rows and record-valued field references retain component ownership. The controlling DRAFT explicitly identifies external row ownership as unsupported. Import must not admit such links merely because the referenced node has a supported category.

The source publisher checks same-scope row ownership and same-component record-valued field references. The importer checks only the referenced type category and, for resources, agreement between the transported resource field sequence and the referenced row’s field sequence. A foreign component’s row satisfies those checks.

**Reproduction:**

1. Resolve this supported synthetic application:

```garns
world App[type T] {
    record Row {id:T}
    resource Rows of Row {identity(id) supplied}
}
build B[type T] {create App[T] as app world app}
deployment D[type T] {create App[T] as app world app}
create B[Text] as mainBuild
create D[Integer] as mainDeployment
```

2. Parse `graph.to_json()`.
3. Locate the resource whose path begins `["mainBuild", "app"]`.
4. Change its `details.row_type` to reference the record at `["mainDeployment", "app", "Row"]`.
5. Set its `details.fields` to that foreign row’s existing field-sequence reference.
6. Import using `from_graph_json`.

Observed import succeeds and returns:

```text
state: complete
resource path: ('mainBuild', 'app', 'Rows')
row path: ('mainDeployment', 'app', 'Row')
field scalar: Integer
resource binding: Text
```

A separate probe changed the `mainBuild` record field’s `declared_type` to the `mainDeployment` record. That also imported successfully, exposing the foreign component’s record through the field link.

**Impact:** A malformed or unsupported transport document can publish a resource with one component’s bindings and another component’s row/fields. Category checks preserve neither the admitted ownership boundary nor consistency with the source publisher. Lookup then exposes the foreign links as ordinary supported graph data.

**Required correction:** Validate owned record links after linking all declarations. For this checkpoint, reject resource rows and record-valued field references outside the supported owning component context. Apply a consistent rule to live publication and import, accounting for transported paths and binding context. Broader external-row support is unnecessary and is not authorized by this finding.

**Closure/regression test:** Add malformed-import tests for both counterexamples. Import must fail with `E_GRAPH_FORMAT`. Retain valid same-component nested and recursive records, shared scalar types, distinct rows in separately created components, and existing graph goldens.

## 2. Invariant analysis

**Cold public surface:** The additive name `resolve_application_sources` fits the existing source-entry family. Its `max_depth=128` default is stated in the signature. Missing native capability produces explicit unavailability. The docstring warns that this is preparatory and has no Python fallback. No CLI or asymmetric lifecycle operation was added. The significant surface defect is the discrepancy between explicit unsupported-coverage expectations and P2-1.

**Scheduler boundary:** Target and world references use `resolve_scheduled`; zero-written-argument consumer application uses `apply_scheduled`. Publication observes retained component definitions and immutable graph links. Existing route-audit checks remain at completion. The subprocess test that blocks Python frontend imports passed.

**Identity and ownership on supported live graphs:** Shared authored worlds are deduplicated; separate consumer creations retain distinct worlds. Owned record and field identities differ across components while scalar types remain shared. Row/resource fields share identity. Same-component nested and recursive records survived live lookup and JSON round trips. These attacks did not refute the supported producer path.

**Unsupported world forms:** The checked selected-world body gates reject unsupported members rather than fabricating empty callable or constraint inventories. Nested worlds and nested consumer creation probes failed explicitly with native diagnostics. That protection is incomplete for selected consumer bodies, as P2-1 demonstrates.

**Transport and compatibility:** Existing library and explicit-root tests and goldens passed. The application golden is stable across import and subprocess execution. Root selectors and roles, resource field inventories, identity paths, and unsupported field categories have focused rejection tests. The new record-link admission lacks the ownership validation described in P2-2.

**Bounds and conditional compilation:** New component traversal has configured-depth and 1000-reference checks. Record publication has a configured depth bound and interns placeholders for recursive links. The new test-only conditional section encloses a module. No individual conditional import or orphaned conditional attribute was identified in the reviewed changes. No full platform compilation matrix was attempted.

## 3. Risks and next action

The passing tests establish the declared synthetic slice, not complete application checking, reporting, or production migration. Those unfinished outcomes remain phase-three work and are not additional findings against this preparatory checkpoint.

The next action is one bounded remediation patch for P2-1 and P2-2, with the stated regression tests, followed by originating-axis verification on a newly settled tuple.
