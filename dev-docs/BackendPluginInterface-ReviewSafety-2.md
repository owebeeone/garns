# BackendPluginInterface — Safety-AXIS REVIEW

**Review object:** `dev-docs/BackendPluginInterface.md` and its linked `dev-docs/BackendSchemaIRSlice.md` at GARNS revision `5092d883f74c822cd1b14c27f4dc31b0ee2ee211`; draft design gate, remediation round 1.

**Baseline:** GARNS member `5092d883f74c822cd1b14c27f4dc31b0ee2ee211`; workspace `e3473a5f058ba3b4b4800b10950543638ae1dece`. Member sources were read using `git show` at the exact revision. Both HEADs matched at review start and end.

**Date:** 28 October 2026.

**Axis:** Safety — unsupported and unknown cases, semantic preservation, configuration verification, selected-instance identity and artifact assumptions. Independent, adversarial, read-only. The other axis runs in parallel; nothing here relies on it. Filed verbatim by the lane owner.

**Verdict: NO-GO** — both original P2 findings close; one new P2 finding blocks. I pre-commit to GO on a revision that resolves P2-3 as specified and preserves the verified corrections.

---

## Prior-finding closure table

This reviewer replaces the original Safety reviewer and independently retraced both original counterexamples against the corrected document.

| Finding ID | Claimed disposition | Original counterexample retraced on corrected tree | Status |
| --- | --- | --- | --- |
| Safety P2-1: operation-dependent requirements lack an explicit lowering input | Accept; explicit lowering request, selected plans and artifact identity | Keep schema, placement and MongoDB standalone profile identical. Select independent writes, then an atomic group. Interface lines 42–59 now require the plan bundle, derive the atomic requirement and reject standalone MongoDB for the second case. Missing executable plans produce an incomplete-input error; SchemaOnly cannot confer operation readiness. Lines 186–188 bind operation contracts to artifact identity. | **Closed at this design gate.** No executable implementation is claimed or required. |
| Safety P2-2: startup evidence lacks scope and lifetime | Accept; scoped evidence, binding generation and invalidation | Let SQLite connection A pass, then replace it with B whose enforcement is off. Lines 118–135 now bind evidence to scope, identity and generation; B must establish its own property or refuse execution. Changing A’s relevant setting also invalidates its evidence. A compiled cache entry cannot transfer readiness. | **Closed at this design gate.** Runtime enforcement remains a future implementation obligation. |

## Changed-range analysis

The permitted diff from `bf4ace3d39d7de73af7c3a5eb62ccccf80942609` to the reviewed member revision was inspected.

| Corrected-tree range | Change and safety assessment |
| --- | --- |
| `BackendPluginInterface-DRAFT.md:3`, `14–18`, `77–83` | Records remediation status, checkpoint authorization and replacement-review procedure. It preserves the design-only boundary. |
| `BackendPluginInterface.md:33–59` | Introduces explicit lowering purpose and selected-plan input. Closes the operation-admission counterexample, including missing plans, standalone MongoDB and cross-store atomicity. |
| `BackendPluginInterface.md:63–68` | Incorporates the bounded IR slice without claiming general IR completeness or implemented lowering. |
| `BackendPluginInterface.md:118–135` | Adds scoped verification evidence and SQLite replacement/configuration-change scenarios. Closes the evidence-lifetime counterexample. |
| `BackendPluginInterface.md:186–202` | Adds plan-sensitive artifact identity and a future stored-routine extension preserving callable, authority and transaction contracts. These do not authorize routine implementation. |
| `BackendPluginInterface.md:216–221` | Records design closure scenarios and identifies the linked semantic oracles. |
| `BackendSchemaIRSlice.md:1–134` | New common validation contract. Its exact integers, presence rules and closed expression vocabulary resist several semantic-loss attacks. The derived-initializer destination edge remains unspecified; see P2-3. |

**Root-cause classification:** P2-3 is a **new, non-architectural validation-contract omission** within the newly introduced slice. Its correction fits the existing typed-field/expression structure; it requires no new component, lifecycle, dependency or runtime architecture. This review identifies no new architectural root cause.

## 0. Evidence base

Read:

- The complete generated `scratch/backend-review/Safety.round2.prompt.txt`.
- `/Users/owebeeone/.claude/skills/review-loop/SKILL.md`.
- Member `AGENTS.md`, workspace `AGENTS.md` and `AGENTS_GWZ.md`.
- At member revision `5092d883f74c822cd1b14c27f4dc31b0ee2ee211`:
  - `dev-docs/BackendPluginInterface-DRAFT.md:1–83`.
  - `dev-docs/BackendPluginInterface.md:1–240`.
  - `dev-docs/BackendSchemaIRSlice.md:1–134`.
  - The complete original Safety report, remediation plan and operator amendment.
  - `garns/backends/contract.py`, the PostgreSQL/MongoDB/SQLite profile modules and backend README.
  - `tests/test_backends.py:1–110`.
- Architectural references:
  - `../docs/LoweredLibraryInterfaces.md:92–146`, C1/C2.
  - `../docs/LoweredLibraryArchitecture.md:124–174`, semantic input, target admission and evidence boundaries.
- The permitted document diff between the original and revised member revisions.

Commands were limited to read-only inspection. No tests, builds, database operations, file writes or Git mutations were performed. No current peer report or prompt was read.

At both review boundaries:

- `git rev-parse HEAD` returned `5092d883f74c822cd1b14c27f4dc31b0ee2ee211`.
- Workspace `git rev-parse HEAD` returned `e3473a5f058ba3b4b4800b10950543638ae1dece`.

## Problem, requirement provenance, and scope

The original authority recorded in the controlling brief requests an in-repository plugin interface shared by PostgreSQL, MongoDB and SQLite, explicit version-aware capability selectors, unsupported-feature errors and a logical database schema IR. The operator amendment explicitly permits an evolving initial IR and defers stored-routine implementation.

The concrete problem is preserving requested semantics across targets with different primitives and configuration requirements. Admission must distinguish supported primitives from completed lowering, and a shared logical model must give independent plugins consistent meaning for its admitted slice.

The revised request and verification contracts address the two original Safety defects through localized document changes. Neither correction requires infrastructure, dependencies, frontend repair or a runtime implementation. No unsupported claim that the existing route is infeasible is used as a prerequisite.

Authorized editable outputs remain the design, controlling brief and review/disposition documents under member `dev-docs/`. Scaffold code, fixtures, frontend code, architecture references, dependencies and database services remain reference-only. C1/C2 inform the design without importing their future implementation gates.

P2-3 concerns the meaning of an already introduced `Derived` initializer. Its bounded remedy is a common validation rule and negative design oracle. It does not require a general IR specification, code generation or runtime execution.

The existing absence of implemented lowering, actual-database evidence and frontend integration does not independently block this draft gate. No outside-scope implementation is proposed.

## 1. Findings

### [P2-3] Derived initialization does not bind the expression result type to the destination field

**Location:** `dev-docs/BackendSchemaIRSlice.md:35–40`, `50–61` and `65–81`, particularly the `Derived` variant at lines 55–56.

**Violated invariant:** A typed initializer must have a defined compatibility relationship with its destination field. Independent backends must agree whether a model is valid before physical mapping; undeclared coercion must not determine logical meaning.

The slice explicitly requires a `Default` expression to be a constant of the field type. For `Derived`, it requires purity and references confined to the resource, but gives no corresponding destination-type rule. `FieldValue` and `AddChecked` constrain their own result and operand types; those constraints do not connect the initializer’s result to the field receiving it.

**Reproduction as a design counterexample:**

1. Start with the complete model at lines 90–108.
2. Add a concrete type `U8 = BoundedInteger(minimum=0, maximum=255)` with its required provenance.
3. Change only `doubled.type` from `I32` to `U8`; retain `Derived(sum)`.
4. Keep `input` and `sum` typed as `I32`.

All references resolve. The derived expression is pure, stays within `rows`, has no cycle and uses consistent `I32` operands. The destination field has an explicit valid type, presence, nullability and initializer tag. The stated `Derived` checks therefore do not establish a common rejection.

For `value=128`, `sum` returns the exact `I32` value 256 under the specified `AddChecked` rule. That result cannot inhabit `doubled`’s `U8` domain. The text does not say whether to reject the model, introduce another range check or apply a conversion. Those alternatives produce different validation and error behavior.

A second mutation using a distinct nominal bounded-integer type with the same bounds exposes the same missing edge without overflow: the text does not establish whether initialization requires nominal equality or permits an undeclared conversion.

**Impact:** The new common oracle permits plugins to disagree at common validation or to discover destination incompatibility only through backend-specific representation behavior. The checked arithmetic rule alone cannot preserve the destination field’s domain and nominal type.

**Required correction:** State a common compatibility rule for `Derived.expression.result_type` and the destination field. For this closed initial slice, require exact nominal type equality and reject mismatches before mapping. If conversion is intended later, introduce it through an explicit admitted contract rather than an implicit initializer convention.

**Closure/regression oracle:** Add negative mutations for:

- `Derived(I32 expression)` assigned to a `U8` field.
- A derived expression assigned to a distinct nominal type with identical bounds.

Both must produce a common initialization/type error before backend mapping, with no artifact. The unchanged positive model must remain valid. These are design oracles; executing a new validator is not required for this gate.

## 2. Invariant analysis

The following attacks did not establish additional findings:

- **Operation semantics omitted or substituted:** ExecutableOperations requires selected plans and explicit contracts. A handwritten feature list cannot replace them; unknown variants refuse.
- **Atomicity erased through identical schema inputs:** Independent and atomic plans derive different requirements and artifact identities. Cross-store atomicity refuses until explicitly contracted.
- **Configuration evidence transferred across connections:** Binding identity, generation and invalidation rules prohibit the original SQLite A-to-B sequence.
- **Configuration changed after verification:** Relevant setting, topology, compatibility and version changes invalidate affected evidence. The pool must prevent unnoticed incompatible changes during use.
- **Unknown or incomplete input accepted:** Unknown format revisions, variants, unresolved references and incomplete domains refuse before mapping.
- **Integer domain silently narrowed:** Bounds are exact logical domains. Unbounded Integer is unsupported in the slice; a carrier cannot be guessed.
- **Missing collapsed into null:** Presence and nullability are explicit. Optional omission retains Missing; mappings must preserve it or refuse.
- **Defaults overwrite explicit null:** Default applies only to Missing, and null constants remain unsupported.
- **Cross-resource field access becomes an implicit join:** Ownership and current-resource checks reject that interpretation.
- **Arithmetic wraps or uses floating point:** `AddChecked` specifies exact addition, domain checking, evaluation order and `ValueOutOfRange`.
- **Selected instances collapse through equal carriers:** Nominal identity, owner/bindings, provenance and model digests preserve their distinction.
- **Primitive admission becomes lowering certification:** The design and scaffold documentation explicitly limit existing evidence to admission probes.
- **Stored routines silently change behavior:** The extension requires preservation of callable identity, authority, host dependencies, effects and transaction behavior.

These conclusions concern the bounded document contract. They do not certify future implementations.

## 3. Risks and next action

The existing evidence remains admission-only. Future implementation gates must establish codec fidelity, mapping behavior, actual constraint enforcement, transaction behavior and verification invalidation using the corresponding artifacts and execution contexts.

The next action is a bounded document correction for P2-3, adding the destination-type rule and its negative conformance cases, followed by focused re-review at a newly recorded exact tuple. No scaffold, frontend, dependency, service or runtime change is needed.
