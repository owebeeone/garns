# Concepts Gate B — State-AXIS REVIEW

**Review object:** Concepts Gate B integration and failure boundaries, member `31b22dbb0929850cdae342ad6c7bdce14add118d..9bc3341ec1451fc90b8b8bc679216dcc32cf9bbf`; controlling `dev-docs/Concepts-DRAFT.md` and `dev-docs/Concepts-ImplementationPlan-DRAFT.md` at the latter SHA. Preparation checkpoint, not accepted.
**Baseline:** Workspace `D:/projects/limbo/garns-wz` at `2b5ec83dd7d60c14057a1280a132e838842a1a9a`; member `D:/projects/limbo/garns-wz/garns` at `9bc3341ec1451fc90b8b8bc679216dcc32cf9bbf`. Read working-tree sources after verifying committed source cleanliness; inspected the committed range with `git diff`.
**Date:** 2026-10-29
**Axis:** State: causal failure permission, pending discharge, speculative publication, identity and absence of allocation. Independent, adversarial, read-only. The other axis runs in parallel; nothing here relies on it. Filed verbatim by the lane owner.

**Verdict: NO-GO** — one P2 finding blocks. I pre-commit to GO on a revision that resolves P2-1 as specified, provided focused checks pass and the revision introduces no additional blocking defect.

---

## 0. Evidence base

Read the canonical `Concepts-GateB-PromptState.md`, review-loop skill, workspace `AGENTS.md` and `AGENTS_GWZ.md`, and member `AGENTS.md`.

Read the controlling design and implementation plan, Gate A verdict, Gate B checkpoint, coverage matrix, syntax contract, and the normative immediate-substitution boundary and required closure cases in `ExpressionValues-DRAFT.md`.

Inspected:

- `garns/frontend/creation_conditions.py`, especially selected-schema validation and callable probing at lines 30–65 and 136–236.
- `garns/frontend/concepts.py`: effect journals, accepted-event staging, validity checking and named expansion.
- `garns/frontend/substitution_context.py` and `creation_probe.py`: scoped permission, causal tokens, journals and reference publication.
- `creation_binding.py`, `creation_selection.py`, `template_core.py`, `expression_probe.py`, and relevant `module_creation.py` paths.
- Committed changes to `semantics.py`, `specialization.py`, `templates.py`, `composition.py` and `parser.py`.
- Boundary fixtures in `test_concepts_boundaries.py`, `test_concepts_candidate_boundaries.py`, plus candidate helpers, parser normalization and journal tests.

Executed allowed commands:

- `../.venv/Scripts/python.exe -B tools/run_tests.py unit --pattern test_concepts*.py` — **113 tests passed**, 85.824 seconds.
- `../.venv/Scripts/python.exe -B tools/run_tests.py unit --pattern test_parser_normalization.py` — **3 tests passed**, 11.618 seconds.
- `../.venv/Scripts/python.exe -B tools/run_tests.py unit --pattern test_substitution_effects.py` — **1 test passed**.
- In-memory Python probes through existing standalone candidate and Ref/Symbol test helpers, reproducing P2-1 and its controls.

Verified both HEADs and source cleanliness at start and end. The tuple remained unchanged. Workspace status was clean; member status contained only the authorized untracked Gate B prompt documents. No files were written, no builds or Git mutations were performed, and no current peer report was read. The separately running complete unit suite is not evidence for this report.

## Problem, requirement provenance, and scope

The operator-authorized outcome is reusable named and inline template eligibility across the admitted declaration kinds and both resolution representations, using shared binding, deduction, selection and failure classification. This gate specifically requires integration and concrete failure, pending, identity and isolation evidence.

The observed implementation problems recorded in the checkpoint—guard nodes entering old body traversals, missing pending-diagnostic fields, and early dependent failures concealing independent later argument errors—directly concern that outcome. Their correction belongs in frontend owners and adapters. The supplied authorization covers values, grammar/parser, frontend services, tests and documentation; external dependencies remain reference-only.

The parser correction addresses concrete excessive equivalent-reference expansion in the unchanged public template examples. Its localized tree normalization preserves the demonstrated genuine ambiguity diagnostic and source positions. I found no unsupported dependency or infrastructure prerequisite in that remedy. The evidence establishes a compatibility/performance correction, rather than a new semantic selection policy.

Argument recovery and continued validation likewise address a necessary correctness boundary: a permissible dependent rejection cannot license suppressing independent errors. The implementation applies this principle to actuals, defaults and patterns, but leaves the callable-signature path incomplete; P2-1 is a concrete manifestation.

No backend, migration, naming-policy or dependency edit was identified. Final graph API exposure and final documentation remain Gate C obligations. They do not excuse the callable failure-boundary defect.

## 1. Findings

### [P2-1] Early callable mismatch suppresses independent remaining signature errors

**Location:** `garns/frontend/creation_conditions.py:185–201`, `CreationConditions.evaluate.supports.probe_call`.

**Violated invariant:** Nondependent malformed lookup/type errors remain hard even when discovered through a dependent probe. A permitted dependent mismatch must not terminate validation before independent required signature obligations are checked.

The standalone callable adapter resolves and compares each expected parameter type in supplied-argument order. At the first mismatch it immediately raises a dependent `EvaluationError`. This prevents resolution of later formal types and the return type. The enclosing `supports` converts that mismatch into false, allowing outer candidate fallback while concealing an independent malformed signature.

**Reproduction:**

```garns
module P {
    public predicate check(x:Integer,y:Unknown)=true
}

module F<module M> {
    record Fallback {id:Integer}
}

specialize<module M> module F<M>
    requires supports(M.check("x",1))
{
}

create F<P> as x
```

Through `collect_modules` followed by `create_components`, this produces:

- No error diagnostics.
- One candidate rejection.
- Successfully created `Fallback`.

The first argument's dependent mismatch prevents resolving the independent `Unknown` type.

Controls confirm the scheduling defect:

- Replacing `"x",1` with `1,1` reports `unknown name: Unknown`.
- Supplying the same named bindings as `y=1,x="x"` reports `unknown name: Unknown`.
- The Ref/Symbol route reports `E_NAME: unresolved identifier Unknown` for the original failing case.
- With `requires pure function check(x:Integer):Unknown`, probing `M.check("x")` also silently accepts fallback: the parameter mismatch conceals the independent return-type error.

Thus equivalent supplied bindings can change whether the malformed signature is diagnosed.

**Impact:** Invalid needed callable signatures are accepted through standalone validity probes, with observable disagreement between representations and argument-order-dependent diagnostics. An outer dependent receiver grants failure permission to an unrelated declaration error.

**Required correction:** Complete required parameter-type and return-type validation before allowing a retained dependent call mismatch to escape. Preserve receiver-only causality for mapping/arity errors and do not execute callable bodies. Use the shared scheduling/error-priority discipline where practical; do not merely broaden dependence or catch hard diagnostics.

**Closure/regression tests:** Add both-route fixtures for the reproduction, its reversed named-argument order, and the malformed return-type variant. Every malformed-signature case must emit a hard diagnostic with no accepted fallback. Retain controls where all signature types are valid and the dependent wrong argument type legitimately rejects only the candidate. Run the focused concepts and call-binding suites.

**Root classification:** Local callable-adapter validation scheduling defect; bounded correction within the existing shared failure model. This evidence does not establish an architectural redesign requirement.

## 2. Invariant analysis

The remaining attacks did not produce another finding:

- **Actual/default/pattern recovery:** The shared formal scheduler retains typed dependent failures while inspecting subsequent slots and excess syntax. Existing cross-route boundary fixtures exercised independent unknown names and invalid expressions after recoverable failures, including defaults and specialization patterns.
- **Receiver-only arity:** Fixed-target arity remains hard despite dependent argument contents; dependent receiver-signature failures can reject the candidate. Existing tests cover these distinctions.
- **Selected-body barriers and alias transparency:** Direct, named and alias-mediated fixtures keep nested ambiguity, selected non-alias schema errors, unsupported evaluation, cycles and exhausted budgets hard. Dependent pre-body formation/no-body failures preserve permitted fallback.
- **Pending discharge:** Conditions remain pending with unbound environments and are rechecked after concrete binding. Creation rejects retained pending arguments; the concrete positive/missing-member controls pass.
- **Speculative isolation:** Journals restore lists, maps, sets and publication hooks while preserving container identity. Rejected outer guards leave no accepted condition events or reusable success-cache residue in the exercised cases. Subsequent ordinary resolution checks and publishes the previously probed definition normally.
- **No allocation:** Probe instrumentation exercises standalone creation without allocating probed components. The promoted route uses its probe-specific creation-validation path and rollback checks.
- **Identity and provenance:** Exercised captured receivers produce distinct Boolean results, while equivalent constant arguments share canonical application identity and retain per-use provenance. Receiver-specific runtime-use checks remain separate from staged compile-time condition evidence.
- **Full duplicate normalization:** Formation-only closed-pattern normalization is isolated from target selection and reference publication in the inspected implementation and fixtures.
- **Parser equivalence:** The public-template normalization regression passes; genuine application/comparison ambiguity still raises a parser error. The inspected normalization collapses reference derivations rather than selecting an eligibility branch.

These passing checks support the existing boundaries but do not compensate for P2-1.

## 3. Risks and next action

The passing focused suite lacks the independent-signature-after-dependent-mismatch combination demonstrated here. Broader suite success would not close that gap.

Final graph exposure and final coverage/documentation acceptance remain outside this gate. No conclusion is drawn about the separately running complete unit suite.

The next action is one bounded remediation for P2-1, followed by this reviewer's reproduction-based closure check at a newly settled tuple.
