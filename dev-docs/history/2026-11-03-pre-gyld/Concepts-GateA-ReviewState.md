# Concepts Gate A — State-AXIS REVIEW

**Review object:** `bf9ed9e38095b09e8f1bfe5212999525c95f14ae..30bb6efe5777a54b350d6a5b1eba2742317b85ea`; Concepts Gate A, implementation checkpoint not yet accepted; controlling `dev-docs/Concepts-DRAFT.md` and `Concepts-ImplementationPlan-DRAFT.md`.

**Baseline:** Workspace `D:/projects/limbo/garns-wz` at `cec570ff711cfca090a42a9c030e9347e79d5c67`; member `D:/projects/limbo/garns-wz/garns` at `30bb6efe5777a54b350d6a5b1eba2742317b85ea`. Sources were read from the clean tracked working tree and the exact baseline-to-HEAD diff. Both HEADs and cleanliness were verified at review start and end. Only the two authorized, untracked Gate A prompt documents were present.

**Date:** 29 October 2026

**Axis:** Speculative state and failure isolation: rollback, observer effects, causal tokens, pending discharge, selected-body barriers, false/error separation, cycles, and captured identity. Independent, adversarial, read-only. The other axis runs in parallel; nothing here relies on it. Filed verbatim by the lane owner.

**Verdict: NO-GO** — three P2 findings block. All three are local adapter defects, not demonstrated architectural failures. I pre-commit to GO on a revision that resolves P2-1, P2-2 and P2-3 as specified, with their regression tests passing and no new blocking regression.

---

## 0. Evidence base

Read:

- Workspace/member `AGENTS.md`, workspace `AGENTS_GWZ.md`, and the review-loop `SKILL.md`.
- Canonical `Concepts-GateA-PromptState.md`.
- `Concepts-DRAFT.md`, `Concepts-ImplementationPlan-DRAFT.md`, `Concepts-GateA-Checkpoint.md`, `Concepts-IntegrationBaseline.md`, and `Concepts-SyntaxContract.md`.
- `ExpressionValues-DRAFT.md`, especially its normative immediate-substitution boundary and failure table.
- Complete new condition adapters: `frontend/concepts.py`, `conditions.py`, and `creation_conditions.py`.
- `values/evaluator.py`, `frontend/substitution_context.py`, `creation_probe.py`, and `constant_values.py`.
- Changed binding/selection paths in `creation_binding.py`, `creation_selection.py`, `specialization.py`, `templates.py`, `semantics.py`, and relevant resolver/model state.
- `tests/test_concepts.py`, `test_concepts_candidate.py`, and `test_concept_conditions.py`.

Executed from the member root:

- `../.venv/Scripts/python.exe -B -m unittest discover -s tests -p test_concept*.py` — 40 tests passed.
- Analogous `test_creation_sfinae.py` discovery — 19 tests passed.
- Analogous `test_boolean_values.py` discovery — 8 tests passed.
- In-memory, parser-authored Python probes through both `Resolver.run()` and `collect_modules()` → `create_components()`:
  - Unsupported constant operators under `supports`.
  - Ill-typed arithmetic, logical, and comparison expressions under `supports`.
  - Dependent expression errors in specialization guards, comparing `supports` with `evaluate`.
  - Captured concept forwarding across `Outer<1>` and `Outer<-1>`.
  - Missing-member short-circuit rejection and restoration of substitution state.

No files were written, no build or Git mutation was performed, and no current peer report was read. Full-suite results were not inferred.

## Problem, requirement provenance, and scope

The supplied original-authority excerpt authorizes concepts implementation on main, shared algorithms with thin representation adapters, BooleanValue, explicit `supports`/`evaluate`, candidate-local guards, primary-only family guards, and concept specialization with eligibility filtering.

The concrete problem is supplying reusable resolution-time conditions without conflating semantic validity with constant truth or weakening existing substitution boundaries. Gate A expressly includes the common evaluator and the first concept/module adapters in both representations.

The changed components fall within the authorized grammar/parser, values, frontend, tests, and documentation boundary. No dependency, backend, migration, branch, or infrastructure prerequisite was introduced. The integration baseline documents an accepted supported route; this review found no need for external changes.

Localized remedies suffice: add real expression type validation to the reference probe adapter, replace candidate probe evaluation with validity checking, and preserve the nested probe’s causal environment. Implementing additional constant operators would not remedy the mode distinction.

Broad all-kind completion, runtime/body certification, graph exposure, and final documentation remain deferred. The findings below concern expression probes already accepted by the implemented first adapters, rather than demanding those deferred outcomes.

## 1. Findings

### [P2-1] Reference `supports` accepts expressions with invalid operand types

**Location:** `garns/frontend/concepts.py:56–71`, especially the call to `expression` at line 70; `garns/frontend/semantics.py:436–450`.

**Violated invariant:** `supports` must resolve and type-check its operand. Successful name traversal alone does not establish semantic well-formedness.

**Reproduction:**

```garns
module F<type T> requires supports(1 + "x") {}
export create F<Text> as x
```

Through `Resolver.run()`, this produces no diagnostics and creates one component. The same result occurs with:

```garns
supports(not 1)
supports(1 and 2)
supports(1 < "x")
```

The shared value contracts reject these operand combinations. The candidate adapter also diagnoses them.

The reference adapter delegates to semantic branches that merely visit arithmetic children or return Boolean for logical structures, without enforcing the operand-kind rules. It then turns any nondependent result into `True`.

**Impact:** Invalid expressions satisfy guards and can select a specialization or admit a component. The two public resolution routes disagree.

**Required correction:** Give `supports` genuine operand-type validation while retaining unevaluated validity semantics and existing causal failure classification. Closed malformed expressions must remain hard diagnostics; invalid dependent expressions must follow the permitted false/rejection path.

**Closure/regression test:** Run all four expressions through both representations. Assert that none satisfies `supports`. Add a dependent wrong-kind specialization fixture with a viable primary, and verify rejection/fallback rather than acceptance or an unrelated hard failure.

**Root classification:** Local reference adapter/type-checking defect.

### [P2-2] Candidate expression `supports` invokes constant evaluation

**Location:** `garns/frontend/creation_conditions.py:69–88`, especially line 87.

**Violated invariant:** `supports` checks semantic validity without computing the operand; constant-evaluator support is not a prerequisite for validity.

**Reproduction:**

```garns
module F<type T> requires supports(1 / 0) {}
export create F<Text> as x
```

The reference route accepts the expression as a validity probe without division execution. The standalone candidate route reports:

```text
DiagnosticCode.UNSUPPORTED: unsupported constant operator /
```

The same discrepancy occurs for `supports(M.enabled / 0)` with `M.enabled` bound to an integer alias.

The candidate adapter sends nonreference operands to `binder.resolve_constant`, which traverses and computes supported operations and rejects operations outside the constant evaluator’s whitelist.

**Impact:** A valid runtime expression becomes a hard compiler-operation failure under `supports`. The implementation collapses the selected validity/evaluation distinction and produces entry-path incompatibility.

**Required correction:** Resolve and type-check nonreference operands without constant computation. Preserve the separate hard-error rules for genuinely unsupported validity constructs. Do not extend constant evaluation merely to make this fixture pass.

**Closure/regression test:** Verify that `supports(1 / 0)` succeeds without evaluating division in both routes, while `evaluate(1 / 0)` retains the existing unsupported-evaluation diagnostic. Add instrumentation proving that expression probes do not invoke the constant computation path.

**Root classification:** Local candidate probe dispatch defect.

### [P2-3] Candidate expression probes discard their nested causal environment

**Location:** `garns/frontend/creation_conditions.py:74–87`.

**Violated invariant:** A dependent immediate-substitution failure must carry the active probe’s causal token so that a failed specialization guard rejects that candidate instead of becoming a hard error.

**Reproduction:**

```garns
module P { public alias enabled = (1); }
module F<module M> {}

specialize<module M> module F<M>
    requires supports(M.enabled + "x")
{}

export create F<P> as x
```

The standalone route reports the hard error `expected IntegerValue`, records no candidate rejection, and fails the creation.

Changing only `supports` to `evaluate` produces no error and records a substitution rejection, permitting the primary fallback.

`supports` creates a nested candidate and installs a token-marked `active_environment[0]`. Its reference-resolution branch uses that environment, but its nonreference branch passes the original `environment` to `resolve_constant`. The resulting operand error lacks the nested probe’s token, so its substitution frame cannot reject it.

**Impact:** The shape of an operand changes recovery behavior: a dependent malformed expression aborts resolution instead of excluding one candidate. A viable fallback cannot be selected.

**Required correction:** Carry the nested probe’s environment and causal evidence through every validity-expression operation and lookup. Preserve independent malformed-expression errors as hard diagnostics. This requirement remains necessary when replacing the evaluation path identified in P2-2.

**Closure/regression test:** Run the fixture through the corrected standalone route and require successful primary fallback with a recorded candidate rejection. Include a corresponding closed expression, such as `supports(1 + "x")`, and require a hard diagnostic to prove the fix does not broaden rejection permissions indiscriminately.

**Root classification:** Local causal-environment propagation defect, distinct from choosing evaluation instead of validity checking.

## 2. Invariant analysis

- **False versus error:** Existing tests preserve selected false concept results without retrying the primary concept. The reproduced defects concern validity/type checking and causal error classification, rather than a demonstrated false-result cache.
- **Short-circuiting:** The concept suite and additional missing-member fixture preserve false-left `and` suppression. The candidate route records rejection and uses the primary fallback without looking up the guarded right operand.
- **Rollback and context restoration:** After the additional reference-route capture, short-circuit, and nested alias-member probes, substitution tokens and frames were empty and `speculating` was zero. The adapters use `finally` restoration and shared journals. These attacks did not demonstrate leaked context state.
- **Observer/reference isolation:** Reference probes disable observer/reference hooks inside their journals; candidate probes retain references until explicit commit. No observer leak was reproduced. This is narrower than a complete graph-exposure acceptance claim.
- **Pending discharge:** Existing tests retain generic requirements as obligations and reject the same false requirement after concrete binding. No pending-as-success cache was demonstrated.
- **Cycles and budgets:** Both representations route named concept expansion through bounded expansion guards. The concept suite’s cycle and terminating recursive-specialization cases pass; no cycle bypass was reproduced.
- **Captured identity:** The two-creation capture probe distinguishes positive and negative outer bindings: the positive capture succeeds and the negative capture produces the expected false requirement. It did not merge those captured contexts into one result.
- **Selected-body barriers:** Shared substitution contexts explicitly mask outer rejection permission in selected bodies; the focused creation-SFINAE suite passes. This review does not claim exhaustive body certification for the deferred declaration inventory.

## 3. Risks and next action

The focused suites pass despite all three counterexamples, so their current coverage does not establish the validity/evaluation boundary for general expression operands. Full all-kind integration and graph/reference acceptance remain future gates.

The next action is one bounded remediation patch for P2-1 through P2-3, with the specified cross-route regressions, followed by this axis’s verification of the original counterexamples at a newly settled tuple.
