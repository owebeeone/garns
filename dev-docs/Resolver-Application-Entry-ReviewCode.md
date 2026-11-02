# Native library-root discovery — CODE-AXIS REVIEW

**Review object:** GARNS `079e9a17a666429ca9b0f77edc03878cbcb8fc6c..8f9fb347272478706e981ca66e507a94df8fc637`; controlling document `dev-docs/Resolver-Application-Phase3.md`, first-checkpoint scope, status started.

**Baseline:** Workspace `6a448df802ac7426bf9ea483e6f82f3f1994921a`; GARNS `8f9fb347272478706e981ca66e507a94df8fc637`; reference-only Taut `5b5280ec472e891b34b10029647c6cb0fb90a40a`. Read working-tree sources against the committed diff; status showed only the two authorized untracked review prompts. All three HEADs matched at start and end.

**Date:** 2026-11-03

**Axis:** Code: interfaces, ownership, call graphs, compatibility, and the cold API Surface mandate. Independent, adversarial, read-only. The other axis runs in parallel; nothing here relies on it. Filed verbatim by the lane owner.

**Verdict: NO-GO** — two P2 findings block. I pre-commit to GO on a revision resolving P2-1 and P2-2 as specified, with focused regression evidence and no material expansion of the reviewed surface.

---

## 0. Evidence base

Read:

- Root/member instructions and `/Users/owebeeone/.claude/skills/review-loop/SKILL.md`.
- Public `garns/resolved_graph/api.py`, `__init__.py`, and `native.py` before the design and implementation.
- The complete checkpoint diff and controlling phase-three document.
- `native/resolver/src/resolved_graph/build.rs`, including selection and publication; `roots.rs`; `import.rs:1–420`; relevant context definitions, JSON projection, and identity serialization.
- Native binding entry/registration changes in `native/parser/src/resolved_graph.rs`.
- Core collection, declaration insertion, import linking, and selected-import binding.
- New native/Python library-entry tests; existing graph tests and the `defaults` source/JSON fixture.
- Phase-two boundary document and causal-contract principles/amendments.
- The four permitted build/test logs.

Executed the authorized real-extension command:

```text
PYTHONPATH=/Volumes/projects/limbo/garns-wz-resolver-unification/garns /tmp/garns-graph-bindings-venv/bin/python -m unittest discover -s tests -p test_native_library_entry.py -v
```

Result: **5 tests passed**. Existing evidence logs record 4 native entry tests, 18 existing Rust graph tests, and 13 existing Python graph tests passing. Those are inspected evidence, not independently rerun results.

The counterexamples below are deterministic source traces. Arbitrary probe execution was outside the permitted command set; neither was executed during this review.

## Problem, requirement provenance, and scope

The operator authorized continuing the application migration after phase-two checkpointing: consumers should ultimately obtain resolution from Rust while preserving supported contracts. The concrete existing problem is that production check/analyze/graph paths still invoke Python semantic resolution, while the native graph interface requires externally selected roots.

This checkpoint’s localized remedy—inventory declarations from the same linked Rust Core and feed the existing scheduler/publisher—is within the authorized GARNS graph, binding, test, and evidence components. No Taut, grammar, dependency, or loader-infrastructure change is required or introduced. Existing source-entry tests and the rebuilt extension demonstrate feasibility through the supported route.

Explicit-root resolution remains the supported alternative for selected consumers; additive discovery does not require replacing that interface. World/build publication, application reports, production command switching, and oracle isolation remain future work and are not findings here.

The two findings concern the claimed library/live-imported surface itself. Their remedies can remain localized to GARNS publication/import validation and synthetic tests. No optional external shortcoming is made a prerequisite.

## 1. Findings

### [P2-1] Imported context defaults make the module-root restriction ineffective

**Location:** `native/resolver/src/resolved_graph/import.rs:230–233, 356–359`; `Context` defaults in `mod.rs:89–96`.

**Violated invariant:** The checkpoint admits module roots only as base declarations without contextual roles. Applied/bound module instances must not become ordinary discovered module roots merely because their authored paths match.

Every imported declaration receives a `Context` containing arguments and bindings, with all remaining fields defaulted. Consequently, `context.role` is always empty on this path. The new root predicate’s role check cannot reject contextual modules.

**Reproduction sequence:** Load the existing `native/resolver/tests/data/templates/defaults.resolved.garns.json` as JSON. Change its first root’s node reference to `n-30aec9adbfb227fd` and selector to `["Pair"]`, retaining its existing source, complete state, and other roots. That node is an applied `Pair` module carrying two arguments and bindings. Import constructs `View::Base`, defaults its role to empty, and accepts the matching selector. No subsequent check rejects it.

**Impact:** The new transport acceptance exceeds its documented boundary and accepts an applied instance as an ordinary module root. The apparent contextual restriction provides no validation.

**Required correction:** Validate module-root eligibility using information actually preserved by the transport. At minimum reject nonempty application arguments/bindings; explicitly address contextual forms whose existing representation cannot distinguish them from ordinary declarations. Do not infer safety from the defaulted role or opaque IDs.

**Closure test:** Add the exact fixture mutation above and require `E_GRAPH_FORMAT`. Cover bound/applied module variants, while preserving ordinary discovered module round-trip and existing alias-to-application goldens.

### [P2-2] Discovery can return complete record aliases whose JSON cannot be imported

**Location:** `native/resolver/src/resolved_graph/roots.rs:7–39`; `build.rs:334–389, 391–420, 457–459`; `import.rs:248–251`.

**Violated invariant:** Successful library graphs must preserve their supported declaration views through JSON import. Publication eligibility must not depend on whether another root populated an identity cache first.

**Reproduction:**

```python
graph = resolve_library_sources({
    "main.garns": "module Data {record Row {id:Integer} alias A=Row}"
})
restored = from_graph_json(graph.to_json())
```

Discovery orders the roots as `Data`, `Data.Row`, `Data.A`. Publishing `Row` inserts its record identity. When publishing `A`, `publish_term` finds that identity and returns it before reaching nominal-kind coverage validation. The alias therefore succeeds with a record target and the graph is complete.

The reader subsequently rejects that same target because completed aliases admit only `BuiltinType` or `Module`, producing `E_GRAPH_FORMAT`. Moving the alias before the record instead reaches the unsupported nominal-category branch.

**Impact:** A common declaration combination produces a successful live graph that fails its own round-trip contract; declaration order also changes coverage behavior. The cache shortcut predates this checkpoint, but automatic inventory newly exposes it through the claimed library entry.

**Required correction:** Make eligibility independent of publication-cache state. Either reject record aliases consistently as unsupported under the retained slice or deliberately support their live/imported representation consistently. Preserve existing supported explicit-root behavior and fixed goldens.

**Closure test:** Exercise both declaration orders through the new API. Require identical coverage behavior; every successful result must import with alias-target identity preserved. Include a healthy sibling.

## 2. Invariant analysis

Cold API review found appropriately additive placement under `resolved_graph`. `resolve_library_sources(documents, *, max_depth=128)` signals source input and discovery; positive-integer validation and explicit feature-absence errors follow the existing entry’s conventions. It owns no persistent lifecycle requiring an inverse operation.

Inventory uses `Core::declared()`, preserves authored collection order, excludes synthetic package entities, and does not enumerate selected-import aliases as authored roots. Fields remain owned by their records; unsupported owners are rejected rather than independently publishing their children.

Parsing, linking, discovery, and scheduling share one native construction path. No Python frontend resolver or native-failure retry appears. The frontend-import-blocking subprocess passes.

Explicit-root selection retains its separate dispatch and empty-request rejection. Existing golden files are unchanged. Narrow module-root acceptance and publication/import closure fail as detailed above.

## 3. Risks and next action

The focused suite does not cover either counterexample. Broader application coverage remains an explicit unfinished responsibility, not evidence against this checkpoint.

Next action: implement one bounded correction for both findings, add their regression cases, and return the revised tuple for focused verification.
