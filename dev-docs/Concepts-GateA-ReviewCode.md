# Concepts Gate A — Code-AXIS REVIEW

**Review object:** `bf9ed9e38095b09e8f1bfe5212999525c95f14ae..30bb6efe5777a54b350d6a5b1eba2742317b85ea`; Concepts Gate A implementation checkpoint, not accepted; controlling documents `dev-docs/Concepts-DRAFT.md` and `dev-docs/Concepts-ImplementationPlan-DRAFT.md`.

**Baseline:** Workspace `D:/projects/limbo/garns-wz` at `cec570ff711cfca090a42a9c030e9347e79d5c67`; member `D:/projects/limbo/garns-wz/garns` at `30bb6efe5777a54b350d6a5b1eba2742317b85ea`. Sources read from the working tree after verifying HEADs and source cleanliness, with the committed change inspected through `git diff`. Start and end tuples matched. Only the two authorized review-prompt documents were untracked.

**Date:** 29 October 2026

**Axis:** Code, including public Surface, architecture, interfaces, compatibility and shared-service ownership. Independent, adversarial, read-only. The other axis runs in parallel; nothing here relies on it. Filed verbatim by the lane owner.

**Verdict: NO-GO** — three P2 findings block. I pre-commit to GO on a revision that resolves P2-1, P2-2 and P2-3 as specified, with passing regression evidence and no material expansion of the reviewed architecture.

---

## 0. Evidence base

Read the complete `dev-docs/Concepts-SyntaxContract.md` cold before implementation or design inspection. Then read:

- Workspace/member `AGENTS.md`, workspace `AGENTS_GWZ.md`, and the review-loop skill.
- `Concepts-DRAFT.md`, `Concepts-ImplementationPlan-DRAFT.md`, `Concepts-GateA-Checkpoint.md`, and `Concepts-IntegrationBaseline.md`.
- `ExpressionValues-DRAFT.md`, particularly the normative immediate-substitution boundary and failure table around lines 251–285.
- Complete shared condition and adapter files: `frontend/conditions.py`, `frontend/concepts.py`, `frontend/creation_conditions.py`.
- `values/__init__.py`, `values/types.py`, and `values/evaluator.py`.
- Selection and binding changes in `frontend/specialization.py`, `creation_selection.py`, `creation_binding.py`, and `templates.py`.
- Relevant collection, expression, callable and declaration-checking paths in `resolver.py` and `semantics.py`; grammar argument production at line 211; parser normalization changes.
- `test_concept_conditions.py`, `test_concepts.py`, and `test_concepts_candidate.py`.

Executed allowed tests from the member:

| Test pattern | Result |
|---|---|
| `test_concept*.py` | 40 passed |
| `test_boolean_values.py` | 8 passed |
| `test_value_evaluator.py` | 10 passed |
| `test_specialization.py` | 14 passed |

Executed read-only in-memory Python probes using the parser, positioned document builder, `Resolver.run`, and the standalone collection/creation APIs. Concrete counterexamples and observed results appear below. No full-suite result is inferred.

No files were written, builds run, or Git state mutated. No current peer report was read.

## Problem, requirement provenance, and scope

The requested outcome is reusable resolution-time conditions with immutable Boolean values, explicit validity/truth modes, candidate-local guards, primary-only family guards, and concept specialization through existing shared template services. The concrete language gap is the absence of named conditions and eligibility filtering in the accepted baseline.

The original task authority supplied with the canonical prompt authorizes implementation on main, useful parallelism, shared algorithms with thin adapters, and the selected semantics. The implementation plan identifies grammar/parser, values, frontend services/adapters, tests and documentation as editable components. The reviewed diff stays within those components. No dependency, backend, migration, naming-policy, branch or infrastructure prerequisite was introduced.

The existing supported resolver and standalone candidate routes demonstrably support localized integration: the supplied focused tests and the probes exercised both without dependency changes. Broad all-kind completion, graph exposure, the full acceptance matrix, and broad standalone runtime-call support remain legitimately deferred to Gates B/C.

The findings below concern implemented first adapters and public syntax, rather than deferred breadth. Each admits a bounded correction in the existing guard scheduling, callable argument validation, or duplicate registration owner. No broader redesign or external change is necessary.

## 1. Findings

### [P2-1] Promoted resolver silently ignores guards on modules without template parameters

**Location:** `garns/frontend/semantics.py:712–714`, together with the application-only guard scheduling in `garns/frontend/templates.py:239–249`.

**Violated invariant:** An authored requirement must receive semantic validation and cannot silently disappear. The syntax contract deliberately admits non-template placement for semantic validation. Both resolver representations must agree on the first module adapter.

**Reproduction:**

```garns
module M requires evaluate(false) {}
export create M as x
```

`Resolver.run()` returns no diagnostics and accepts the creation. Replacing the clause with `requires all evaluate(false)` produces the same result.

The standalone candidate route rejects the first program with `no viable declaration: template requirement is false` and the second with `template family requirement is false`.

The promoted declaration checker only schedules clauses when `symbol.formals` is nonempty or the declaration is a concept. A non-template module also avoids the template application path that otherwise checks requirements.

**Impact:** The supported semantic validator accepts a concrete module despite its explicit false requirement. Users obtain different eligibility outcomes from the two first adapters.

**Required correction:** Give non-template guard placement an explicit, consistent semantic outcome. Either enforce applicable guards on concrete modules or issue a positioned declaration error if such placement is invalid. Do not accept and ignore the clauses.

**Closure/regression test:** Exercise both local and family false guards on a module without parameters through promoted checking and standalone creation. Assert the chosen diagnostic or rejection outcome and its positioned origin. Include true guards or explicit invalid-placement checks to establish the intended rule.

### [P2-2] `supports` validates callable arguments by position while ignoring authored argument names

**Location:** `garns/frontend/semantics.py:494–511`; named argument syntax is admitted by `garns/grammar.lark:211`.

**Violated invariant:** A call probe must validate the supplied arguments against the callable signature. The public syntax contract expressly preserves named arguments; finding a callable and matching positional types is insufficient.

**Reproduction:**

```garns
module A {
    public predicate Check(x:Integer) = true
}
concept C<module M> = supports(M.Check(wrong=1))
module F<module M> requires evaluate(C<M>) {}
export create F<A> as x
```

The promoted resolver produces no diagnostics. The nonexistent parameter name `wrong` is ignored.

Conversely, with `Check(x:Integer,y:Text)`, this valid named application makes the requirement false:

```garns
supports(M.Check(y="a",x=1))
```

The new validation compares arguments against `formals[index]`; it never binds the authored argument name to its formal.

**Impact:** Invalid calls satisfy concepts, and valid reordered named calls reject otherwise eligible candidates. This affects the call-probe behavior already implemented and tested in the promoted first adapter, independently of deferred standalone runtime-call breadth.

**Required correction:** Resolve named arguments against the callable signature before type validation. Diagnose unknown, duplicate, missing and conflicting argument bindings according to the supported call rules. Reuse that mapping for the probe’s count and type checks.

**Closure/regression test:** Through a module guard using a named concept, assert rejection for `wrong=1`, acceptance for `x=1`, acceptance for reordered `y="a",x=1`, and rejection for duplicate binding of a formal. Assert specific requirement rejection or hard-error classification rather than any error.

### [P2-3] Guard presence disables genuine duplicate-specialization checks

**Location:** `garns/frontend/specialization.py:105–113`, especially the unconditional exemption at lines 109–110.

**Violated invariant:** Identical patterns with **different** local conditions are permitted, but genuinely duplicate definitions and equivalent declarations remain errors. The selected design states that the same-pattern extension does not relax those checks.

**Reproduction:**

```garns
module M<type T> {}

specialize module M<Text> requires evaluate(true) {}
specialize module M<Text> requires evaluate(true) {}

export create M<Integer> as x
```

The promoted resolver reports no diagnostics. The two specialization patterns, guards and bodies are identical. Changing the use to `M<Text>` merely postpones the problem to use-site ambiguity.

Registration skips duplicate checking whenever either specialization has any local guard, without checking whether the guarded declarations are duplicates.

**Impact:** A previously declaration-level duplicate error disappears as soon as a guard is added. Invalid duplicate definitions remain undiagnosed until an affected use, and can remain entirely undiagnosed when applications use other patterns.

**Required correction:** Preserve registration-time rejection for genuinely duplicate guarded definitions while admitting equivalent patterns whose local conditions differ. Compare semantic syntax without source-position noise; account for formal renaming where required by the existing equivalence rules.

**Closure/regression test:** Assert `E_DUPLICATE_SPECIALIZATION` for repeated identical guarded full definitions even when the only application uses another argument. Retain passing tests for disjoint different guards and use-site ambiguity for overlapping different guards.

## 2. Invariant analysis

The shared evaluator remains the recursive expression traversal owner. Explicit-mode dispatch delegates through its extension callback; the inspected concept adapters do not introduce independent Boolean interpreters. Binding, pattern deduction and ordering continue to call the existing shared template services.

Strict Boolean payload and canonical identity are implemented separately from integers. Typed lists admit Boolean elements through the existing recursive type identity path. The focused value tests passed.

The condition-service tests verify that `supports` receives the unevaluated authored operand, explicit modes are required, non-Boolean truth results fail, and Boolean short-circuiting suppresses later callbacks. These attacks did not expose a defect in the shared condition service.

The concept fixtures passed for local versus family scope on templated modules, guarded identical-pattern filtering, selected false preservation, defaults/captured forwarding, pending generic conditions and recursive concept termination. Existing specialization tests also passed.

The cold surface read found coherent guard placement, distinct local/family nodes, preserved value-predicate roles, and explicit ambiguity examples. The first-use probes nevertheless exposed two semantic gaps behind that surface: ignored non-template guards and incorrect named call-probe binding.

Failure-boundary inspection confirmed explicit substitution contexts, rollback adapters and concept cycle guards. The supplied tests establish several important dependent-versus-hard cases; this review does not elevate those examples into certification of the deferred full failure matrix.

## 3. Risks and next action

Broad declaration integration, graph exposure, complete runtime-call probing and the final acceptance matrix remain future gate obligations. Passing the focused tests here does not establish their completion.

The next action is one bounded remediation patch addressing P2-1, P2-2 and P2-3 with the specified regressions, followed by verification of these original counterexamples against the revised settled tuple.
