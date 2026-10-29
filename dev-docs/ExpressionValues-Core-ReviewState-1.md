# ExpressionValues Core — State Review, Remediation Round 1

- **Object:** Shared values/evaluator and first binding/selection adapters.
- **Repository:** `D:/projects/limbo/garns-wz/garns`
- **Reviewed tuple:** `846bc89155516fdbe1b0e854d3e777df8a4764e3`
- **Previous checkpoint:** `acac1b5734fd3d58f0ae4829bc81badb70a82f1f`
- **Date:** 29 October 2026.
- **Axis:** State.
- **Verdict:** **GO for Gate 1 only.**
- **Integrity:** HEAD matched the reviewed tuple at both start and end. Read-only and peer-blind. No current peer report consulted.

## Evidence

Read the reviewer mandate, repository instructions, review-loop skill, accepted design verdict, controlling design and implementation plan, checkpoint, integration matrix, remediation plan and original State report.

Inspected the changed evaluator, constant-type admission service, shared template algorithms, both binding adapters and selection adapters. Retraced every original State counterexample against the corrected call graph. Inspected immutable values and candidate probe lifecycle.

Ran the complete permitted regression group without bytecode writes:

```text
PYTHONPATH=tests ../.venv/Scripts/python.exe -B -m unittest
  test_values test_value_evaluator test_constant_arguments
  test_module_creation test_frontend test_specialization

Ran 86 tests in 14.676s
OK
```

The updated integration tests exercise both reference resolution and standalone candidate creation. Additional executable probes were outside the permitted command list and were not run. Cases without explicit fixtures below were assessed by source tracing.

## Problem, requirement provenance, and scope

The operator authorized implementation of immutable expression values with shared binding, evaluation, identity and selection services, followed by this first review before broader integration.

The observed problems were concrete: unsupported list addition escaped as a Python exception, both adapters discarded expected list types, and candidate constraint resolution discarded preceding and captured bindings. The correction addresses these problems directly. Shared scheduling and matching extraction also implements the operator’s consolidation requirement within the existing frontend boundary.

Changed components remain within authorized core code, frontend adapters, tests and development documentation. No dependency, backend, migrator or infrastructure change was introduced. No unsupported prerequisite or unauthorized expansion was established.

Full declaration-family integration, generalized aliases and the complete substitution-context mechanism remain later-stage deliverables. This verdict does not accept those deferred outcomes.

## Prior-finding closure table

As the fresh replacement State reviewer, I inherited and independently retraced all three original findings.

| Original finding | Retrace and regression evidence | Disposition |
| --- | --- | --- |
| **P2-1 — List addition escapes as an untyped Python exception** | `garns/values/evaluator.py:81–84` now rejects a non-scalar left operand with `EvaluationError`. Direct evaluator tests cover `[1]+[2]` and `[1]+1`, asserting an origin. Both-adapter tests cover the same expressions. Existing integer/string success cases pass. Scalar-left mismatches continue through the value classes’ typed operand checks. | **Closed** |
| **P2-2 — Expected types omitted for empty lists and defaults** | `garns/frontend/templates.py:149–165` retains value syntax until binding and resolves its expected type first. `garns/frontend/creation_binding.py:353–364` does the corresponding candidate operation. Both routes pass explicit `[]`, default `[]` and nested `[[],[]]`. Recursive expected-type propagation is present in `garns/values/evaluator.py:56–71`; genuinely untyped `[]` still raises a positioned error. Mixed lists fail in both consumers. Nested defaults use the same binding and recursive evaluation path, although they lack a separate fixture. | **Closed** |
| **P2-3 — Candidate constraints discard preceding/captured bindings** | `CreationBinder.bind` creates the accumulated environment at line 356 and passes it to expected-type resolution and `check_kind`; `constant_parameter_type` resolves the formal constraint in that environment at line 402. Both-route tests pass `M<Integer,1>`, `M<Text,"x">`, `list<T>`, a dependent default, and nested `list<T>` capturing an outer type parameter. Wrong scalar/list kinds are rejected by evaluator expected-type checking or the final identity comparison at lines 456–458. | **Closed** |

The tests and source trace establish the original remedies without relying on the implementer’s closure claims.

## Concrete findings

**No new P0, P1, P2 or P3 finding established.**

There are no new architectural or nonarchitectural root causes to add to the remediation-cap ledger.

## Changed-range analysis

**Evaluator:** The addition guard is localized. It prevents the original host exception while preserving typed errors from supported scalar operations. It does not broadly catch unexpected implementation exceptions.

**Expected-type admission:** `values.types.constant_type_identity` centralizes recursive supported constant-type recognition. Both consumers adapt their existing type representations to it. Expected types now reach evaluation before empty literals need inference.

**Binding adapters:** Explicit expression syntax remains associated with its formal. Defaults resolve after preceding bindings have been installed. Candidate constraints retain the enclosing environment through the same accumulated binding chain.

**Shared template core:** `bind_formals` owns positional arity and default scheduling. `match_pattern` owns recursive traversal and repeated-capture consistency. `most_specific` selects undominated candidates rather than depending on declaration order. Representation-specific resolution remains in adapters. Inspected call sites and passing instrumentation tests demonstrate that both routes invoke these owners.

**Selection and speculative effects:** The matching extraction preserves candidate-local capture dictionaries, deferred-member handling and probe ownership. Candidate reference buffering, rejection cleanup and provenance-tail cleanup remain intact. No changed-range leakage path was established.

## Cold-read API surface

The new internal service interfaces state their responsibilities and defaults clearly:

- `bind_formals` accepts adapter callbacks for defaults, binding and diagnostics.
- `match_pattern` exposes optional variable admission and special handling with explicit defaults.
- `most_specific` exposes an optional pattern extractor.
- `constant_type_identity` consumes a representation adapter.
- `evaluate` retains optional expected-type context and typed failures.

No new public command family or lifecycle operation is introduced. No concrete surface defect was established.

## Invariant analysis

**Canonical identity and immutability:** Scalar normalization and recursive list canonical keys remain unchanged. Expected list typing supplies resolved element identity rather than guessing from an empty payload. Explicit and default literals construct the same value representation. Frozen payloads and tuple-backed list contents remain intact.

**Defaults and captures:** Evaluation occurs at the appropriate binding step. Preceding formal bindings are available to constraint resolution, while explicit argument expressions retain caller lookup scope. Defaults receive the accumulated declaration binding environment.

**Typed failures:** The original unsupported list operation now reaches the typed error channel. Wrong expected scalar/list kinds fail through explicit identity checks. No newly introduced broad host-exception conversion was found.

**Pending propagation:** The reference route retains dependent expressions rather than inventing concrete values. Complete pending-expression discharge and parity across all contexts remain acknowledged later-stage work. The correction does not establish completion of that work.

**SFINAE and body boundaries:** Existing probe barriers and transient reference ownership remain present. This gate does not prove the complete accepted direct/alias/nested failure-boundary matrix; that belongs to the declared specialization/context integration gate. No new concrete violation was established in this remediation.

**Reproducibility and preservation:** The exact tuple remained stable. All 86 permitted tests passed. No reviewed files or repository state were modified.

## Risks and next action

Proceed to the next implementation stage under the accepted design. Preserve the shared owners when adding declaration consumers, and require the later gate to exercise pending-expression discharge, alias transparency, selected-body barriers and candidate failure provenance.

This **GO** closes the three original State findings and accepts only the corrected Gate 1 core and first adapters at `846bc89155516fdbe1b0e854d3e777df8a4764e3`.
