# BackendPluginInterface — Consistency-AXIS REVIEW

**Review object:** `dev-docs/BackendPluginInterface.md`, including linked `dev-docs/BackendSchemaIRSlice.md`, at member revision `5f7ca35b2a857e14798b2cc1413c4f90975b8aa5`; draft design gate, second remediation round.

**Baseline:** Member `/Volumes/projects/limbo/garns-wz/garns`: `5f7ca35b2a857e14798b2cc1413c4f90975b8aa5`. Workspace `/Volumes/projects/limbo/garns-wz`: `9d41fc2241380a883232da603bf0de8d0451ebc5`. Committed documents were read with `git show`; the focused change was inspected with `git diff`. Both HEADs matched the required tuple at the start and end.

**Date:** 28 October 2026.

**Axis:** Consistency, including Surface: controlling-document agreement, requirement provenance, logical IR semantics, admission/lowering boundaries and public API usability. Independent, adversarial, read-only. The other axis runs in parallel; nothing here relies on it. Filed verbatim by the lane owner.

**Verdict: GO** — no open P0, P1 or P2 findings. Consistency P2-3 is closed, and the P2-1/P2-2 closures remain intact. This accepts the bounded draft design for its next implementation increment, not implemented IR lowering or production execution.

---

## Prior-finding closure table

| Finding ID | Claimed disposition | Original counterexample retraced on corrected tree | Status |
| --- | --- | --- | --- |
| Consistency P2-1 | Explicit lowering request purpose, selected-plan bundle and artifact identity | Keep schema, mapping and standalone MongoDB profile identical. Independent-write and atomic-write plans remain distinct inputs under design lines 42–59. The atomic contract derives the single-database transaction requirement and refuses standalone MongoDB. Missing executable plans error; SchemaOnly conveys no operation readiness. Lines 186–188 preserve selected-plan and transaction identity. | **Closed; closure preserved.** |
| Consistency P2-2 | Bounded logical IR vocabulary, complete model and common negative cases | The slice still defines bounded integer domains, nominal references, FieldValue and AddChecked, explicit initialization/presence semantics and rejection rules. The positive model is concrete. Missing bounds or unresolved bindings, incorrect field ownership, unknown expressions and conflicting/omitted initialization states retain common rejection outcomes. General Integer remains explicitly outside the slice. | **Closed; closure preserved.** |
| Consistency P2-3 | Exact nominal equality between Derived root expression type and destination field type | Add `Small=BoundedInteger(0,10)` and change only `doubled.type` to Small while retaining the I32 sum. Slice lines 57–61 now require a common-model initialization/type error before mapping or backend admission. The same rule rejects a distinct nominal I32Twin with identical bounds. Lines 135–137 provide explicit Small, U8 and equal-bounds nominal rejection oracles. | **Closed.** |

These are design-level retraces. No executable lowerer or database behavior was exercised.

## Changed-range analysis

The focused diff from member revision `5092d883f74c822cd1b14c27f4dc31b0ee2ee211` to `5f7ca35b2a857e14798b2cc1413c4f90975b8aa5` changes two ranges in `dev-docs/BackendSchemaIRSlice.md`:

- **Lines 57–61:** Derived initialization now requires exact nominal equality between the root expression’s result type and its destination field’s type. Mismatches fail common validation before physical mapping or backend admission. Implicit assignment conversions are prohibited; future conversions require an explicit admitted expression variant.
- **Lines 135–137:** Adds common negative cases for I32 expressions assigned to Small, U8 and a distinct same-bounds nominal type.

The existing positive model and checked-addition semantics remain intact. The change adds no type, conversion operator, physical representation, runtime mechanism or dependency requirement.

**Root-cause classification:** The corrected P2-3 remains a local, **non-architectural contract omission**. This focused re-review identifies **no new architectural root cause** and no additional finding.

## 0. Evidence base

Read during this focused re-review:

- Committed `dev-docs/BackendPluginInterface-RemPlan-2.md`.
- The permitted revision diff for `dev-docs/BackendSchemaIRSlice.md`.
- Committed `dev-docs/BackendSchemaIRSlice.md`, complete, with numbered locations through line 142.
- Committed `dev-docs/BackendPluginInterface.md`, complete.
- Committed `dev-docs/BackendPluginInterface-DRAFT.md`, complete.
- Committed `garns/backends/README.md`, complete.

Retained evidence from the preceding review in the same reviewer context:

- The complete generated Consistency review prompt and review-loop skill.
- Workspace/member AGENTS instructions.
- Original Consistency report, first remediation plan and operator amendment.
- Backend contract, registry and PostgreSQL/MongoDB/SQLite profile modules.
- Backend tests and three GARNS fixtures.
- The separately documented reference-coverage finding.
- C1/C2 in `docs/LoweredLibraryInterfaces.md` and relevant semantic-input, target-admission, evidence and scope sections of `docs/LoweredLibraryArchitecture.md`.

The README was originally read cold before code or design; its public-surface assessment was retained and its committed text reread here.

Commands were read-only `git rev-parse`, `git show`, `git diff` and `nl`. No files or Git state were changed. No tests, builds or subagents were run. No current peer report was read. The merged remediation plan is a legitimate prior-round input; its claims were checked against the corrected contract.

## Problem, requirement provenance, and scope

The recorded original authority requests an in-repository backend directory, a shared PostgreSQL/MongoDB/SQLite interface, version-sensitive capability selectors, unsupported-feature errors, GARNS fixtures and a logical database schema IR consumed by the plugins.

The concrete problem is maintaining shared semantics across different database families without making backend implementations independently reinterpret source intent or assume equivalent feature support.

The operator permits an evolving initial IR. This gate therefore assesses a bounded contract and its refusal semantics; it does not require a complete general IR, command generation, runtime execution or physical carrier selection.

Authorized editable components remain the design, brief and review/disposition documents under member `dev-docs/`. Backend/frontend code, fixtures, application schemas, dependencies, runtime drafts and database services remain reference-only. The focused correction stays within that boundary.

No dependency or infrastructure prerequisite is introduced or necessary. The localized remedy directly addresses the observed inconsistency: common validation now rejects a derived expression whose nominal type differs from its destination field. Adding implicit conversions or a larger type system would have expanded scope unnecessarily.

The separately recorded direct-insert reference-coverage defect remains outside this deliverable. Its documented false unused-relation diagnostics do not demonstrably block this design gate. No implementation of that repair is required or authorized by this review.

## 1. Findings

No open findings.

## 2. Invariant analysis

**Derived destination typing.** The original P2-3 counterexample no longer has competing valid interpretations. The I32 sum assigned to Small is rejected before mapping, even when a particular runtime value might fit Small. I32Twin is also rejected despite identical bounds, preserving nominal identity. The explicit rule prohibits a backend from choosing widening, narrowing or destination coercion.

**Positive-model preservation.** In the complete model at slice lines 95–113, `sum.result_type` and `doubled.type` are both I32. The new rule accepts this relationship. The original arithmetic oracle remains satisfiable: value 12 produces exactly 24, while value 1073741824 produces ValueOutOfRange. No physical carrier is inferred.

**Earlier IR closure.** Concrete domains, closed expression variants, field ownership, initialization tags and missing/null distinctions remain specified. The new rule completes the identified expression-to-field relationship without weakening the prior negative cases.

**Operation-input closure.** The controlling design retains explicit schema-only versus executable purposes, complete selected-plan input, transaction derivation and mandatory operation-artifact identity. Missing plans cannot silently mean independent writes, and a cross-store atomic group cannot be treated as a single-database transaction.

**Surface.** The public README continues to identify pure capability admission through `backend(name).admit(profile, requirements)` and discovery through `describe()`. Names, explicit engine versions, unknown configuration checks and the distinction between compilable and ready remain coherent with the previously inspected API. The API acquires no owned resource needing an inverse lifecycle operation. No backend CLI is required.

**Admission and evidence boundaries.** Primitive admission does not certify an executable lowerer. Binding-scoped verification, invalidation and connection replacement remain separate from cached compilation. The current scaffold’s narrower implementation is disclosed rather than presented as proof of the revised IR contract.

**Architecture and scope.** The interface remains directionally consistent with C1/C2’s typed-plan input, offline admission, structured physical artifacts and explicit assumptions. Those reference documents do not authorize broader runtime work or impose their complete future implementation gates here.

## 3. Risks and next action

IR generation, physical mapping, codecs, command emission, runtime binding and actual database enforcement remain future implementation and evidence obligations. The admitted slice can evolve as those components are built.

The next action is to merge this GO with the independent peer verdict and record the resulting bounded design disposition at the exact reviewed tuple. No further Consistency remediation is required.
