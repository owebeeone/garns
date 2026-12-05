# ExpressionValues Templates Gate 2 — STATE-AXIS REVIEW

**Review object:** Gate 2 correction `cc03b94..3e870487077614c5e7a7ccb7d1c77ab4e860d612`, excluding unrelated intervening Concepts documents. Fourth local-only remediation; implementation checkpoint, not final implementation acceptance.

**Baseline:** `D:\projects\limbo\garns-wz\garns` — `3e870487077614c5e7a7ccb7d1c77ab4e860d612`. Sources were read from the working tree and committed diffs. HEAD matched the exact tuple at the start and end. The final diff against HEAD for implementation, tests and controlling documents was empty.

**Date:** 29 October 2026.

**Axis:** State — binding identity, speculative isolation, causal classification, complete validation traversal and fail-closed errors. Independent, adversarial, read-only. This fresh reviewer replaces the preceding State reviewer and inherits its closure duties. The other axis runs in parallel; nothing here relies on its current report. Filed verbatim by the lane owner.

**Verdict: GO** — no open P0, P1 or P2 findings established. State P2-8 is independently verified closed; P2-1 through P2-7 retain their closures. No new local or architectural root was established.

---

## Prior-finding closure table

“Closed” concerns the original counterexample and its controls, not whole-project acceptance.

| ID | Disposition claimed | ORIGINAL reproduction verified | Status |
| --- | --- | --- | --- |
| P2-1: captured member keys omit selected owner | Retain component ownership alongside bound-definition identity | Independently reran the original captured `Row`/`Link` program with two `M<Text>` allocations. Both routes succeed; standalone `row` keys differ between allocations. The focused suite also verifies repeated references, same-owner aliases and parameterized members. | Closed |
| P2-2: enclosing-expression dependence suppresses independent failures | Classify the failing operation using scoped causal evidence | Independently reran `V+(1+"x")` in both declaration orders and the literal-only `Bad<T>` alias variant. Both routes report hard errors. Forwarding, substituted-operand and nested-token controls pass in the focused suite. | Closed |
| P2-3: candidate defaults bypass expected-type binding | Bind needed defaults with their formal expected types | Independently reran the original `list<Integer>=[]` and `Integer="x"` defaults. Both routes accept the typed empty list and hard-fail the independent wrong-type default. Needed-dependent and unused-default controls pass. | Closed |
| P2-4: specialized alias recursion precedes guarding | Guard selection before recursive target viability | Independently reran the original specialized `Loop<list<T>>` cycle. Both routes report controlled errors. Indirect cycles, growing applications and finite-chain controls pass in the focused suite; no host recursion exception occurred. | Closed |
| P2-5: rejection reasons discarded | Retain rejection evidence and expose it when no candidate is viable | Independently reran the original no-primary `M<T,T.Missing>` source. Both routes retain rejection records; Resolver diagnostics include `Missing`. The separate-application regression passes. | Closed |
| P2-6: early list checks discard expected-type evidence | Carry expected-type causal tokens into list-shape failures | Independently reran both original `W:T=[]` and `W:T=[1]` programs with `T=Integer`. Both routes fall back successfully and retain rejection evidence. Valid list substitutions and independent wrong expectations pass their controls. | Closed |
| P2-7: every list reference treated as dependent | Resolve references and use actual causal evidence | Independently reran `[One,"x"]`, `[1,TextValue]`, `[Unknown]` and `[[],Unknown]` in both declaration orders. Both routes produce hard errors. Contextual-empty and genuine dependent-list controls pass. | Closed |
| P2-8: dependent child prevents validation of independent siblings | Finish validation before returning candidate-local failure | Independently reran the exact original source, reversed its elements, and exercised both declaration orders through both routes. Every combination produces the required hard independent operand error. Additional traversal and classification attacks pass below. | Closed |

## Changed-range analysis

The scoped correction changes five production files, two test files and two development records. Unrelated Concepts documents were excluded.

- `garns/values/evaluator.py:19–44` invokes independent-subtree validation before returning a deferrable evaluation error. This applies beyond the former early list-shape branch.
- `evaluator.py:96–117` accumulates arithmetic evidence only through the operands evaluated before the failing operation. A later substituted operand cannot make an earlier independent failure deferrable.
- `evaluator.py:137–203` performs post-order validation, retains dependent child failures while checking siblings, and checks successful independent list elements together before substituted elements.
- `garns/frontend/substitution_context.py:62–91` owns the shared rejection predicate and wraps only typed candidate lookup failures for evaluator traversal.
- Both constant adapters pass the same predicate and lookup wrapper to the evaluator. They restore an original typed lookup failure only when scoped rejection remains permitted.
- Regression additions cover sibling order, nesting, successful independent-element incompatibility, expected-type contexts, pending values, typed lookup failures, inactive tokens and unexpected host exceptions.

The correction changes the evaluator callback and typed lookup path, justifying the fresh replacement pair under review-loop Step 5.5. It retains the existing evaluator and substitution-context owner. It introduces no dependency, grammar change, backend change or separate selection mechanism.

**New-root classification:** zero new local roots; zero new architectural roots. The corrected P2-8 root remains local.

## 0. Evidence base

Read:

- The complete fourth-round State prompt and `review-loop/SKILL.md`.
- Workspace/member `AGENTS.md` and workspace `AGENTS_GWZ.md`.
- Original State report and State remediation reports 1, 2 and 3.
- `ExpressionValues-DRAFT.md`, including immutable values, homogeneous lists, causal rejection, the normative immediate-substitution table, seven closure cases and alias identity/recursion.
- `ExpressionValues-ImplementationPlan-DRAFT.md`, including authorized components, shared ownership and mandatory Gate 2 obligations.
- `ExpressionValues-Integration.md`.
- `ExpressionValues-Templates-Checkpoint.md`.
- `ExpressionValues-Templates-RemPlan-4.md`.
- `ExpressionValues-Core-Verdict.md`.

Neither workspace nor member `dev-docs/CurrentProgramCheckpoint.md` exists at the inspected paths. The supplied tuple, explicit operator override and object-specific checkpoint govern this review.

Inspected the committed correction and relevant retained boundaries:

- `values/evaluator.py:19–203`.
- `frontend/substitution_context.py:10–91`.
- `frontend/constant_values.py:33–77`.
- `frontend/creation_binding.py`: evaluator adaptation, owner-bearing member keys, alias guards and body barriers.
- `frontend/specialization.py:201–324`: candidate defaults, token assignment, effect rollback and rejection publication.
- `frontend/creation_selection.py`: candidate probes, defaults, replay, rejection records and winner commit.
- `frontend/creation_probe.py:10–72`: buffered references, candidate cleanup and selected-body barriers.
- `tests/test_generic_declarations.py:150–344`.
- `tests/test_value_evaluator.py:56–126`.
- Existing speculative-effect and reference regressions.

Executed the authorized focused command:

```powershell
$env:PYTHONPATH='tests'
../.venv/Scripts/python.exe -B -m unittest test_generic_declarations test_values test_value_evaluator test_constant_arguments test_module_creation test_frontend test_specialization test_postgresql_probe test_creation_sfinae test_protocols test_references
```

Result: **194 tests passed in 65.388 seconds**.

Executed separate no-write in-memory probes:

1. Exact original P2-8 source, reversed elements, both declaration orders and both frontend routes.
2. Original P2-1 through P2-7 counterexamples, as recorded in the closure table.
3. **155 asserted evaluator classifications**, combining wrong, correct and absent expected types with nesting, pending values, typed lookup failures, inactive candidate evidence, independent malformed siblings and incompatible successful independent elements.
4. Body-barrier and frame/token cleanup assertions.

The additional qualified-member-in-list probe encountered the existing explicit `unsupported constant expression postfix` boundary. It did not establish actual frontend typed-lookup traversal coverage; that coverage comes from the direct typed-failure evaluator/context tests.

HEAD was verified at review start and completion. Final `git diff HEAD --` for the scoped sources, tests and controlling documents was empty. Only explicitly excluded untracked drafts and current review outputs were present. No current Code report content was accessed.

No files were written, Git state mutated, dependencies installed, builds run or databases accessed.

## Problem, requirement provenance, and scope

The operator requested common evaluation, binding, identity, substitution, SFINAE, alias and specialization services across the existing frontend representations, with thin adapters and staged reviews on main.

The concrete remaining problem was State P2-8: validation stopped at a dependent list child and could silently suppress a later independent malformed expression. The explicit fourth-round authority authorizes a coherent local correction, two independent reviews and the full database-free suite, while retaining work on main.

The remedy directly addresses that problem. It completes validation before returning candidate-local failure and preserves causal classification through the existing shared context. Checking independent successful siblings together is necessary: merely continuing after thrown child errors would still miss incompatibility between successful independent elements.

No dependency or infrastructure prerequisite was added. Existing evaluator and frontend entry points demonstrably support the correction, as shown by the focused gate and independent probes. A separate evaluator or selection architecture is unnecessary.

The changed production components fall within the authorized evaluator, shared substitution context, typed failure evidence and frontend-adapter boundary. Tests and review records are also authorized. Grammar, backend/probe implementations, scopes, dependencies and migrators remain reference-only.

Gate 3 family inventory, visitor exposure and user-facing documentation remain deferred. Pre-existing unsupported syntax and broader standalone limitations do not become prerequisites for this correction. No unsupported scope expansion or missing necessity evidence blocks this Gate 2 State verdict.

## 2. Invariant analysis

### Original P2-8 is corrected in every required ordering

The exact program from `ReviewState-3.md` was rerun:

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

For both primary/specialization declaration orders, and again with `[1+"x",V+"x"]`, results were:

```text
Resolver:
E_CONSTANT_OPERAND_TYPE: expected IntegerValue

Standalone creation:
E_INSTANTIATE_RESOLUTION: expected IntegerValue
```

The independent error is no longer hidden by the dependent child.

### Validation completes across siblings and nesting

The focused regressions and independent evaluator matrix attacked:

- Dependent failures before and after independent failures.
- Grouped and nested lists.
- Independent unknown names and unsupported operations.
- Independent heterogeneous lists behind dependent failures.
- Successful independent siblings `1` and `"x"` after either a failing or successful substituted element.
- Leading contextual empty lists.
- Wrong, correct and absent expected list types.

These attacks produced hard errors where independent invalid formation existed. Genuine dependent-only controls remained deferrable. Pending expressions remained pending rather than becoming fabricated values.

### Arithmetic evidence remains causal

`1+"x"+v`, including use as a sibling behind another dependent failure, remains hard. Evidence for `v` is not attached retroactively to the earlier failed `1+"x"` operation.

The original nested independent-expression and alias-forwarding counterexamples also remain hard across both routes.

### Scoped tokens and typed failures remain distinct

Inactive inner-candidate tokens do not permit outer rejection. Selected-body frames deny rejection even when outer causal tokens are present.

Typed lookup failures retain their original exception as the cause; independent siblings can supersede them with hard diagnostics. Unexpected host exceptions pass through rather than becoming candidate nonviability.

The executed controls retained pending-value classification and left frame/token state balanced.

### Identity, speculative effects and body barriers remain intact

Owner-bearing captured and parameterized member identities retain distinct component allocations. Same-owner repetition and transparent aliases retain equal identities.

Reference probes still roll back applications, resolutions, obligations, selection traces and nested rejection records while suspending graph hooks. Standalone probes buffer references, discard losing/rejected effects and commit only the winner. Candidate tokens and argument-cause accumulation retain cleanup paths.

The focused speculative-effect regressions pass, including discarded deep lookups, losing viable candidates, winner-only publication and prohibited speculative component allocation.

The seven normative closure cases retain their tested classifications: dependent lookup and transparent aliases reject candidates; explicit caller errors, independent malformed definitions, nested ambiguity, selected non-alias body failures and alias cycles remain hard.

## 3. Risks and next action

This GO covers the State axis of the exact Gate 2 tuple only. It does not establish Gate 3 or final implementation acceptance.

The complete database-free suite is owned by the lane owner and was not duplicated here. Its result must be recorded with the independent Code verdict before the owner declares Gate 2 accepted.

The next action is to file this report verbatim and merge both independent verdicts with the owner’s full-suite evidence. No further remediation or architectural expansion is implied.

Final HEAD: `3e870487077614c5e7a7ccb7d1c77ab4e860d612`.
