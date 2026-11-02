# Native application world publication remediation 1 — CODE-AXIS REVIEW

**Review object:** GARNS remediation diff `617a6ca8c89648754aaf50439af8d10de2e15d80..c340bfc7f0d11026401b8ac0f0e48559b99a5f5d`; controlling DRAFT `dev-docs/Resolver-Application-WorldPublication.md`, including “Remediation 1 — awaiting reviewer closure.”

**Baseline:** Workspace root `6741a452e7f134ee99be25e22f536c82004bb70a`; GARNS `c340bfc7f0d11026401b8ac0f0e48559b99a5f5d`; Taut `5b5280ec472e891b34b10029647c6cb0fb90a40a`. Sources were read from the clean checkout and the exact committed remediation diff. The tuple matched at review start and end; GARNS remained clean.

**Date:** 2026-11-03

**Axis:** Code: architecture, interfaces, call graphs, and compatibility reality, including cold public-surface inspection and originating Code-finding closure. Independent, adversarial, read-only. The other axis runs in parallel; nothing here relies on its current report. Filed verbatim by the lane owner.

**Verdict: GO** — both prior Code P2 findings are closed; no new findings. This accepts the reviewed preparatory application-publication checkpoint only, not phase-three completion or production consumer cutover.

---

## 0. Evidence base

Re-read the public surface before examining the remediation:

- `garns/resolved_graph/native.py`, complete.
- `garns/resolved_graph/api.py`, complete.
- `garns/resolved_graph/__init__.py`, complete.

Read:

- `dev-docs/Resolver-Application-WorldPublication-RemPlan-1.md`, complete.
- Updated `dev-docs/Resolver-Application-WorldPublication.md`, complete.
- The prior Code report and legitimate prior-round State report.
- The exact changed-file inventory and remediation diff.
- `native/resolver/src/application.rs:145–319`, including body classification, scheduler-backed creation resolution, selected-world checks, and positioned unsupported diagnostics.
- `native/resolver/src/resolved_graph/import.rs:297–451` and `799–823`, including world ownership indexing, resource-row checks, record/field binding validation, and component comparison.
- `native/resolver/tests/application_graph.rs:257–350`.
- `tests/test_native_application_graph.py:201–312`.

The original authority, repository instructions, constructor contract, and phase-three scope remain as established in the initial review. No revised authority expands the editable boundary.

Independently executed:

| Check | Result |
| --- | --- |
| Rust `application_graph` | 12 passed |
| Rust `resolved_graph` | 18 passed |
| Rust `library_entry` | 5 passed |
| Rust `--lib application::tests` | 4 passed |
| Rebuilt-binding Python application tests | 19 passed |
| Existing Python native graph tests | 13 passed |
| Python native library-entry tests | 7 passed |

All commands exited successfully: **78 focused tests passed**. This is not a full resolver or platform matrix.

Also ran stdout-only synthetic probes reproducing all original Code counterexamples:

- Invalid record, alias, and unused creation in selected build and deployment bodies.
- Cross-world resource-row substitution, including its matching foreign field sequence.
- Cross-world record-valued field-type substitution.

Additional deployment probes used unsupported reference-bearing `representations`, `binding`, and `transactions` clauses.

No files were modified. No current re-review output from the other axis was accessed.

## Problem, requirement provenance, and scope

The operator’s requested outcome remains migration of Python check/analyze/graph consumers onto the Rust scheduler, preserving language behavior and completing the native publication/reporting necessary for that switch.

The immediate observed problems were narrower:

1. Selected consumer bodies silently skipped unsupported declarations.
2. Import admitted record links outside the supported owning component.

The prior State report additionally established inconsistent imported record/field binding contexts. The merged remediation addresses these accepted-state validation gaps without claiming broader language support.

The correction remains within authorized GARNS application selection, native graph import, synthetic tests, and evidence. The remediation diff contains no public Python interface, PyO3 interface, transport schema, Taut, grammar/parser behavior, dependency manifest, or production-consumer changes. No infrastructure or dependency prerequisite is asserted.

The existing supported route remains feasible: the rebuilt native extension and existing transport records pass the focused suites. Explicit unsupported errors and localized import validation resolve the reported problems without expanding implementation scope. The remediation plan does not turn unfinished application reporting or external record ownership into prerequisites.

No optional external shortcoming was established as a blocker.

## Prior-finding closure

| Prior finding | Verification | Disposition |
| --- | --- | --- |
| Code P2-1: selected consumer bodies silently discard unsupported declarations | Re-ran all three original body forms in both build and deployment targets. Records and aliases return positioned `E_SCHEDULER_UNSUPPORTED`; invalid unused creations return positioned `E_NAME`. Rust and rebuilt-binding regressions pass. Ordinary and consumer-owned world selection remain passing. | **Closed** |
| Code P2-2: import admits cross-component record links | Re-ran original foreign resource-row and record-field-type substitutions. Both return `E_GRAPH_FORMAT`. Passing added tests cover foreign modules within one world, distinct worlds with identical paths/bindings, and shared-inventory corruption. Existing same-component nested/recursive records and scalar sharing remain passing. | **Closed** |

The prior State binding counterexamples are included in the passing merged regression suite. Their originating closure decision belongs to the State reviewer; this Code verdict does not substitute for it.

### Original counterexample results

For both consumer kinds:

```text
record Row {id:Missing}
    → E_SCHEDULER_UNSUPPORTED, main.garns line 2

alias x=Missing
    → E_SCHEDULER_UNSUPPORTED, main.garns line 2

create Missing as unused
    → E_NAME, main.garns line 2
```

For the original two-world transport probes:

```text
foreign resource row
    → E_GRAPH_FORMAT: resource row is outside its owning component

foreign record field type
    → E_GRAPH_FORMAT: record field type is outside its owning component
```

The additional reference-bearing deployment configuration probes each returned `E_SCHEDULER_UNSUPPORTED`.

## Changed-range analysis

**Consumer coverage — `application.rs:179–288`:** The previous blanket skip is replaced with explicit classification. Supported consumer-owned creations resolve through `resolve_scheduled`; creation attachments fail explicitly. Closed build configuration selectors remain admitted. Other unsupported clauses fail rather than disappearing. The final creation check ensures an admitted owned creation participates in the selected-world set.

This is a bounded coverage correction. It does not introduce another evaluator, change scheduler permission boundaries, or implement a new application-report contract.

**Diagnostics — `application.rs:305–318`:** Unsupported-clause diagnostics use the selected declaration as the file owner and the offending clause for line/column. The imported-definition regression confirms that a consumer selected from `library.garns` reports that defining file and the correct line.

**Ownership — `import.rs:300–315`, `335–340`, `435–447`, `799–812`:** The importer indexes world inventory membership by actual node identity. Record links must share that world owner and the component path prefix. Consequently, matching path spelling or actual binding values alone cannot authorize a foreign link. An owned member appearing in multiple world inventories is rejected.

**Binding consistency — `import.rs:409–434`, `814–823`:** Record-to-field binding tables are compared by formal and actual targets, without depending on sequence order. Resource rows additionally require matching binding contexts. These checks operate on linked immutable transport data and do not invoke semantic resolution.

**Tests and documents:** Added tests reproduce the original defects and attack plausible weaker fixes, including equal-looking worlds and foreign modules within one world. Existing application golden behavior remains unchanged. Other test changes include formatting. Documents preserve the preparatory scope and require reviewer closure.

**Architectural classification:** No new architectural root cause was identified. The patch is a bounded validation/coverage correction within the existing scheduler and transport architecture. The review-loop architectural stop condition is not triggered.

## 2. Invariant analysis

**Public surface:** The cold re-read found no interface changes. `resolve_application_sources(documents, entry, *, max_depth=128)` remains additive and explicitly preparatory. Missing capability still fails explicitly; no new CLI or lifecycle operation appears. The corrected behavior now supports the stated explicit-coverage boundary for the original skipped-body cases.

**Scheduler discipline:** New consumer-owned creation checks call the existing scheduled resolver. No Python semantic fallback or independent recursive semantic evaluator was introduced. The frontend-blocking subprocess test and route-audit regressions pass.

**Owned identity:** The revised importer distinguishes world identity from logical paths and binding values. The equal-path/equal-binding test imports the unmodified two-world graph successfully, then rejects foreign links and inventory sharing. Thus the correction does not simply prohibit valid distinct instances with identical visible names.

**Supported record/resource behavior:** Same-component nested and recursive records, row/resource field identity sharing, scalar type sharing, module-owned resources, and separately created world identities remain passing through live views and JSON import.

**Compatibility:** Existing explicit-root and library-entry suites pass in Rust and Python. Frozen graph goldens and cross-process stability remain passing. No transport/API version or generated Taut record changed.

**Validation limits:** These checks validate the supported graph’s ownership and binding relationships. They do not prove that every arbitrary imported type choice agrees with authored source semantics; the remediation plan explicitly avoids that unsupported claim.

**Source rules:** The changed Rust control-flow bodies use braces. The remediation adds no conditional compilation attributes or sections. No full platform compilation matrix was attempted.

## 3. Risks and next action

The remaining native application reports, broader language coverage, and production consumer switch remain unfinished phase-three work. This GO does not waive or accept those outcomes.

The next action is to merge the two independent remediation verdicts. If the other axis also reports GO on this same tuple, record acceptance of this preparatory publication checkpoint with its exact scope and tuple.
