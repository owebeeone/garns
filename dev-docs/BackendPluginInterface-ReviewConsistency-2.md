# BackendPluginInterface — Consistency-AXIS REVIEW

**Review object:** `dev-docs/BackendPluginInterface.md`, including linked `dev-docs/BackendSchemaIRSlice.md`, at member revision `5092d883f74c822cd1b14c27f4dc31b0ee2ee211`; revised draft design gate, 28 October 2026.

**Baseline:** Member `/Volumes/projects/limbo/garns-wz/garns`: `5092d883f74c822cd1b14c27f4dc31b0ee2ee211`. Workspace `/Volumes/projects/limbo/garns-wz`: `e3473a5f058ba3b4b4800b10950543638ae1dece`. The controlling design, linked slice and DRAFT were read with `git show` at the exact member revision and inspected with numbered source listings. Both HEADs were verified at the start and end and remained unchanged.

**Date:** 28 October 2026.

**Axis:** Consistency, including Surface: internal coherence, controlling-document agreement, requirement provenance, logical IR semantics, admission/lowering boundaries and public API usability. Independent, adversarial, read-only. The other axis runs in parallel; nothing here relies on it. Filed verbatim by the lane owner.

**Verdict: NO-GO** — one P2 finding blocks. Both original Consistency counterexamples are resolved, but the new slice omits the type relationship between a derived expression and its destination field. I pre-commit to GO on a revision that resolves P2-3 as specified without introducing another contradiction.

---

## Prior-finding closure table

This is the fresh replacement Consistency review. Closure follows independent retracing of the original report’s counterexamples.

| Finding ID | Claimed disposition | Original counterexample retraced on corrected tree | Status |
| --- | --- | --- | --- |
| Consistency P2-1 | Accepted; add selected-plan input, purpose and artifact identity | Hold schema, mapping and MongoDB standalone profile constant. Supply independent-write and atomic-write plans through `LoweringRequest.selected_plans`. Lines 42–59 now distinguish the inputs: the atomic contract derives the single-database transaction requirement and refuses standalone MongoDB. SchemaOnly conveys no operation readiness; ExecutableOperations without plans errors. Lines 186–188 retain plan/transaction identity. | **Closed at the design gate.** These are document-level oracles, not executed lowering tests. |
| Consistency P2-2 | Accepted, bounded; define an initial IR slice and conformance cases | Reconstruct the arithmetic fixture using the linked slice’s explicit I32 domain, FieldValue and AddChecked nodes. The positive model now has declared records and operators. Removing a bound or leaving a binding unresolved errors; a field-owner mismatch errors; an unknown expression refuses; conflicting or omitted initialization/presence state errors. General Integer is explicitly unsupported rather than guessed into I32. | **Closed for the original counterexample.** The bounded contract exists. A separate destination-type omission in that new contract is P2-3 below. |

## Changed-range analysis

The permitted diff from `bf4ace3d39d7de73af7c3a5eb62ccccf80942609` to the reviewed member revision changes:

- **DRAFT status and authority:** Records checkpoint authorization and the replacement-review process. It preserves the design-only boundary.
- **Lowering boundary, design lines 33–59:** Replaces `lower(model, mapping, profile)` with `lower(request, mapping, profile)` and introduces explicit purpose, selected plans, transaction derivation and refusal rules.
- **IR boundary, lines 63–68, and new slice lines 1–134:** Defines a deliberately narrow common contract rather than admitting the broader table implicitly. This range supplies the original P2-2 closure evidence and introduces the omission reported as P2-3.
- **Verification evidence, lines 118–135:** Specifies binding scope, generations, invalidation and SQLite connection replacement. The text distinguishes future runtime obligations from the current property-list scaffold.
- **Artifact identity, lines 186–188:** Adds mandatory operation-plan and transaction inputs and excludes transferable connection readiness.
- **Stored-routine extension, lines 190–202:** Preserves the operator-authorized future extension without authorizing implementation or treating every callable as an admitted routine.
- **Closure scenarios, lines 216–221:** Adds document-level expectations without claiming executable lowering evidence.

**Root-cause classification:** P2-3 is a **newly discovered, non-architectural contract omission** in the added IR slice. It needs a local validation rule and negative conformance cases. It does not require a different architecture, expanded node vocabulary, physical carrier selection or implementation work. This review identifies **no new architectural root cause**.

## 0. Evidence base

Read and inspected:

- The complete generated `Consistency.round2.prompt.txt`.
- `/Users/owebeeone/.claude/skills/review-loop/SKILL.md`.
- Workspace `AGENTS.md`, `AGENTS_GWZ.md` and member `AGENTS.md`.
- `garns/backends/README.md`, lines 1–28, read cold before code or design.
- `dev-docs/BackendPluginInterface-DRAFT.md`, lines 1–83.
- `dev-docs/BackendPluginInterface.md`, lines 1–240.
- `dev-docs/BackendSchemaIRSlice.md`, lines 1–134.
- The complete original `BackendPluginInterface-ReviewConsistency.md`, remediation plan and operator amendment.
- `garns/backends/contract.py`, lines 1–160; registry and all three backend modules.
- `tests/test_backends.py`, lines 1–110, and the three GARNS backend fixtures.
- `dev-docs/BackendDiscoveryFindings.md`, lines 1–27.
- Workspace `docs/LoweredLibraryInterfaces.md`, shared vocabulary and C1/C2.
- `docs/LoweredLibraryArchitecture.md`, semantic-input and target-admission sections, backend deliverables, implementation stages, evidence layers and open choices.
- The permitted three-document revision diff.

Inspection used read-only `git rev-parse`, `git show`, `git diff`, `cat`, `nl`, `sed` and `rg`. No files or Git state were changed. No builds, tests or subagents were run. The recorded 42-test result remains bounded admission evidence, not independently reproduced lowering or execution evidence. No current peer report or prompt was read.

## Problem, requirement provenance, and scope

The original authority, recorded in the DRAFT’s lines 7–12, requests an in-repository backend directory, a shared PostgreSQL/MongoDB/SQLite interface, version-sensitive selectors, unsupported-feature errors, GARNS fixtures and a logical database schema IR consumed by each backend.

The concrete problem is preserving shared source semantics across different database families while admitting supported features and refusing unsupported requirements. A shared IR must avoid making each backend invent its own interpretation, without assuming SQL storage for MongoDB.

The operator amendment explicitly allows an evolving initial IR. Neither a complete general IR nor implementation of the revised slice is required for this gate. PostgreSQL stored routines are an authorized future design consideration, not current implementation scope.

Authorized editable outputs are the design, brief and review/disposition documents under member `dev-docs/`. Backend/frontend code, fixture code, application schemas, dependencies, runtime drafts and database services are reference-only. This review made no changes.

No dependency or infrastructure prerequisite is proposed or necessary. The localized remedy for P2-3 is sufficient: define the type relationship at the existing Derived boundary and add a common rejection oracle. Implementing conversions, choosing native carriers or expanding the type system would be unnecessary scope growth.

The separately documented direct-insert reference-coverage defect remains outside scope. Its recorded impact is false unused-relation diagnostics for mutation targets; the suggested repair belongs at the effect-observation boundary. It does not demonstrably block this design gate.

## 1. Findings

### [P2-3] Derived initialization does not relate its expression type to the field type

**Location:** `dev-docs/BackendSchemaIRSlice.md`, lines 50–56 and 65–82; nominal-type rule at lines 13–14.

**Violated invariant:** A common typed schema contract must determine whether a derived expression can initialize its destination field. Different plugins must not invent different assignment, conversion or range-check semantics.

Default initialization explicitly requires a ConstantInteger **of the field type** at line 54. Derived initialization requires purity and same-resource references, but supplies no corresponding relationship between the expression’s `result_type` and the field’s `type`.

Expression validation does not close this gap: FieldValue relates its result to the referenced field, and AddChecked relates its operands to its own result. Neither relates the root expression to the field containing `Derived(expression)`.

**Reproduction:** Apply this mutation to the complete model at lines 90–108:

1. Add a concrete nominal type `Small = BoundedInteger(minimum=0, maximum=10)`, with its required identity/provenance.
2. Change only `rows.doubled.type` from I32 to Small.
3. Keep `initialization=Derived(sum)`, and retain the I32 `input` and `sum` expressions.

All references resolve. Both domains are concrete. AddChecked has matching I32 operands/result. The derivation is pure, acyclic and confined to `rows`. The destination remains required and nonnullable.

For `value=12`, the expression validly returns I32 value 24 under the specified arithmetic rule, while the destination field declares domain 0–10. The contract does not say whether common validation must reject this model, assignment performs another checked conversion, or some other behavior applies. The nominal-identity rule also leaves no authority for silently treating the two types as interchangeable.

**Impact:** Independent producers and consumers can disagree about common-model validity or introduce backend-dependent conversion failures. This affects the newly admitted bounded-integer slice itself; it is not a demand for future general-purpose typing or physical representation choices.

**Required correction:** State that a Derived root expression’s `result_type` must equal the destination field’s `type` by nominal ID in this initial slice, and that a mismatch is a common-model validation error before mapping/admission. If conversions are intended later, require a separately specified explicit node rather than implicit destination coercion.

**Closure/regression test:** Add document-level negative cases that:

- Change `doubled.type` to the narrower Small domain while retaining the I32 derivation.
- Change it to a distinct nominal type with the same numeric bounds.

All three plugins must reject both during common validation, before physical mapping. Preserve the existing positive model and its `12 → 24` and overflow oracles. No code implementation or database test is required for design closure.

## 2. Invariant analysis

The following attacks did not establish additional findings:

- **Cold Surface walkthrough:** The README exposes `backend(name).admit(profile, requirements)` and `describe()`, accurately limits them to pure capability admission, and links concrete construction examples. Registry names are `postgresql`, `mongodb` and `sqlite`. Backend/version are explicit; omitted options default to an empty tuple and relevant unknown configuration produces checks. Requirement context has explicit empty/absent defaults. The API acquires no owned resources requiring an inverse lifecycle operation. There is no new backend CLI requirement.
- **Operation-input completeness:** The original identical-input transaction counterexample no longer holds. Purpose and selected plans are explicit, unknown variants refuse, missing operation plans cannot imply independent writes, and cross-store atomicity cannot masquerade as a single-database transaction.
- **Three-backend participation:** All profiles implement the same admission protocol and vocabulary. MongoDB’s refusal of relational primitives is a legitimate result, not an abstraction failure.
- **Version dimensions:** Plugin, API, logical-model, artifact and engine versions remain distinct. Integer components preserve `17.10` versus `17.1`. Unsupported families and insufficient precision produce profile errors.
- **Admission versus readiness:** Known incompatibility errors and missing configuration checks remain distinct. Compilation/admission success is not a lowerer certificate. The revised evidence contract prevents a cached artifact or verified SQLite connection A from conferring readiness on replacement B.
- **Bounded IR:** Unknown formats, unresolved domains, unsupported variants, wrong-resource references and cycles refuse. Missing and null remain distinct; default and derived initialization are exclusive. The arithmetic oracle specifies exact checked addition rather than inheriting a vendor operator’s behavior. P2-3 is the remaining identified hole at the expression-to-field boundary.
- **Evidence claims:** The design and README accurately characterize fixture tests as semantic instantiation plus nominated capability probes. They do not claim automatic IR derivation, executable lowering or real enforcement.
- **C1/C2 compatibility:** Selected-plan input, offline target admission, structured backend programs, exact semantic identities and artifact assumptions align with the reference architecture. Its broader implementation gates do not become requirements for this bounded design review.
- **Scope provenance:** No code, dependency, service or infrastructure expansion is required by the revised design remediation. Stored-routine discussion remains an extension point with preserved caller semantics.

## 3. Risks and next action

Physical carriers, codecs, generated commands, runtime binding and real database enforcement remain future evidence obligations. The current scaffold cannot establish them, and the revised documents do not claim otherwise.

The next action is one bounded design correction: add the Derived destination-type rule and its two common negative conformance cases, then obtain a focused re-verdict at the revised exact tuple. No implementation or infrastructure expansion is needed.
