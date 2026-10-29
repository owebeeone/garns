# ExpressionValues Templates Gate 2 — STATE-AXIS REVIEW

**Review object:** Gate 2 specialization/context and alias integration; `HEAD^..HEAD` and `dev-docs/ExpressionValues-Templates-Checkpoint.md` at `fd84aae759bf22d55dee448f5a94e774b1b5a663`. Implementation checkpoint, not final acceptance.

**Baseline:** `D:\projects\limbo\garns-wz\garns` — `fd84aae759bf22d55dee448f5a94e774b1b5a663`. HEAD verified at review start and end. Sources were inspected from the working tree and through `git diff`; a final `git diff HEAD --` over implementation, tests and controlling documents returned no differences.

**Date:** 29 October 2026.

**Axis:** State — binding identity, speculative isolation, causal dependency classification and fail-closed diagnostics. Independent, adversarial, read-only. The other axis runs in parallel; nothing here relies on it. Filed verbatim by the lane owner.

**Verdict: NO-GO** — five P2 findings block. One root is architectural; four are local. I pre-commit to GO on a revision that resolves P2-1 through P2-5 as specified, provided the focused regression gates remain green and re-review reveals no new blocking defect.

---

## 0. Evidence base

Read the State prompt in full, the review-loop skill, workspace/member `AGENTS.md`, and workspace `AGENTS_GWZ.md`. No current Code prompt or report was accessed.

Controlling evidence inspected:

- `ExpressionValues-DRAFT.md`: value/evaluation contract, normative immediate-substitution table, seven required closure cases, alias identity and recursion requirements.
- `ExpressionValues-ImplementationPlan-DRAFT.md`: scope, consolidation requirements, steps 3–5 and mandatory Gate 2 obligations.
- `ExpressionValues-Integration.md`: supported routes and shared-service ownership.
- `ExpressionValues-Templates-Checkpoint.md`: delivered behavior, boundaries, deferrals and validation.
- `ExpressionValues-Core-Verdict.md`: accepted Gate 1 scope.

Implementation inspected included:

- `substitution_context.py`, lines 10–85: effect rollback, interface/body frames, dependence detection and expansion guard.
- `specialization.py`, particularly lines 23–48, registration, and candidate selection around lines 198–300.
- `creation_binding.py`: constant evaluation, qualified resolution, alias expansion, binding, captures, type admission and pending-environment substitution.
- `creation_selection.py`, lines 39–245: probing, rejection recording, defaults, deferred replay and alias-target viability.
- `creation_probe.py`: buffering, commit and selected-body boundary.
- `composition.py`: component creation and transparent alias expansion.
- `constant_values.py`, `templates.py`, `model.py`, `module_structures.py`, `module_collector.py`, `module_creation.py`, and relevant resolver/semantic body boundaries.
- Grammar/parser changes in `HEAD^..HEAD`.
- `test_generic_declarations.py`, relevant constant-argument fixtures, and identity/specialization tests.

Executed the authorized focused command:

```powershell
$env:PYTHONPATH='tests'
../.venv/Scripts/python.exe -B -m unittest test_generic_declarations test_values test_value_evaluator test_constant_arguments test_module_creation test_frontend test_specialization test_postgresql_probe
```

Result: **114 tests passed in 39.232 seconds**.

Executed additional no-write, in-memory parser/Resolver/collector/creation probes reproduced below. No edits, installations, builds, backend operations or Git mutations were performed.

## Problem, requirement provenance, and scope

The operator authorized implementing the accepted expression-value/template/alias design on main, using common services across supported frontend representations and mandatory staged reviews. Gate 2 specifically claims shared candidate contexts, transparent aliases, pending replay, defaults, recursion protection and preserved binding/owner identity.

The concrete pre-existing problem was that specialization and selected-body integration were module-oriented, while other templatable declarations and parameterized aliases needed the same binding and selection semantics. Extending existing declaration adapters and shared services addresses that problem within the authorized grammar/frontend/tests/docs boundary.

No dependency, database, migrator or naming-scope change was introduced as a prerequisite. Existing frozen data structures, evaluator and frontend entry points demonstrably support the implementation route; the passing focused tests and small probes exercise that route. No external infrastructure expansion is necessary to correct the findings below.

Localized remedies remain available for owner identity, candidate-default binding, guard placement and rejection records. The causal-classification finding requires strengthening the shared failure contract: an enclosing expression’s syntactic dependence does not establish that every failure beneath it depends on substitution.

The documented Gate 3 deferrals are respected. None of these findings demands complete family inventory, visitor exposure, general candidate expression-body support, import/inheritance expansion or backend work. Each defect affects behavior expressly claimed at this gate.

## 1. Findings

### [P2-1] Captured member keys discard their selected component owner

**Root classification:** Local.

**Location:** `garns/frontend/creation_binding.py`, approximately lines 306–314, particularly the captured-member branch returning `(ArgumentTag.DECLARATION, bound.key)`. Compare the later ordinary-member key, which retains `owner_frame.item.component.identity`.

**Violated invariant:** Captures must survive binding without merging identities owned by distinct created components. Alias/application reuse must preserve selected owner context.

**Reproduction:**

```garns
module M<type T> {
    public record Row {id:T}
    record Link {row:Row}
}
export create M<Text> as one
export create M<Text> as two
```

After `create_components(collect_modules(...))`, obtain the two objects named `row` and compare their entries in `context.resolved_types`.

Observed:

```text
candidate row keys equal: True
Resolver one.Row/two.Row identities equal: False
```

Both routes report no errors.

This is the existing owned-record identity regression fixture with a captured type parameter added. Capturing `T` sends the candidate adapter through the new `BoundModule` branch. Its key retains the declaration and `T=Text`, but omits the distinct selected component owner.

**Impact:** Candidate type identity now conflates members belonging to different allocations whenever lexical captures are present. Identity-sensitive matching, reuse and downstream consumers cannot distinguish those owners.

**Required correction:** Retain selected component ownership alongside captured/applied-definition identity in every relevant member-return branch. Keep definition reuse separate from component-owned identity.

**Closure test:** Extend the owned-record identity test with the program above, asserting different keys across `one` and `two`; also assert repeated references and transparent aliases to the same owner retain equal keys. Cover parameterized members as well as nonparameterized members with captures.

### [P2-2] Whole-expression dependence suppresses nondependent evaluation errors

**Root classification:** Architectural.

**Location:** `substitution_context.py`, lines 35–49 and 52–66; alias-target context establishment in `specialization.py`, lines 258–262, and `creation_selection.py`, lines 236–242; evaluator-error adaptation in `constant_values.py` and `creation_binding.py`.

**Violated invariant:** Only failures causally dependent on substituted arguments may reject a candidate. A malformed nondependent expression remains hard even when encountered within a dependent interface.

**Reproduction:**

```garns
alias Choose<value V:Integer> = V;
specialize<value V:Integer> alias Choose<V> = V+(1+"x");
module M<value V:Integer> {}
export create M<Choose<1>> as x
```

Observed:

- Resolver diagnostics: `[]`.
- Candidate creation errors: none.
- Candidate rejection reason: `expected IntegerValue`.
- Both routes fall back to the primary alias.

Controls:

- Target `V+"x"` rejects the candidate, as required.
- Target `1+"x"` produces a hard error in both routes.

The inner `1+"x"` operation is malformed independently of `V`. Nevertheless, the surrounding target contains `V`, so `depends_on(target, ...)` grants rejection permission to every eligible error beneath that target.

A second probe used `alias Bad<type T> = 1+"x"` and reached `Bad<T>` through an alias specialization. Candidate creation again discarded the specialization without a hard error.

**Impact:** Invalid nondependent definitions can silently change selected implementations. The shared context currently carries permission for a broad region rather than evidence that the actual failing operation depends on substitution.

**Required correction:** Carry causal dependence for the failing operation through evaluation and transparent alias expansion. Distinguish a substituted operand mismatch from an invalid constant-only subexpression. Preserve selected non-alias body barriers and keep unexpected/unsupported failures hard.

**Closure test:** Assert hard errors for `V+(1+"x")` and the transparent `Bad<T>` variant, with a viable primary retained. Keep `V+"x"` candidate-local. Exercise both routes, declaration-order permutations and nested alias forwarding.

### [P2-3] Reference candidate defaults bypass expected-type binding and hard-error classification

**Root classification:** Local.

**Location:** `garns/frontend/specialization.py`, lines 224–245. Defaults are resolved through `resolve_type(..., 'argument')` without the formal-aware value-binding behavior used by `templates.apply`.

**Violated invariant:** Needed candidate defaults use their declared expected types. Nondependent malformed defaults are hard diagnostics, rather than grounds for fallback.

**Reproduction A — valid typed empty default:**

```garns
alias Choose<type T> = T;
specialize<type T,value W:list<Integer>=[]>
    alias Choose<list<T>> = T;
module M {public record Row {item:Choose<list<Text>>}}
export create M as x
```

Observed:

- Resolver: `E_CONSTANT_INVALID_VALUE: empty list requires expected element type`.
- Candidate route: no errors and no candidate rejection.

The required element type is explicitly available in `W:list<Integer>`.

**Reproduction B — nondependent wrong-type default:**

Replace the additional formal with:

```garns
value W:Integer="x"
```

Observed:

- Resolver diagnostics: `[]`; its selection trace selects the primary.
- Candidate route: hard `DiagnosticCode.RESOLUTION: constant has wrong result type`.

The reference adapter evaluates the default without its expected type, then converts failed compatibility into `valid = False`. That silently suppresses a malformed nondependent default.

**Impact:** Supported routes disagree both on valid default acceptance and on invalid-definition failure behavior.

**Required correction:** Bind candidate defaults using formal-aware expected-type resolution. Classify a default’s formation/type failure according to its actual dependence; do not turn a nondependent malformed default into a Boolean candidate mismatch.

**Closure test:** Both routes must accept the typed empty-list default and reject the wrong-type constant default with a hard diagnostic. Preserve the existing needed-dependent-default rejection and unused-default tests.

### [P2-4] Alias specialization recursion occurs before the candidate expansion guard starts

**Root classification:** Local.

**Location:** `creation_binding.py`, lines 264–273: `self.bind(...)` completes before entering `alias_expansion`; `creation_selection.py`, lines 236–242: binding evaluates an alias specialization’s target during viability checking.

**Violated invariant:** Direct and indirect alias cycles must produce hard typed diagnostics. Unexpected host exceptions are not a supported failure outcome.

**Reproduction:**

```garns
alias Loop<type T> = T;
specialize<type T> alias Loop<list<T>> = Loop<list<T>>;
module M {public record Row {item:Loop<list<Text>>}}
export create M as x
```

Observed:

- Resolver emits `E_ALIAS_CYCLE: cyclic alias Loop`.
- `create_components(collect_modules(...))` raises:

```text
RecursionError: maximum recursion depth exceeded
```

The candidate route recursively binds/selects the same alias while checking its specialization target. The expansion guard is never entered because the outer bind has not returned.

**Impact:** A validly parsed recursive alias crashes the standalone creation entry point instead of producing a controlled diagnostic.

**Required correction:** Guard alias specialization/interface expansion before recursive selection can re-enter it, using an appropriate application identity. Retain distinct legitimate applications and hard cycle/budget diagnostics.

**Closure test:** Run this exact program and an indirect specialized-alias cycle through both routes. Assert typed cycle diagnostics, no `RecursionError`, no candidate fallback, and successful finite alias chains.

### [P2-5] Reference candidate rejection reasons are discarded

**Root classification:** Local.

**Location:** `garns/frontend/specialization.py`, lines 263–264 and the subsequent `E_NO_SPECIALIZATION` diagnostic.

**Violated invariant:** Candidate rejection must retain its reason, and no-viable-selection diagnostics must report rejected-candidate reasons.

**Reproduction:**

```garns
module M<type A,type B>;
specialize<type T> module M<T,T.Missing> {}
export create M<Text,Integer> as x
```

Observed Resolver diagnostic:

```text
E_NO_SPECIALIZATION: no matching implementation for M
```

Its related entries identify declarations and the creation, but contain no rejected-candidate failure reason. The `SubstitutionFailure` is caught without binding or recording it. In contrast, candidate creation retains a rejection reason in `candidate_rejections`.

**Impact:** The supported check/analyze resolver loses the explanation distinguishing dependent lookup failure from ordinary pattern mismatch. Users cannot determine why the only candidate failed from the reported diagnostic.

**Required correction:** Retain typed rejection evidence per candidate/application and include relevant reasons when no viable implementation exists. Preserve speculative isolation while retaining this diagnostic evidence.

**Closure test:** Assert that the example’s no-specialization diagnostic exposes the rejected candidate and its dependent-member failure. Also verify that rejection records from separate applications remain distinguishable and do not alter selection.

## 2. Invariant analysis

The focused suite passes, but the additional probes refute identity preservation, causal classification, default parity and guarded recursion.

The seven accepted closure cases were traced through the concrete tests and call sites:

1. **Dependent missing member:** Direct `T.Missing` rejection is exercised and remains candidate-local.
2. **Transparent alias parity:** `Extract<T>` follows deferred replay and rejects as the direct form does.
3. **Substituted operand mismatch:** Direct and alias-mediated `V+"_x"` reject candidates. Explicit bad caller values remain hard. P2-2 shows that this permission also incorrectly covers a nondependent failing subexpression.
4. **Needed defaults:** The dependent missing-member default rejects; the unused captured default is skipped. P2-3 exposes missing expected-type and nondependent-error handling.
5. **Nondependent alias error:** Unknown-name probes produce hard errors. Nondependent evaluator errors reached through a syntactically dependent alias application can instead be suppressed, as recorded in P2-2.
6. **Nested selection/body boundary:** Existing fixtures verify outer rejection for nested no-body selection, hard ambiguity, and a hard selected non-alias member-body failure. The body context masks outer rejection permission at the inspected type-body call sites.
7. **Post-selection failure and cycles:** Existing selected-body and ordinary recursive-alias fixtures remain hard. Specialized alias recursion escapes candidate guarding, as recorded in P2-4.

Speculative state handling has concrete protections:

- Reference probes truncate applications, resolutions, obligations and selection traces and suspend reference/observer hooks in `finally`.
- Candidate probes buffer references, commit only the winner and truncate speculative argument-cause accumulation.
- Component creation during reference speculation is prohibited unless an existing component is available.
- Candidate creation requests existing-only component lookup while probing.

I found no additional reproducible rejected-candidate allocation or callback-publication defect in the inspected paths. This is bounded evidence, not a claim of complete Gate 3 graph coverage.

Existing component-alias and captured/default argument tests pass. P2-1 demonstrates why those successes do not establish component-owner identity preservation for captured member declarations.

## 3. Risks and next action

Final family inventory, visitor exposure and broader regression/documentation obligations remain deferred to Gate 3. Pre-existing standalone import, inheritance, general expression-body and structural-constraint limitations are not findings here.

The next action is one merged remediation covering P2-1 through P2-5, with regression fixtures for the exact counterexamples, followed by State re-review at a newly settled tuple. The causal-classification correction changes a shared failure contract and warrants renewed call-site scrutiny under the review-loop rules.
