# Native library entry remediation 1 — STATE-AXIS REVIEW

**Review object:** GARNS `130593ee78abc7be2283df0c1fc1e3f66ff4e9fc`, focused remediation of `8f9fb347272478706e981ca66e507a94df8fc637`; controlling document `dev-docs/Resolver-Application-Phase3.md`, phase three started and incomplete.

**Baseline:** Workspace `f7199827aca858591493f68b787ecb7d4c350d18`; GARNS `130593ee78abc7be2283df0c1fc1e3f66ff4e9fc`; reference-only Taut `5b5280ec472e891b34b10029647c6cb0fb90a40a`. All three HEADs verified at review start and end without movement.

**Date:** 2026-11-03

**Axis:** State — focused closure of transport admission, fail-closed coverage and publication ownership. Independent, adversarial, read-only. No current-round peer report was accessed. Filed verbatim by the lane owner.

**Verdict: GO** — State P2-1 is closed; zero open State findings. This accepts the bounded native library-entry slice only.

---

## 0. Evidence base

Read the original State report, `Resolver-Application-Entry-RemPlan-1.md`, the source/test/documentation delta from `8f9fb347`, and relevant surrounding code:

- `native/resolver/src/resolved_graph/import.rs:345–375`.
- `native/resolver/src/resolved_graph/build.rs:425–485`.
- `tests/test_native_library_entry.py:25–62`.
- The added Rust declaration-order regression in `native/resolver/tests/library_entry.rs`.
- The controlling document’s remediation section and supplied focused Rust, Python and wheel logs.

Independently executed both authorized suites using the installed rebuilt extension and the prescribed source `PYTHONPATH`:

- `test_native_library_entry.py`: **7 passed**.
- `test_resolved_graph_native.py`: **13 passed**.

The supplied Rust log records **5 library-entry tests and 18 existing graph tests passed**. These Rust results were inspected, not independently rerun. The wheel log records a completed build.

The range-wide whitespace check reports trailing whitespace in filed review/prompt documents, including Markdown hard-break spaces in the original State report. This has no state or correctness consequence. No files were changed or builds run during this re-review.

## Problem, requirement provenance, and scope

The operator authorized beginning the final Rust-backed consumer migration while retaining the Taut pin. This checkpoint supplies native authored-library-root discovery as a preparatory API; it does not complete production check/analyze switching or application publication.

The remediation addresses a demonstrated importer defect within the authorized GARNS publication/import and synthetic-test boundary. It replaces a test of defaulted internal state with validation of transported arguments and bindings. No schema, interface, dependency, grammar or Taut change became a prerequisite.

The additional nominal-category gate is a localized fail-closed correction: unsupported record aliases now remain unsupported regardless of prior publication order. It does not broaden accepted representation. No unauthorized expansion was identified.

## 1. Prior-finding closure

| Finding | Original defect | Correction and verification | Disposition |
|---|---|---|---|
| State P2-1 | Imported module-root admission tested `context.role`, although import always defaulted that field to empty. Applied modules could pass as plain roots. | Admission now requires both transported arguments and bindings to be empty. The executed regression selects the original fixture’s applied `Pair` node, attempts root promotion and requires `E_GRAPH_FORMAT`; its bindings-only variant also requires rejection. Plain module round trips and contextual alias-target goldens pass. | **Closed** |

The regression replaces an existing complete root rather than appending a new root as described in the original report. This exercises the same node and admission condition: validation is performed independently for each complete root, so both constructions encounter the corrected rejection.

No new findings.

## 2. Invariant analysis

- **Transport eligibility:** The importer now evaluates data actually retained from transport. It no longer treats defaulted role state as proof of plainness.
- **Positive coverage:** Discovered plain module roots still round-trip successfully. Existing contextual module applications remain valid alias targets, preserving arguments, bindings and identity distinctions.
- **Order independence:** The added nominal-category check runs before symbol-identity cache reuse. Both record/alias declaration orders explicitly fail with `E_GRAPH_UNSUPPORTED`, including programs with a healthy sibling.
- **Failure retention and ownership:** Executed tests retain unused private alias failures and healthy siblings, preserve immutable handles after wrapper disposal, and verify graph-local identities.
- **No fallback or semantic replay:** The frontend-blocking subprocess passes; observation and import tests continue to confirm read-only native views.
- **Atomic publication:** The correction remains inside validation before publication. It introduces no mutable published state or persistent-write sequence.

## 3. Risks and next action

The wire does not encode every internal contextual distinction. Opaque node IDs cannot establish distinctions absent from transported fields; the remediation plan explicitly records that limitation. The correction closes the concrete argument/binding-bearing counterexample without inventing schema semantics.

Next action: merge the independent verdicts and record acceptance of this bounded checkpoint if the other axis also reports GO. Full phase-three application migration remains unfinished.
