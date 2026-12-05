# BackendPluginInterface — Safety-AXIS REVIEW

**Review object:** `dev-docs/BackendPluginInterface.md` and its linked `dev-docs/BackendSchemaIRSlice.md` at GARNS revision `5f7ca35b2a857e14798b2cc1413c4f90975b8aa5`; draft design gate, remediation round 2.

**Baseline:** GARNS member `5f7ca35b2a857e14798b2cc1413c4f90975b8aa5`; workspace `9d41fc2241380a883232da603bf0de8d0451ebc5`. Member documents were read using `git show` at the exact revision. Both HEADs matched at review start and end.

**Date:** 28 October 2026.

**Axis:** Safety — unsupported and unknown cases, semantic preservation, configuration verification, selected-instance identity and artifact assumptions. Independent, adversarial, read-only. The other axis runs in parallel; nothing here relies on its current report. Filed verbatim by the lane owner.

**Verdict: GO** — all three prior Safety P2 findings are closed at this bounded design gate. No new findings. This verdict accepts draft-design fitness for the next authorized implementation increment; it does not certify implemented lowering or execution.

---

## Prior-finding closure table

This is the same replacement Safety reviewer that identified P2-3. Each counterexample was independently retraced against the current committed documents.

| Finding ID | Claimed disposition | Counterexample retraced on corrected tree | Status |
| --- | --- | --- | --- |
| Safety P2-1: operation-dependent requirements lack an explicit lowering input | Accept; explicit request purpose, selected plans and artifact identity | With identical schema, placement and MongoDB standalone profile, select independent writes and then an atomic group. `BackendPluginInterface.md:42–59` requires the selected-plan bundle, derives the atomic requirement and rejects standalone MongoDB for the atomic case. Missing executable plans produce an incomplete-input error; SchemaOnly cannot confer operation readiness. Lines 186–188 retain operation contracts in artifact identity. | **Closed; closure remains intact.** |
| Safety P2-2: startup evidence lacks scope and lifetime | Accept; scoped evidence, binding generation and invalidation | Let SQLite connection A pass, then replace it with B whose enforcement is off. `BackendPluginInterface.md:118–135` requires evidence for B’s own execution context or refusal. Changing A’s relevant setting invalidates its evidence. A compiled cache entry cannot transfer connection readiness. | **Closed; closure remains intact.** |
| Safety P2-3: derived initialization lacks destination-type compatibility | Accept; exact nominal equality before mapping | Add U8 with bounds 0–255 and provenance; change only `doubled.type` to U8 while retaining the I32 `sum`. `BackendSchemaIRSlice.md:57–61` now rejects the nominal mismatch during common-model validation, before mapping or backend admission. The `value=128` case therefore cannot reach an assignment of 256 to U8. A distinct nominal I32Twin with identical bounds also rejects. Lines 135–137 provide explicit negative oracles, including Small. | **Closed at this design gate.** |

## Changed-range analysis

The read-only diff from member revision `5092d883f74c822cd1b14c27f4dc31b0ee2ee211` to `5f7ca35b2a857e14798b2cc1413c4f90975b8aa5` was inspected for `dev-docs/BackendSchemaIRSlice.md`.

| Corrected-tree range | Change and safety assessment |
| --- | --- |
| `BackendSchemaIRSlice.md:57–61` | Requires a derived root expression’s result type to equal the destination field type by exact nominal ID. Mismatches fail common validation before mapping/admission. Implicit widening, narrowing and assignment conversions are prohibited. This closes P2-3 directly. |
| `BackendSchemaIRSlice.md:135–137` | Adds Small, U8 and equal-bounds I32Twin mutations with mandatory common initialization/type errors and no artifact. These cover both range incompatibility and nominal incompatibility. |
| `BackendSchemaIRSlice.md:95–122`, `139–142` | The positive I32 model and checked-arithmetic oracle remain consistent with the new rule. The destination and root expression both use I32; valid evaluation remains exact, with `ValueOutOfRange` for the stated overflowing sum. |

The current interface was also reread to verify that the operation-input and scoped-evidence corrections remain present.

**Root-cause classification:** No new architectural or non-architectural root cause was identified. The correction resolves the previously classified local validation-contract omission within the existing design. It adds no component, lifecycle, dependency or execution mechanism.

## 0. Evidence base

Read during this focused re-verdict:

- Committed `dev-docs/BackendPluginInterface-RemPlan-2.md`, complete.
- Committed `dev-docs/BackendSchemaIRSlice.md:1–142`, complete.
- Committed `dev-docs/BackendPluginInterface.md:1–240`, complete.
- Committed controlling `dev-docs/BackendPluginInterface-DRAFT.md`, complete.
- Committed `dev-docs/BackendPluginInterface-OperatorAmendment.md`, complete.
- The permitted IR-slice diff between the previous reviewed revision and the current revision.

Retained review context includes:

- The complete canonical Safety prompt and review-loop skill.
- Member and workspace instructions.
- The original Safety report, remediation plan and this reviewer’s previous report.
- Reference-only capability scaffold and inspected backend tests.
- Architectural C1/C2 and semantic/admission passages previously inspected.

The original P2-3 examples and earlier P2-1/P2-2 scenarios were retraced as document-contract cases. No executable validator or runtime behavior is claimed.

No files, Git state, databases or services were changed. No tests, builds, subagents or external communications were used. No current peer report or prompt was read.

At both boundaries:

- Member `git rev-parse HEAD` returned `5f7ca35b2a857e14798b2cc1413c4f90975b8aa5`.
- Workspace `git rev-parse HEAD` returned `9d41fc2241380a883232da603bf0de8d0451ebc5`.

## Problem, requirement provenance, and scope

The original authority recorded in the controlling brief requests an in-repository backend interface shared by PostgreSQL, MongoDB and SQLite, explicit versions, capability selectors, unsupported-feature diagnostics and a logical database schema IR. The operator amendment permits an evolving initial IR and treats PostgreSQL stored routines as a future extension consideration.

The concrete problem is preserving requested semantics across targets with differing primitives and configuration requirements. The previous review found that the newly admitted `Derived` initializer lacked a defined relationship between its expression result type and its destination field.

The remedy addresses that exact problem: require nominal type equality during common validation, prohibit implicit conversions and record negative examples. It remains within the authorized document-remediation boundary. No dependency or infrastructure change is introduced or treated as necessary, so no feasibility claim about replacing the existing supported route is needed.

Editable owner outputs remain the design, brief and review/disposition documents under member `dev-docs/`. Scaffold code, fixtures, frontend code, dependencies, database services and architectural references remain reference-only. The correction neither expands implementation scope nor imports future architectural implementation gates.

A more permissive conversion policy was unnecessary for closure. The localized equality rule gives the initial slice one consistent meaning while leaving explicit future conversions available through separately admitted variants.

No new outside-scope defect was established. Existing limitations—unimplemented lowering, frontend integration and actual-database evidence—remain deferred implementation work and do not block this draft-design verdict.

## 1. Findings

None. Safety P2-1, P2-2 and P2-3 are closed at the reviewed tuple.

## 2. Invariant analysis

The focused attacks produced the following results:

- **Wider expression assigned to a narrower field:** I32 `sum` into U8 or Small now fails before backend mapping. Physical carrier behavior cannot decide compatibility.
- **Equal bounds used to erase nominal distinction:** I32 into I32Twin rejects despite equal bounds. The correction preserves the existing selected-owner and bound-identity rules.
- **Value-dependent compatibility:** Rejection is a model-type decision, independent of whether a particular row’s value happens to fit the destination range.
- **Positive model rejected accidentally:** The original destination and root expression both use I32, so the new equality rule preserves its common validation outcome.
- **Checked arithmetic replaced by destination coercion:** Implicit assignment conversion is expressly prohibited. The existing exact-addition and `ValueOutOfRange` semantics remain applicable to the valid model.
- **Operation requirements lost despite identical schema inputs:** The explicit selected-plan bundle, transaction contract and plan-sensitive artifact identity still distinguish independent writes from atomic groups.
- **Missing plans inherit execution readiness:** ExecutableOperations still requires complete plans; SchemaOnly success cannot bypass operation admission.
- **Connection evidence reused after replacement or mutation:** Scope, identity, generation and invalidation obligations remain explicit, including the SQLite A-to-B case.
- **Native capability admission mistaken for completed lowering:** The documents continue to identify the scaffold and tests as admission evidence only.
- **Unknown semantics guessed:** Unknown variants and formats, incomplete domains and unresolved references continue to refuse before mapping.

These are design-level conclusions. Future implementations must demonstrate that they enforce the accepted obligations.

## 3. Risks and next action

Residual risk lies in implementation fidelity: future validators, mappings, codecs, lowerers and execution bindings must enforce these contracts and produce their own evidence. Existing capability probes do not establish actual constraint enforcement, transaction behavior or configuration invalidation.

The next action is to file this report and merge the two independent verdicts for the exact reviewed tuple. This Safety verdict requires no further remediation. Acceptance remains limited to the draft design and does not authorize broader implementation or release operations.
