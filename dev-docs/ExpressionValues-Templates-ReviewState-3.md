# ExpressionValues Templates Gate 2 — STATE-AXIS REVIEW, REMEDIATION ROUND 3

**Review object:** Gate 2 specialization/context and alias integration at `7113596d35f5dce4667ba2a5b9834f0aa611f119`, including `dev-docs/ExpressionValues-Templates-Checkpoint.md`. Operator-authorized third local-only correction; implementation checkpoint, not final acceptance.

**Baseline:** `D:\projects\limbo\garns-wz\garns` — `7113596d35f5dce4667ba2a5b9834f0aa611f119`. Correction inspected against stopped-state commit `792ffd0`, whose source baseline equals `bd6244e70260958b2717e9abb63afe59c02839c3`. Sources were read through inspection commands and committed diffs. HEAD matched the supplied tuple at start and completion. Final diff against HEAD for implementation, tests and controlling drafts was empty.

**Date:** 29 October 2026.

**Axis:** State — binding identity, speculative isolation, causal dependency classification and fail-closed diagnostics. Independent, adversarial, read-only continuation by the originating round-2 State reviewer. No current peer report was accessed. Filed verbatim by the lane owner.

**Verdict: NO-GO** — State P2-7’s originating counterexamples are corrected, but one new local P2 finding blocks Gate 2. No new architectural root was established. No fourth remediation round is authorized.

---

## 0. Evidence base

Read the complete round-3 State prompt, merged remediation plan, filed round-2 reports and historical Code evidence addendum. Retained the prior review’s controlling-document and repository-instruction context.

Inspected the correction range `792ffd0..7113596d35f5dce4667ba2a5b9834f0aa611f119`, particularly:

- `garns/values/evaluator.py:64–81` and `125–154`: early list expected-type checks, lookup/evidence callbacks, child validation, inferred expectations and deferred empty-list inference.
- `garns/frontend/resolver.py:524–532`: final method-reference construction and receiver registration.
- `tests/test_generic_declarations.py:291–315`: constant-alias and unknown-name regressions, source-order permutations and contextual empty-list controls.
- Updated implementation-plan and Gate 2 checkpoint status.
- Existing candidate-token rejection and selected-body boundaries in `substitution_context.py` and `creation_probe.py`.
- Normative nondependent-error requirements in `ExpressionValues-DRAFT.md`, particularly lines 142–143, 256–258 and 284–285.

Executed the authorized focused command:

```powershell
$env:PYTHONPATH='tests'
../.venv/Scripts/python.exe -B -m unittest test_generic_declarations test_values test_value_evaluator test_constant_arguments test_module_creation test_frontend test_specialization test_postgresql_probe test_creation_sfinae test_protocols test_references
```

Result: **190 tests passed in 70.510 seconds**. This includes the complete reference group and retained prior State closure fixtures.

Executed additional no-write, in-memory parser/Resolver/collector/creation probes for:

- Constant-alias and unknown-name list elements in both declaration orders.
- Dependent failure preceding an independent malformed sibling, and the reversed element order.
- Valid list literals against substituted non-list expected types.
- Genuinely substituted heterogeneous lists and operand failures.

No writes, installations, Git mutations, database operations or backend operations occurred.

## Problem, requirement provenance, and scope

The operator originally authorized common expression-value, binding, specialization, substitution and alias services on main, with staged reviews. After Gate 2 stopped, the operator explicitly authorized a third local-only correction for State P2-7 and Code P2-4, reviews and another full test run.

The concrete State problem was that the newly introduced list validator treated every identifier as dependent without consulting resolved causal evidence. The correction uses the existing evaluator and lookup/evidence callbacks, which is a supported localized route within the authorized value/frontend/test/document boundary.

The receiver correction likewise remains localized: the final returned reference is constructed before its receiver association is registered.

No dependency, infrastructure, naming-scope, migrator or backend change was introduced or demonstrated necessary. The passing focused suite and independent probes establish feasibility through existing entry points. The new defect below concerns traversal of the corrected list validator; it does not require a new evaluator, service or selection architecture.

Gate 3 inventory, visitor, documentation and broader acceptance obligations remain separate. P2-8 concerns a needed candidate default and the hard classification of an independent malformed expression, expressly required at Gate 2.

## 1. Findings

### [P2-8] List validation stops at a dependent child before checking independent malformed siblings

**Root classification:** Local.

**Location:** `garns/values/evaluator.py:137–141`, especially:

```python
evaluated.append((child, _validate_independent_subtrees(child, lookup, dependence)))
```

The recursive child-validation loop propagates the first dependent `EvaluationError` immediately, before visiting subsequent siblings.

**Violated invariant:** Malformed nondependent definitions remain hard diagnostics during candidate-interface checking. A preceding substituted failure must not prevent the independent-subtree validation introduced specifically to preserve that boundary.

**Reproduction:**

```garns
alias Choose<type T,value V:Integer> = T;
specialize<type T,value V:Integer,
           value W:T=[V+"x",1+"x"]>
    alias Choose<list<T>,V> = T;
module M {
    public record Row {item:Choose<list<Integer>,1>}
}
export create M as x
```

The specialization deduces `T=Integer` and `V=1`. Its needed list default is checked against substituted `Integer`, entering the independent-validation path. The first element’s operand mismatch depends on `V`; the second element, `1+"x"`, is malformed independently of every substitution.

Observed in both primary/specialization declaration orders:

```text
Resolver diagnostics: []
Standalone creation error diagnostics: []
Resolver candidate rejection records: 2
Standalone candidate rejection records: 1
```

Both routes silently retain the primary.

Reverse the elements:

```garns
value W:T=[1+"x",V+"x"]
```

Both routes instead produce hard errors:

```text
Resolver:
E_CONSTANT_OPERAND_TYPE: expected IntegerValue

Standalone creation:
DiagnosticCode.RESOLUTION: expected IntegerValue
```

Additional controls:

- `[V+"x"]` remains a legitimate dependent candidate rejection.
- `[V,1+"x"]` produces the required hard independent error.
- The original `[One,"x"]`, `[1,TextValue]` and unknown-element counterexamples now produce hard errors.

**Failure sequence:**

1. The substituted non-list expected type activates `_validate_independent_subtrees`.
2. Validation enters the first child, `V+"x"`.
3. Ordinary evaluation attaches `V`’s candidate-token evidence to its operand error.
4. The error exits the child loop immediately.
5. The independent malformed sibling `1+"x"` is never visited.
6. The adapters classify the propagated dependent error as candidate rejection.
7. Selection falls back silently.

**Impact:** Independent malformed candidate defaults can still be hidden by an earlier dependent failure. Swapping list elements changes whether an invalid nondependent expression is diagnosed. The corrected validator therefore does not preserve its claimed fail-closed boundary.

**Required correction:** While validating independent list formation, retain dependent child failures long enough to inspect remaining siblings for independent hard failures. Preserve hard propagation of independent and unsupported failures, contextual empty-list handling and existing causal tokens. Continue using the shared evaluator.

**Closure/regression test:** Run the exact program and reversed elements through both routes and both declaration orders; require hard diagnostics for the independent `1+"x"` in every case. Retain candidate fallback for `[V+"x"]`, `[V,"x"]`, `[]` and `[1]` under the corresponding dependent expectations, and retain the original constant-alias/unknown-name hard-error regressions.

This is a local control-flow omission in the newly corrected helper. The existing evaluator, lookup contract and candidate-token design can represent the required result; no architectural root is established.

## 2. Invariant analysis

### Complete prior-finding closure table

Closures concern the originating counterexamples and retained regressions, independently executed in the current focused gate.

| State finding | Disposition | Evidence |
| --- | --- | --- |
| P2-1: captured member keys omit selected owner | Closed | Captured and parameterized owner regression passes. Distinct component allocations differ; repeated references and same-owner aliases agree. No owner-key code changed in this correction. |
| P2-2: enclosing-expression dependence suppresses independent failures | Closed for originating counterexamples | `V+(1+"x")` in both declaration orders, literal-only `Bad<T>` forwarding and nested-token controls pass. P2-8 is a separate omission in traversal of the new list-validation path. |
| P2-3: candidate defaults bypass expected-type binding | Closed for originating counterexamples | Typed empty defaults succeed, independent wrong-type defaults remain hard, and needed/unused dependent-default fixtures pass. |
| P2-4: specialized alias recursion precedes guarding | Closed | Direct, indirect and growing alias cycles retain typed diagnostics; finite chains succeed. No host recursion exception occurred in the executed fixtures. |
| P2-5: rejection reasons discarded | Closed | No-primary diagnostics retain the missing-member reason, and separate applications remain distinguishable. |
| P2-6: early list checks discard expected-type evidence | Closed for originating counterexamples | Needed `[]` and `[1]` defaults against substituted `Integer` reject candidates; valid list substitutions succeed; independent expected mismatches remain hard. |
| P2-7: every list reference treated as dependent | Closed for originating counterexamples | Exact constant-alias and unknown-element regressions pass in both declaration orders and routes, including leading empty-list variants. Independent probes confirmed hard errors for `[One,"x"]`, `[1,TextValue]`, `[Unknown]` and `[[],Unknown]`. |

### Changed-range analysis

The validator now receives the ordinary lookup and causal-evidence callbacks. References are evaluated through the same evaluator rather than declared dependent merely because they contain names. This corrects P2-7.

Its handling of empty lists defers only the contextual inference failure while continuing through siblings. The executed `[[],[]]` controls succeed for both candidate fallback and a valid nested-list substitution. Original alias and unknown-name failures remain visible after a leading empty list.

The helper also derives a list expectation from an evaluated child and carries that child’s dependence into list compatibility checks. This retains genuine substituted heterogeneous-list rejection. However, dependent child evaluation itself can exit before later siblings are checked, producing P2-8.

The reference adapter now constructs the final method `Ref`, registers its receiver on that object and returns it unchanged. The complete reference group passes, including the four historical failures. This preserves the receiver association without discarding substitution tokens or broadly satisfying unused sibling methods or slots.

No new public contract, shared service, value kind, dependency or selection algorithm was introduced. **New-root classification: one local root; zero architectural roots.**

### Retained State boundaries

The executed focused gate retains the seven accepted closure cases:

1. Direct dependent missing-member rejection.
2. Transparent alias parity.
3. Direct and alias-mediated substituted operand failure, with explicit caller failures hard.
4. Needed dependent defaults and skipped unused defaults.
5. Hard independent alias and inner-expression errors in the originating fixtures.
6. Nested no-viable selection, hard ambiguity and selected non-alias body barriers.
7. Hard post-selection failures and controlled alias cycles.

Candidate rollback, winner-only reference commit, token cleanup and body frames remain unchanged by the local correction. No additional reproducible identity or speculative-publication defect was found. The passing gate does not cover the sibling-order counterexample above.

## 3. Risks and next action

State P2-7 is closed for its originating cases, but **P2-8 blocks Gate 2**. The new root is local and does not trigger the architectural stop condition; nevertheless, the operator-authorized third round does not authorize a fourth correction.

The next action is to file this report and return Gate 2 as **stopped, NO-GO** for operator disposition. Gate 3 remains unaccepted.

HEAD remained `7113596d35f5dce4667ba2a5b9834f0aa611f119` at completion.
