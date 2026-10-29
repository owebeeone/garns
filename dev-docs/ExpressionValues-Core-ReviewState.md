# ExpressionValues Core — State Review

- **Object:** First values/evaluator/parser and constant-binding adapter checkpoint.
- **Repository:** `D:/projects/limbo/garns-wz/garns`
- **Baseline:** `acac1b5734fd3d58f0ae4829bc81badb70a82f1f`, compared with its preceding commit.
- **Date:** 29 October 2026.
- **Axis:** State.
- **Verdict:** **NO-GO**.
- **Integrity:** HEAD matched the exact tuple at both start and end. Read-only and peer-blind; no current Code report consulted.

## Evidence

Inspected the changed value library, evaluator, parser integration, both binding adapters, reference identity and dereferencing, candidate selection/probe state, checkpoint, integration map, accepted design/verdict and implementation plan.

Ran the permitted regression group with bytecode writes disabled:

```text
PYTHONPATH=tests ../.venv/Scripts/python.exe -B -m unittest
  test_values test_value_evaluator test_constant_arguments
  test_module_creation test_frontend test_specialization

Ran 81 tests in 13.872s
OK
```

The counterexamples below are established by source tracing; additional executable probes were outside the permitted command list and were not run.

## Problem, requirement provenance, and scope

The authorized outcome is a shared immutable value/evaluation foundation supporting ordinary expression arguments, with staged consolidation before expansion across declaration kinds. The concrete problem is that values, binding identity and substitution behavior must agree between the existing reference frontend and candidate creation route.

This checkpoint remains explicitly incomplete. General specialization/alias syntax and all-family implementation are deferred and are not findings. No dependency, backend, migrator or infrastructure changes were introduced or are necessary to address the findings.

The selected localized approach—shared value objects and evaluator with initial adapters—is within scope. However, the adapters currently discard type context needed by the new evaluator, and the evaluator exposes an unsupported source operation as a host exception. These are defects in the delivered slice, rather than demands for completion of deferred families.

## Concrete findings

### P2-1 — List addition escapes as an untyped Python exception

**Location:** `garns/values/evaluator.py:81–82`; `garns/values/__init__.py:ListValue`.

**Violated invariant:** Unsupported or ill-typed source operations must produce positioned `EvaluationError`; source errors must not escape as unexpected implementation exceptions.

**Counterexample:** Evaluate `[1] + [2]`, or use:

```garns
module M<value V:list<Integer>> {}
export create M<[1] + [2]> as x
```

Both operands successfully evaluate to `ListValue`. The unconditional `value + right` then invokes Python addition, but `ListValue` has no addition implementation. Python raises `TypeError`. Neither `evaluate()` nor either adapter catches that exception.

**Impact:** A validly parsed but unsupported constant expression bypasses the promised typed diagnostic channel in both frontend routes. Depending on the outer entry point, this becomes a crash or a generic internal failure rather than a positioned source diagnostic.

**Required correction:** Explicitly dispatch supported operator/kind pairs and raise `EvaluationError` for unsupported pairs. Do not broadly convert unexpected host exceptions into source errors.

**Closure test:** Evaluate `[1]+[2]` and `[1]+1` directly and through both argument adapters. Assert a positioned typed error and no raw `TypeError`; retain successful integer and string addition.

### P2-2 — Binding adapters omit expected types, rejecting typed empty list arguments and defaults

**Location:** `garns/frontend/constant_values.py:22–29`; `garns/frontend/creation_binding.py:50–67`; argument formation in `garns/frontend/templates.py:71–73` and `garns/frontend/creation_binding.py:bind`.

**Violated invariant:** An empty list is valid when the resolved expected element type is available. Defaults and explicit arguments must use the same value/type rules.

**Counterexamples:**

```garns
module M<value V:list<Integer>> {}
export create M<[]> as x
```

```garns
module M<value V:list<Integer> = []> {}
export create M as x
```

The evaluator already accepts `[]` with `expected_type=('list', ValueKind.INTEGER)`. Both adapters instead call `evaluate(node, lookup)` without expected type. Evaluation therefore raises `INVALID_VALUE` before either binder checks the formal constraint.

**Impact:** The new list support rejects source arguments and defaults whose types are already determined by their formals. Nested typed empty lists suffer the same loss of context.

**Required correction:** Resolve the applicable formal value type in its captured/current binding environment and supply that expected identity during evaluation. Argument preparation must preserve the relationship between each expression and its formal; later validation cannot recover an empty literal that has already failed evaluation.

**Closure test:** Through both routes, accept explicit and default `[]` for `list<Integer>` and nested empty lists under an explicit nested list type. Verify identical canonical values for explicit/default forms, rejection of mixed element kinds, and a positioned inference error for genuinely untyped `[]`.

### P2-3 — Candidate value constraints discard bindings of preceding type parameters

**Location:** `garns/frontend/creation_binding.py:440–441`, with its caller in `CreationBinder.bind`.

**Violated invariant:** Formal constraints must resolve in the declaration/capture environment augmented by preceding argument bindings.

**Counterexample:**

```garns
module M<type T, value V:T> {}
export create M<Integer, 1> as x
```

`bind()` has already bound `T` to `Integer` before checking `V`. However, `check_kind()` resolves `V`’s constraint using a newly empty `BindingEnvironment()`. Resolving `T` reaches the parameter lookup branch, where `environment.lookup(symbol)` fails and produces `unresolved enclosing argument: T`.

The same problem affects `list<T>` constraints and captured outer type parameters.

**Impact:** Candidate creation rejects well-typed value arguments whenever their declared type depends on an available generic binding. This undermines forwarding/default integration and creates route-dependent behavior.

**Required correction:** Pass the current binding environment into value-kind/type checking, including already bound formals and enclosing captures. Resolve the constraint in that environment instead of constructing an empty one.

**Closure test:** Candidate creation must accept `M<Integer,1>` and `M<Text,"x">`, reject the corresponding mismatched values, support `value V:list<T>`, and preserve the same behavior for defaults and captured outer parameters.

## Invariant analysis

**Canonical identity:** The closed scalar values normalize strings and separate integer/string identities. Lists include recursive element identity and ordered item identities. The inspected equality/hash definitions agree for the supported concrete value classes. Candidate arguments use `canonical_key`, while reference symbols derive constant UIDs from that key. No concrete identity collision was established.

**Mutability:** Scalar payloads are immutable Python primitives; list payloads require tuples and validated recursive type identities. The existing immutability tests pass. No ordinary payload mutation path was established.

**Pending propagation:** The evaluator distinguishes `DEPENDENT`. The reference adapter turns it into a dependent reference retaining the authored node and environment; the candidate adapter instead routes it through substitution failure. The reference dereferencer does not itself reevaluate pending constant nodes. Complete pending forwarding and later discharge therefore remain unproven and must be addressed before expansion, as the checkpoint already acknowledges.

**Typed failures:** P2-1 violates the typed failure contract. Both adapters also lose the evaluator’s more precise expression origin when reporting against their enclosing argument/creation node; this review does not elevate that additional precision limitation into a separate finding.

**Candidate/body boundaries and speculative state:** Existing candidate reference buffering and provenance cleanup remain present. The new candidate evaluator classifies every non-`UNSUPPORTED` evaluation error through `substitution_failure`, without carrying causal dependency information. No additional end-to-end fallback counterexample was established within the permitted probes. This seam needs explicit dependent/nondependent and selected-body regression coverage before wider integration; passing the current suite does not establish the accepted boundary matrix.

**Defaults and arguments:** P2-2 and P2-3 expose missing type/environment flow. Current tests establish simple concrete integer/string arguments, but do not establish typed empty lists or dependent formal types.

**Reproducibility and preservation:** The exact commit remained stable throughout review. All 81 permitted tests passed. No files, dependencies or repository state were modified.

## Risks and next action

Resolve P2-1, P2-2 and P2-3 before expanding the adapters across declaration kinds. Add focused regressions at the evaluator and both consumer boundaries, then repeat the gate against a new exact tuple.

I pre-commit to GO on a revision that resolves **P2-1, P2-2 and P2-3** as specified, provided the corrections introduce no new blocking defects.
