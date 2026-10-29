# ExpressionValues Core — Code review, remediation round 1

- **Object:** Gate 1 shared value core and first frontend adapters, `D:/projects/limbo/garns-wz/garns`
- **Revision:** `846bc89155516fdbe1b0e854d3e777df8a4764e3`
- **Remediation baseline:** `acac1b5734fd3d58f0ae4829bc81badb70a82f1f` (`HEAD^`)
- **Date:** 29 October 2026
- **Axis:** Code
- **Verdict:** **GO for Gate 1 only**

## Evidence

I am the fresh replacement Code reviewer for remediation round 1. I inherited and independently retraced both original Code findings. This review was read-only and peer-blind; I did not access the current State report.

HEAD checks at the beginning and end both returned exactly `846bc89155516fdbe1b0e854d3e777df8a4764e3`.

I cold-read the values API, then inspected the applicable repository instructions, review-loop skill, controlling design, implementation plan, design verdict, checkpoint, integration matrix, original Code report and merged remediation plan. I inspected the remediation diff and actual binding, evaluation, matching and selection call sites in both frontend routes.

Executed the permitted focused regression command with bytecode generation disabled:

```text
PYTHONPATH=tests ../.venv/Scripts/python.exe -m unittest test_values test_value_evaluator test_constant_arguments test_module_creation test_frontend test_specialization
```

**Result: 86 tests passed.** The committed remediation narrative records an earlier count of 84; the executed result above is the evidence for this review.

## Problem, requirement provenance, and scope

The operator requested immutable evaluated values and ordinary constant expression arguments, with shared binding, evaluation, identity and selection services established before broader declaration integration. The concrete problems inherited by this review were duplicated binding/selection ownership and list addition escaping the typed evaluation boundary.

The correction remains within the authorized values, frontend adapters, focused tests and development documents. It introduces no dependency installation, backend change, migrator work or infrastructure prerequisite. Extracting common algorithms behind representation adapters is a localized remedy supported by actual call sites.

The operator’s consolidation requirement is substantive, rather than an optional refactor inferred from a generated plan. The corrected initial service boundary meets this gate: both frontend routes invoke common scheduling, kind admission, recursive matching and specificity ordering, and representative reference declaration consumers use the binding owner. Full specialization, alias and substitution-context consolidation remain later-stage obligations; this verdict does not declare them complete.

## Cold-read API surface

The value constructors expose understandable immutable payloads and canonical identities. Exact integers exclude Boolean, strings validate and normalize Unicode, and lists require immutable tuple storage with recursive element identities.

The evaluator exposes lookup and optional expected-type inputs, and returns values or positioned `EvaluationError`. Its documented division between evaluation and resolver-owned failure classification remains clear.

The new shared APIs have bounded contracts:

- `bind_formals` owns positional arity and default scheduling.
- `accepts_kind` owns the shared admission table.
- `match_pattern` owns recursive traversal and repeated-capture consistency.
- `most_specific` returns undominated candidates.
- `constant_type_identity` recursively interprets frontend-provided type descriptions.

Representation-specific lookup, provenance, nominal compatibility and diagnostic publication remain in adapters. No new blocking public API defect was established.

## Prior-finding closure table

| Original finding | Status | Independently verified closure |
| --- | --- | --- |
| **Code P2-1 — Parallel binding and selection owners** | **Closed for Gate 1** | Both binding routes call `template_core.bind_formals` and `accepts_kind`. Both selection routes call `match_pattern` and `most_specific`. Recursive constant-type admission now has one owner in `values/types.py`. Actual call sites and passing instrumented tests establish ownership beyond equivalent outputs. |
| **Code P2-2 — Unsupported list addition escapes typed evaluation** | **Closed** | The evaluator rejects a list left operand before host addition. `[1]+[2]` and `[1]+1` are exercised through positioned evaluator tests and both frontend consumers. The permitted suite passes without the former raw `TypeError`. |

### P2-1 retrace

The original counterexample entered independent arity/default loops through `templates.apply` and `CreationBinder.bind`. Those entry points now delegate scheduling to the same function:

- `garns/frontend/templates.py:216`
- `garns/frontend/creation_binding.py:376`

The callbacks retain representation-specific environments, resolution and provenance, but no longer independently traverse formal/default positions.

Parameter-kind admission reaches `template_core.accepts_kind` from `templates.matches_kind` and `CreationBinder.check_kind`. Candidate representation checks translate objects into the shared kind vocabulary and retain supported-route checks.

The former duplicated recursive constant-type mapping is replaced by `values.types.constant_type_identity`, called by `constant_values.value_type_identity` and `CreationBinder.constant_parameter_type`.

Selection ownership is also executable:

- Reference unification delegates to `match_pattern` at `specialization.py:65`; candidate matching delegates at `creation_selection.py:250`.
- Reference ordering delegates to `most_specific` at `specialization.py:216`; candidate ordering delegates at `creation_selection.py:95`.

The tests instrument these owners across both entry points, exercise a supported specialization, and exercise intent/record consumers through the reference route. Default, captured forwarding and dependent type constraints are also exercised. This satisfies the bounded initial consolidation requested by the original finding.

### P2-2 retrace

The original source counterexample was:

```garns
module M<value V: list<Integer>> {}
export create M<[1] + [2]> as x
```

At the corrected `+` dispatch in `garns/values/evaluator.py`, the first operand is a `ListValue`, so evaluation raises `EvaluationError(OPERAND_TYPE, ...)` before executing Python addition. `evaluate` supplies the source origin. Scalar-left mismatches retain the value classes’ existing typed operand checks.

The direct evaluator regression asserts positioned failures for both list-plus-list and list-plus-scalar. The frontend regression runs both source expressions through Resolver and candidate creation, asserting diagnostics and excluding Resolver `E_INTERNAL`. Inspection confirms both adapters catch the resulting typed error.

## Changed-range analysis

The correction changes shared interfaces and call graphs, justifying fresh replacement reviewers.

- **`template_core.py`:** Extracts substantive scheduling, capture traversal and ordering algorithms. Both adapters actually call them.
- **`values/types.py` and constant adapters:** Centralize recursive supported type identities. Expected types now reach explicit/default list evaluation through accumulated binding environments.
- **`templates.py`:** Retains value syntax until its formal and expected type are available, then delegates positional binding.
- **`creation_binding.py`:** Resolves value constraints against accumulated/enclosing bindings and delegates scheduling and kind admission.
- **Both selection adapters:** Replace local recursive matching and dominance loops with shared owners while retaining representation and diagnostic behavior.
- **Evaluator:** Adds narrow operand dispatch instead of broadly catching host exceptions.
- **Tests:** Cover the inherited counterexamples, expected empty/nested lists, dependent constraints, defaults, forwarding, shared call sites and representative declaration consumers.
- **Documentation:** Adds a concrete ownership matrix and explicitly preserves later-stage limitations.

I found no additional concrete P0–P3 defect in these changed ranges.

## Invariant analysis

- **Value identity:** Scalar validation, NFC normalization, exact integer identity and recursive ordered list keys remain intact.
- **Typed evaluation failure:** The original list-addition escape is corrected without introducing a broad exception-to-candidate-rejection conversion.
- **Binding ownership:** Positional scheduling and shared kind admission have identifiable common owners.
- **Selection ownership:** Recursive matching, repeated-capture consistency and maximal-specific ordering have identifiable common owners.
- **Expected-type flow:** Explicit/default list expressions receive expected identities, including preceding and enclosing type bindings in the covered cases.
- **Compatibility:** The permitted frontend, module creation and specialization regressions pass. Parser code is unchanged by this remediation; existing reference/generic parsing regressions continue to pass.
- **Scope:** All-family specialization, general aliases and complete context/identity consolidation remain unimplemented obligations. Passing this checkpoint does not waive them.

## Findings and root classification

No open findings remain on the Code axis.

- Original architectural root **Code P2-1:** closed for this gate.
- Original nonarchitectural root **Code P2-2:** closed.
- **New architectural roots:** 0.
- **New nonarchitectural roots:** 0.

## Risks and next action

Proceed to the next authorized implementation stage while preserving these shared owners. Later adapters must extend the common mechanisms rather than copy their algorithms.

Gate 2 must review complete candidate/context and alias behavior, including failure boundaries and speculative isolation. This report accepts the initial shared core and first adapters only; it is not acceptance of the complete expression-values implementation.
