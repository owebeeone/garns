# Native library entry — STATE-AXIS REVIEW

**Review object:** GARNS `079e9a17a666429ca9b0f77edc03878cbcb8fc6c..8f9fb347272478706e981ca66e507a94df8fc637`; controlling `dev-docs/Resolver-Application-Phase3.md`, started/incomplete phase-three checkpoint, 3 November 2026.  
**Baseline:** Workspace `6a448df802ac7426bf9ea483e6f82f3f1994921a`; GARNS `8f9fb347272478706e981ca66e507a94df8fc637`; reference-only Taut `5b5280ec472e891b34b10029647c6cb0fb90a40a`. Sources read from the working tree after HEAD verification, alongside the committed range diff. All three HEADs matched again at review end.  
**Date:** 2026-11-03  
**Axis:** State — ownership, failure retention, publication atomicity, transport admission and recovery legality. Independent, adversarial, read-only. The other axis runs in parallel; nothing here relies on it. Filed verbatim by the lane owner.

**Verdict: NO-GO** — one P2 finding blocks. I pre-commit to GO on a revision that resolves P2-1 as specified.

---

## 0. Evidence base

Read:

- Root `AGENTS.md`, `AGENTS_GWZ.md`, member `AGENTS.md`, the complete assigned State prompt and `/Users/owebeeone/.claude/skills/review-loop/SKILL.md`.
- The complete checkpoint diff and controlling `Resolver-Application-Phase3.md`, especially “Authority and boundary” and “First checkpoint.”
- `RustResolver-CausalContract.md`, including its hard-failure, sibling-validation and retained-execution requirements; `Resolver-Scheduler-Phase2.md` and its historical verdict/status distinction.
- `garns/resolved_graph/native.py`, exported entry points and relevant declaration contracts in `api.py`.
- Native `resolved_graph/roots.rs`; `build.rs:1–235,275–825`; `import.rs:1–470`; ownership/state views in `mod.rs`; relevant serialization and JSON-profile sections.
- Core collection, declaration ordering and file-identity implementation.
- Both new library-entry test files; existing native graph tests and the `defaults` source/JSON fixtures.

Executed the expressly allowed command:

```text
PYTHONPATH=/Volumes/projects/limbo/garns-wz-resolver-unification/garns /tmp/garns-graph-bindings-venv/bin/python -m unittest discover -s tests -p test_native_library_entry.py -v
```

Result: **5 tests passed**, including the subprocess that rejects Python semantic frontend imports.

Read historical execution logs showing 4 native library-entry tests, 18 existing Rust graph tests and 13 existing Python native graph tests passing. Those are supplied evidence, not independently rerun results. `git diff --check` passed. Status showed only the two authorized untracked reviewer prompts. No project files were modified, builds run or peer reports accessed.

## Problem, requirement provenance, and scope

The operator authorized starting the final consumer migration after committing/pushing existing work, while retaining the Taut pin. The concrete problem is that production consumers still depend on Python semantic resolution, and the existing native source API requires caller-selected roots.

This checkpoint is a bounded preparatory API: Rust discovers authored library roots from its linked Core and retains unused semantic failures. GARNS graph adapters, native publication/bindings, synthetic tests and evidence are authorized components. Taut, grammar/parser behavior and dependency manifests remain reference-only; none changed in this range.

The existing selected-root route and rebuilt-extension tests demonstrate a viable supported foundation. Discovery reuses it through a shared construction function rather than introducing another semantic resolver. No dependency or infrastructure prerequisite was added. Keeping the explicit-root API intact is a supported localized approach.

The production switch, world/build publication and application reporting remain explicitly unfinished; they are not findings here. P2-1 concerns the claimed narrow transport admission implemented now, not deferred application coverage. No additional scope authorization is needed for its correction.

## 1. Findings

### [P2-1] Module-root admission checks contextual state that import always discards

**Location:** `native/resolver/src/resolved_graph/import.rs:230–234,356–359`.

**Violated invariant:** The checkpoint permits imported module library roots only as plain base declarations without contextual roles. An applied module instance must not become an authored plain module root merely because import omitted its internal role.

The importer constructs every node’s context using:

```rust
Context {
    arguments,
    bindings,
    ..Context::default()
}
```

Consequently every imported node has an empty `context.role`. The newly added `nodes[id].context.role.is_empty()` admission condition is therefore always true, including for contextual module applications with populated arguments and bindings.

**Credible reproduction, established by source tracing:** Load the existing `native/resolver/tests/data/templates/defaults.resolved.garns.json`. Its node `n-30aec9adbfb227fd` is the applied `Pair` module targeted by `Test.formal_default`; it has two arguments and retained bindings. Append this root to its existing roots:

```json
{
  "role": "library",
  "selector": ["Pair"],
  "state": "complete",
  "source": "s-39523462b0476d6a",
  "node": {"ref": "n-30aec9adbfb227fd"},
  "diagnostics": [],
  "generic_dependencies": []
}
```

Keep all other content unchanged. The existing fixture already satisfies linkage/category validation. The appended root passes the JSON-profile checks, its selector equals the node path, its view imports as `View::Base`, and its role defaults to empty. Import therefore publishes it as a complete library root. Before this change, its `Kind::Module` failed root admission.

This counterexample was not executed because the review command whitelist permits only the named test suite.

**Impact:** The widened importer accepts a contextual instance as a plain authored library root, exceeding its documented fail-closed coverage and disagreeing with native discovery’s rejection of generic module roots.

**Required correction:** Validate root eligibility using information actually retained or verifiably represented by the transport. At minimum reject module roots with nonempty arguments or bindings. Remove reliance on the defaulted role as evidence of plainness; explicitly address any contextual forms that the current transport cannot distinguish without changing the schema.

**Closure test:** Add the fixture mutation above and require `E_GRAPH_FORMAT`. Also reject module roots carrying bindings without arguments. Preserve the positive discovered plain-module round trip and all existing contextual alias-target goldens.

## 2. Invariant analysis

- **Private construction and atomic publication hold:** Core linking, inventory and builder work finish before an immutable `Arc<Data>` is returned. Errors cannot expose an intermediate graph.
- **Failure retention holds in exercised cases:** The unused private bad alias remains a failed root with `E_NAME`, alongside healthy siblings. Aggregate state derives from root outcomes rather than an independent success flag.
- **Ownership holds:** Published roots and declaration handles own `Arc<Data>`; copied origins and node data do not borrow parser documents or the session. Observation does not retain or restart semantic execution.
- **Inventory ownership/order holds:** Discovery walks `Core::declared()`, excludes package entities and derives selectors through module owners. Fields remain validated by records. The new inventory does not add a parser or semantic resolver.
- **Unsupported coverage fails closed on the source path:** Empty programs, generic modules and unsupported application roots raise explicit errors. Native feature absence raises explicit unavailability. There is no Python failure retry.
- **Explicit selection remains separate:** Empty explicit requests retain their error, and only auto-discovery enables direct module publication.
- **Durability/crash ordering:** This slice introduces no persistent writes or mutable published state. Filesystem transaction, restart and lock-order concerns therefore do not arise from its implementation. Transport admission is the material state boundary and contains P2-1.

## 3. Risks and next action

The allowed execution covered the new entry suite, not arbitrary adversarial mutations or a fresh full matrix. Existing graph/golden results were assessed through source and supplied logs. Full phase-three application behavior remains outside this checkpoint’s claim.

Next action: correct P2-1 within the existing GARNS importer/test boundary, then have this reviewer verify the original counterexample and positive round trips on the revised pinned tuple.
