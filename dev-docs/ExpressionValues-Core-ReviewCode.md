# ExpressionValues Core — Code review

- **Object:** Gate 1 implementation checkpoint, `D:/projects/limbo/garns-wz/garns`
- **Revision:** `acac1b5734fd3d58f0ae4829bc81badb70a82f1f`
- **Baseline:** preceding commit, `acac1b5^`
- **Date:** 29 October 2026
- **Axis:** Code
- **Verdict:** **NO-GO**

## Evidence

Verified HEAD at the beginning and end; both checks returned the exact revision above.

Read the values API before the controlling design and implementation documents. Inspected the complete implementation diff, both binding routes, both specialization implementations, evaluator integration, diagnostics, and focused tests. Read the applicable repository instructions and review-loop skill. This review was read-only and peer-blind; no current-round State report was accessed.

Executed the permitted focused test command with bytecode generation disabled:

```text
PYTHONPATH=tests ../.venv/Scripts/python.exe -m unittest test_values test_value_evaluator test_constant_arguments test_module_creation test_frontend test_specialization
```

**Result: 81 tests passed.** Counterexamples below are established by code-path inspection; they were not added to or executed through an unauthorized test harness.

## Problem, requirement provenance, and scope

The requested outcome is an immutable constant-value core and its first frontend adapters, under an operator-mandated shared binding/evaluation/identity/alias/selection architecture. Existing arguments were largely reference-oriented; this slice adds ordinary expression arguments and evaluated constant identities.

The changes remain within authorized grammar, parser, frontend, values, tests, and development documentation. No dependency installation, backend modification, migrator work, or infrastructure prerequisite was introduced. Using standard immutable dataclasses and a localized whitelist evaluator is supported by the inspected implementation and passing tests.

Full all-kind specialization and alias syntax are explicitly deferred and are not findings. Gate 1 nevertheless has an explicit architectural acceptance condition: an initial shared binding/selection route and representative consumers must exist before expansion. Deferring that prerequisite until after this gate contradicts the gate’s purpose; it is not a demand to finish every declaration family now.

## Cold-read API surface

The public module exposes `ValueKind`, `Value`, `StringValue`, `IntegerValue`, `ListValue`, `EvaluationErrorCode`, and `EvaluationError`. Scalar payload names, immutable tuple storage, normalization, and canonical keys are readily understandable. Exact integer construction excludes Boolean. List identity recursively records element type and ordered contents.

The evaluator accepts positioned syntax, a lookup callback, and optional expected type. Lookup ownership and the distinction between dependent/runtime/unsupported failures are documented clearly.

The principal surface defect is that the evaluator’s apparent typed-error boundary is incomplete: a valid expression containing an unsupported operand combination can escape as a raw Python exception, as detailed below.

## Findings

### P2-1 — Gate 1 still has parallel binding and selection owners

**Locations:**

- `garns/frontend/templates.py:147`, `apply`
- `garns/frontend/creation_binding.py:340`, `CreationBinder.bind`
- `garns/frontend/creation_binding.py:400`, `CreationBinder.check_kind`
- `garns/frontend/creation_binding.py:467`, `CreationBinder.select`
- `garns/frontend/specialization.py`, reference-model selection
- `garns/frontend/creation_selection.py`, candidate-model selection
- `dev-docs/ExpressionValues-Core-Checkpoint.md:23`
- Controlling gate: `dev-docs/ExpressionValues-ImplementationPlan-DRAFT.md:163–167`

**Violated invariant:** The first gate must establish actual shared binding/selection ownership before broader integration. Node adapters supply representation and declaration structure; they must not independently own overlapping algorithms.

**Counterexample / call sequence:** The same module application enters `templates.apply` through Resolver/check, where arity, defaults, parameter kinds, constraints, environment construction, and selection are performed locally. Candidate creation instead enters `CreationBinder.bind`, repeats arity/default/kind/environment processing, and selects through `SpecializationSelector`. Only values and evaluation are shared.

The new value-type check in `CreationBinder.check_kind` further implements its own recursive mapping from `TypeValue` to value identity, whereas the reference route uses `compatible` and `constant_values.type_ref`. These are concrete independent policy owners, not merely different containers passed into a common service.

The integration document names required ownership but does not identify an implemented common binding/selection owner. The checkpoint explicitly moves shared binding/context identity services to “next stages after this gate.”

**Impact:** Passing this gate would permit expansion while the architectural condition it was introduced to enforce remains unmet. Further declaration adapters would inherit two binding/selection policies, with parity dependent on duplicated corrections and tests.

**Required correction:** Establish a bounded shared binding/selection service for the initial supported slice, with representation-specific adapters for both routes. Supply an actual ownership/call-site matrix and two representative declaration consumers. Existing unsupported families may remain unsupported.

**Closure tests:** Demonstrate both supported entry points calling the same arity/default/kind and selection owners. Add representative cross-consumer checks for canonical value arguments, default/forwarding behavior, wrong-kind rejection, and a supported selection case. Inspect call sites as well as test outputs.

### P2-2 — Unsupported list addition escapes the typed evaluation boundary

**Location:** `garns/values/evaluator.py:82`, the unconditional `value = value + right`.

**Violated invariant:** Unsupported operations and invalid operand kinds must produce a positioned `EvaluationError`, allowing resolvers to issue resolution diagnostics. Host exceptions are not language-level evaluation results.

**Counterexample:**

```garns
module M<value V: list<Integer>> {}
export create M<[1] + [2]> as x
```

The grammar accepts lists and ordinary `+` expressions. `_evaluate` evaluates each operand to `ListValue`, then executes Python addition. `ListValue` has no `__add__`; Python raises `TypeError`. `evaluate` catches only `EvaluationError`, and both frontend constant adapters likewise catch only that type.

The same failure can be reproduced at the evaluator API using a positioned `sum` node whose operands are two nonempty list literals.

**Impact:** An invalid source argument escapes the intended diagnostic protocol. The check CLI reports `E_INTERNAL` through its broad exception handler; direct Resolver/candidate consumers can receive an uncaught host exception. The evaluator does not attach the source origin.

**Required correction:** Dispatch `+` only for supported scalar operand categories and raise a typed operand/unsupported error for lists and other unsupported categories. Preserve the existing specific typed mismatch behavior. Do not broadly convert unexpected implementation exceptions into candidate nonviability.

**Closure tests:** Add evaluator tests for list-plus-list and list-plus-scalar, asserting `EvaluationError` and a populated origin. Exercise the corresponding argument through both frontend routes and assert ordinary positioned resolution diagnostics without host exceptions or `E_INTERNAL`.

## Invariant analysis

- **Unicode and scalar identity:** Construction rejects prohibited code points and surrogates, applies NFC, and renormalizes concatenation. Scalar equality/hash behavior is consistent with the implemented canonical payloads.
- **Integer identity:** Exact integer storage excludes Boolean; supported arithmetic preserves integer values.
- **List identity:** Immutable tuple payloads, ordered recursive canonical keys, and homogeneous supported element identities are present.
- **Evaluator safety:** The implementation uses explicit syntax dispatch and does not invoke host evaluation. Its error boundary is incomplete under P2-2.
- **Shared ownership:** Values and AST evaluation have identifiable common owners. Binding and selection do not yet satisfy Gate 1, under P2-1.
- **Parser compatibility:** Bare argument references are canonicalized before ambiguity rejection. Existing reference and nested generic tests pass. The focused suite does not constitute comprehensive delimiter/operator ambiguity coverage.
- **Deferrals:** Typed-empty-list adapter integration, retained dependent-expression integration, and full all-kind specialization/aliases remain incomplete as disclosed. This report does not treat their final implementation as a prerequisite to this first-slice review.

## Risks and next action

Remediate P2-1 and P2-2 before expanding integration across declaration kinds. Keep the checkpoint explicitly incomplete and retain the existing focused regression suite.

No P0 or P1 finding was identified. Both P2 findings remain open. A corrected shared ownership interface changes the reviewed call graph and should receive the review-loop treatment required for that architectural revision.
