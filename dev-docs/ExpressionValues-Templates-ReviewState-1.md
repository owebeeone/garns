# ExpressionValues Templates Gate 2 — STATE-AXIS REVIEW

**Review object:** Specialization/context and alias integration, remediation round 1, at `915553536e2982ca800ba294e291d3d62f8abee4`. Implementation checkpoint; final acceptance remains later.

**Baseline:** `D:\projects\limbo\garns-wz\garns` — `915553536e2982ca800ba294e291d3d62f8abee4`. Original reviewed checkpoint: `fd84aae759bf22d55dee448f5a94e774b1b5a663`. Inspected the full correction range between these revisions, working-tree sources, and controlling documents. HEAD verified at start and end; `git diff HEAD -- garns tests` was empty.

**Date:** 29 October 2026.

**Axis:** State — binding identity, speculative isolation, causal dependency classification and fail-closed diagnostics. Independent, adversarial, read-only. This fresh reviewer replaces the original State reviewer and inherits verification of its findings. No current peer report was accessed. Filed verbatim by the lane owner.

**Verdict: NO-GO** — the five originating counterexamples are corrected, but one new local P2 finding blocks. I pre-commit to GO on a revision resolving P2-6 as specified, provided focused gates remain green and re-review discovers no further blocking defect.

---

## 0. Evidence base

Read the complete State remediation prompt, review-loop skill, workspace/member `AGENTS.md`, workspace `AGENTS_GWZ.md`, original State report, and merged round-1 remediation plan.

Read the controlling documents:

- `ExpressionValues-DRAFT.md`, including the normative immediate-substitution table, seven closure cases, identity and alias requirements.
- `ExpressionValues-ImplementationPlan-DRAFT.md`, including shared-service ownership and Gate 2 obligations.
- `ExpressionValues-Integration.md`.
- `ExpressionValues-Templates-Checkpoint.md`.
- `ExpressionValues-Core-Verdict.md`.

`dev-docs/CurrentProgramCheckpoint.md` does not exist in this member checkout. The supplied exact tuple and object-specific checkpoint were used; no historical unrelated checkpoint was substituted.

Inspected the correction range `fd84aae759bf22d55dee448f5a94e774b1b5a663..915553536e2982ca800ba294e291d3d62f8abee4`, particularly:

- `values/evaluator.py`: operation-specific failure evidence, expected-type dependence and list construction.
- `frontend/constant_values.py`: reference lookup provenance and evaluator adaptation.
- `frontend/substitution_context.py`: candidate tokens, effect rollback, interface/body frames and expansion guard.
- `frontend/creation_binding.py`: constant evaluation, qualified access, captured/parameterized member keys, alias binding/selection guards, expected-type formation and kind checks.
- `frontend/creation_selection.py`: capture token assignment, defaults, deferred replay, alias-target viability, no-viable classification.
- `frontend/specialization.py`: formal-aware candidate defaults, tokenized captures, rejection records and no-viable diagnostics.
- `frontend/templates.py`, `composition.py`, `resolver.py`, `creation_probe.py`, `module_creation.py`, `model.py` and `module_structures.py`.
- The added and existing cross-route fixtures in `tests/test_generic_declarations.py`.

Executed the authorized focused gate:

```powershell
$env:PYTHONPATH='tests'
../.venv/Scripts/python.exe -B -m unittest test_generic_declarations test_values test_value_evaluator test_constant_arguments test_module_creation test_frontend test_specialization test_postgresql_probe test_creation_sfinae test_protocols
```

Result: **163 tests passed in 56.417 seconds**.

Ran additional no-write in-memory parser/Resolver/collector/creation probes for dependent expected-type list defaults. Results are recorded under P2-6.

No files were written; no Git mutations, installations, backend operations or database operations were performed.

## Problem, requirement provenance, and scope

The operator authorized implementing the accepted expression-value/template/alias design on main, using common binding, evaluation, identity, substitution and selection services, with staged independent review. Gate 2 claims shared candidate contexts, transparent aliases, needed defaults, pending replay, preserved owner identity and controlled recursion.

The correction addresses concrete failures identified in the original State review. Its frontend/value/test changes remain within the authorized components. No dependency, migrator, naming-scope or PostgreSQL architecture change was introduced as a prerequisite.

The existing supported Resolver and standalone creation routes provide concrete feasibility evidence: both execute the correction fixtures and the 163-test focused gate. P2-6 is reproducible through those same routes and requires a localized evaluator correction, without infrastructure expansion.

The documented Gate 3 deferrals are respected. This review does not demand full family inventory, visitor exposure, final user documentation, or repairs to pre-existing import/inheritance/general expression-body limitations. P2-6 concerns a needed candidate default and causal classification expressly required at this gate.

## 1. Findings

### [P2-6] List expected-type rejection drops the substituted expected type’s causal evidence

**Root classification:** Local. This is an omitted provenance attachment in one evaluator branch, not a new architectural failure of the candidate-token design.

**Location:** `garns/values/evaluator.py:64–67`, the `list_literal` branch that raises `OPERAND_TYPE` when `expected` is not a list type. Compare the explicit combination of `expected_dependent` in the final result-type mismatch at lines 28–30.

**Violated invariant:** A needed candidate default whose type failure depends on a substituted formal must reject that candidate and permit the viable primary. Expected-type dependence must participate in causal classification.

**Reproduction:**

```garns
alias Choose<type T> = T;
specialize<type T,value W:T=[]>
    alias Choose<list<T>> = T;
module M {
    public record Row {item:Choose<list<Integer>>}
}
export create M as x
```

The specialization deduces `T=Integer`. Its needed default `[]` is then checked against the substituted expected type `Integer`. This mismatch depends on the substitution: choosing a list type for `T` changes whether the default is valid.

Observed through independently constructed in-memory documents:

```text
Resolver:
E_CONSTANT_OPERAND_TYPE: list requires list expected type

Standalone creation:
DiagnosticCode.RESOLUTION: list requires list expected type
```

Replacing `[]` with `[1]` produces the same hard failures on both routes.

The adapters correctly pass expected-type causal tokens into `evaluate`. The early list-kind check raises without attaching those tokens. The enclosing `evaluate` handler fills the unset dependence from the literal’s AST references, yielding an empty set. `SubstitutionContext.reject` consequently refuses candidate rejection, and the error escapes as hard.

**Impact:** A supported dependent candidate default aborts resolution instead of removing the specialization and selecting the viable primary. The existing `value W:T="x"` regression passes because that mismatch reaches the final result-type check, which does combine expected-type dependence.

**Required correction:** Attach the expected type’s causal evidence to the failure produced by this early list expected-type check. Audit other expectation-driven early failures for the same omission, while preserving hard classification of independent malformed inner expressions.

**Closure/regression test:** Add cross-route fixtures for both `value W:T=[]` and `value W:T=[1]` with `T` deduced as `Integer`; assert successful primary fallback and retained candidate rejection reasons. Include the corresponding valid list-type substitution and a nondependent literal expected-type mismatch that must remain hard. Preserve the existing literal-only inner-error and selected-body barrier tests.

## 2. Invariant analysis

### Prior-finding closure table

These closures are independently verified by the replacement State reviewer. “Closed” here concerns the original counterexample, not overall acceptance.

| Original finding | Disposition | Independent evidence |
| --- | --- | --- |
| State P2-1: captured member keys omit selected owner | Closed | Retraced captured and parameterized member-return branches: both now include selected component identity alongside bound-definition identity. The executed owner regression verifies different allocations differ and repeated references/same-owner aliases agree. |
| State P2-2: whole-expression dependence suppresses independent failures | Closed for originating counterexamples | Executed fixtures for `V+(1+"x")`, both declaration orders, and literal-only `Bad<T>` through forwarding aliases; both routes produce hard errors. Direct substituted operand mismatch remains candidate-local. Nested candidate token isolation fixtures also pass. P2-6 identifies a separate local omission on the opposite classification direction. |
| State P2-3: candidate defaults bypass expected-type binding | Closed for originating counterexamples | Executed typed `list<Integer>=[]` default and nondependent `Integer="x"` default fixtures. Both routes accept the first and hard-fail the second. Needed dependent and unused default regressions pass. Broader dependent expected-type handling remains blocked by P2-6. |
| State P2-4: specialized alias recursion precedes guard | Closed | Executed exact direct specialized-cycle fixture, indirect specialized cycle, growing application and finite chain controls. No host recursion exception occurred. Inspected candidate selection guard placement before recursive target viability. |
| State P2-5: reference rejection reasons discarded | Closed | Executed missing-member/no-primary fixture with two applications. No-specialization messages include `Missing`; recorded argument identities distinguish applications. Inspected rollback and post-rollback publication of the intended rejection records. |

### Changed-range analysis

The architectural correction replaces broad syntactic permission as the sole decision with operation-specific evidence and candidate tokens. `Ref.substituted` and `TemplateArgument.substituted` carry transient evidence outside canonical identity. Failure classification tests membership of the active interface token, preventing an unrelated nested candidate from supplying permission to an outer candidate.

The evaluator preserves an inner failure’s already-established dependence during unwinding. This defeats the original `V+(1+"x")` suppression. The failing independent inner sum receives an empty causal set before the outer expression can attach its own references.

The changed default paths use formal-aware formation and expected-type evidence. The originating default defects are fixed, but the early list expected-type mismatch does not consume that evidence; this is P2-6.

Selected owner identity is now retained in captured and parameterized candidate member keys. Definition identity remains separate from component ownership; transient substitution tokens are excluded from argument keys.

Alias selection is guarded before specialization target viability recurses, and ordinary expansion retains its own guard. Direct, indirect, growing and finite-chain fixtures exercise these boundaries.

Reference candidate rejection records contain family, candidate, source site, argument identity and instance information. Nested speculative records are included in rollback surfaces. Final relevant rejection evidence is retained after rollback, and no-viable diagnostics expose its reasons.

### Seven closure cases and fail-closed boundaries

The executed fixtures and inspected call sites cover:

1. Direct dependent missing-member rejection.
2. Transparent alias parity for the same lookup.
3. Direct and alias-mediated substituted operand mismatch.
4. Needed dependent defaults and skipped unused defaults; P2-6 exposes an additional expectation-driven failure.
5. Hard independent alias errors, including literal-only evaluator failures through dependent forwarding.
6. Nested no-viable rejection, hard ambiguity, and hard selected non-alias body failures.
7. Hard post-selection/body errors and typed alias recursion/budget failures.

Body barriers remain explicit context frames; they are active while the relevant error is classified, before unwinding reaches an enclosing candidate. The selected-body-through-constraint regression passes.

Speculative isolation retains concrete protections: reference sequence rollback and hook suspension; candidate reference buffering and winner-only commit; candidate-token stack cleanup in `finally`; argument-cause truncation; and existing-only component lookup during probes. No additional reproducible rejected-candidate allocation or callback-publication defect was found in this review.

## 3. Risks and next action

This is remediation round 1. The new finding is **local**; it does not add an architectural root or trigger the architectural stop condition. The supplied prior ledger contains one architectural and seven local roots; P2-6 adds one local root.

The next action is a localized correction for P2-6 with the specified cross-route regressions, followed by State re-verification at a newly settled tuple. Gate 3 inventory, visitor, documentation and broader regression obligations remain outstanding independently of this verdict.
