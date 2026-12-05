# Concepts Gate A — State-AXIS REVIEW

**Review object:** `bf9ed9e38095b09e8f1bfe5212999525c95f14ae..90b97098f53a0bb3e0a738e2ee16ab7ebfb80d01`; Concepts Gate A remediation round 1, not accepted. Controlling documents: `dev-docs/Concepts-DRAFT.md` and `Concepts-ImplementationPlan-DRAFT.md`.

**Baseline:** Workspace `D:/projects/limbo/garns-wz` at `6d470128a1a5cdbc5f0355593db3746e90394645`; member `D:/projects/limbo/garns-wz/garns` at `90b97098f53a0bb3e0a738e2ee16ab7ebfb80d01`. Sources were read from the tracked working tree and Git diffs. Both HEADs and source cleanliness were verified at start and end; only the two authorized untracked round-1 review prompts were present.

**Date:** 29 October 2026

**Axis:** Speculative state and failure isolation, including causal failure classification, rollback, pending discharge, selected-body barriers and captured identity. Independent, adversarial, read-only. The other axis runs in parallel; nothing here relies on it. Filed verbatim by the lane owner.

**Verdict: NO-GO** — all three original State findings close, but two new P2 findings block. Both new roots are local implementation defects, not demonstrated architectural failures. I pre-commit to GO on a revision resolving P2-4 and P2-5 as specified, with focused regressions passing and no new blocking regression.

---

## Prior-finding closure table

This fresh replacement reviewer inherited the original State report and independently reran its counterexamples.

| Original finding | Verification on corrected tree | Disposition |
|---|---|---|
| P2-1: Reference `supports` accepts invalid operand types | Both routes reject closed `1+"x"`, `not 1`, `1 and 2`, and `1<"x"` with hard operand-type diagnostics and no candidate rejection. With integer `M.enabled`, dependent arithmetic, logical and comparison errors reject the specialization and permit primary fallback. | **Closed** |
| P2-2: Candidate expression `supports` invokes constant evaluation | `supports(1/0)` succeeds in both routes. Promoted evaluation succeeds while `_evaluate` is patched to raise; candidate evaluation succeeds while `CreationBinder.resolve_constant` is patched to raise. Integer-member `supports(M.enabled/0)` succeeds. `evaluate(1/0)` retains the unsupported-operator diagnostic in both routes. | **Closed** |
| P2-3: Candidate expression probes discard nested causal environment | Original integer-member `supports(M.enabled+"x")` fixture succeeds through primary fallback with a recorded candidate rejection in both routes. Corresponding closed malformed expressions remain hard. Additional dependent unary/logical/comparison cases also fall back. | **Closed** |

## Changed-range analysis

Compared with the originally reviewed member `30bb6efe5777a54b350d6a5b1eba2742317b85ea`, remediation adds `frontend/expression_probe.py`, routes both condition adapters through it, strengthens promoted call argument validation, and changes guard/duplicate handling in `semantics.py`, `specialization.py` and `template_core.py`.

The new validity service statically traverses expression operands and returns immutable type/dependence descriptions. Constant computation and Boolean condition composition remain in the value evaluator. This separation repairs the original mode conflation.

The changed call graph introduces two remaining failure-classification gaps:

1. Parent-level type validation does not consistently prioritize independent invalid operands over dependent errors.
2. Candidate reference failures can bypass the validity traversal’s sibling validation entirely.

These defects affect the implemented shared core and first adapters, within Gate A’s scope.

## 0. Evidence base

Read:

- Workspace/member `AGENTS.md`, workspace `AGENTS_GWZ.md`, and review-loop `SKILL.md`.
- Canonical `Concepts-GateA-PromptState-1.md`.
- Original `Concepts-GateA-ReviewState.md` and merged `Concepts-GateA-RemPlan-1.md`.
- `Concepts-DRAFT.md`, implementation plan, Gate A checkpoint, integration baseline and syntax contract.
- `ExpressionValues-DRAFT.md`, particularly the normative immediate-substitution boundary and failure table.
- Complete `expression_probe.py`, `concepts.py`, `creation_conditions.py`, `creation_probe.py`, and `substitution_context.py`.
- Relevant `creation_binding.py` resolution/failure paths and remediation diff in `semantics.py`.
- `values/evaluator.py`, including independent-subtree validation.
- Concept, candidate-validity and expression-probe regression tests.

Executed from the member root:

- `../.venv/Scripts/python.exe -B -m unittest discover -s tests -p test_concept*.py` — **51 passed**.
- Analogous `test_expression_probe.py` — **9 passed**.
- Analogous `test_creation_sfinae.py` — **19 passed**.
- Analogous `test_boolean_values.py` — **8 passed**.
- In-memory parser-authored probes through `Resolver.run()` and `collect_modules()` → `create_components()` reproducing every original State counterexample, division instrumentation, parent-level independent errors, and dependent lookup followed by independent malformed siblings.
- Direct in-memory shared-checker probes confirming the causal-token behavior underlying P2-4.

No files were written, builds performed, or Git mutations made. No current peer report was consulted. Full-suite results were not inferred.

## Problem, requirement provenance, and scope

The supplied original operator authority authorizes concepts implementation, Boolean values, explicit `supports`/`evaluate`, candidate-local guards, primary-only family guards, and concept specialization through shared services.

The concrete problem is supplying reusable resolution-time conditions while preserving the distinction between validity and computation, and between dependent candidate rejection and hard independent errors. The controlling design and ExpressionValues failure table explicitly prohibit hiding malformed nondependent expressions merely because they are encountered during a probe.

The remediation stays within authorized frontend, shared validity, tests and documentation components. No dependency, backend, migration or infrastructure prerequisite was introduced. The accepted integration baseline and successful focused tests establish a supported existing route; no external change is necessary.

Localized corrections suffice for the findings below: complete parent-level independent type validation, and transport candidate lookup failures into the checker’s typed failure channel before deciding probe falsehood. Broad runtime callable completion, all-kind integration, graph exposure and final acceptance coverage remain deferred. Neither finding demands those outcomes.

## 1. Findings

### [P2-4] Parent type validation lets dependent operands conceal independent type errors

**Location:** `garns/frontend/expression_probe.py:98–100`, `115–119`, and `126–129`.

**Violated invariant:** Only failures causally dependent on substituted arguments may reject a candidate. Independent malformed operands must remain hard diagnostics, including when a different operand also fails dependently.

**Reproduction:**

```garns
module P {
    public alias enabled = ("s");
}

module F<module M> {}

specialize<module M> module F<M>
    requires supports(M.enabled / true)
{}

export create F<P> as x
```

The standalone candidate route reports no error and records one candidate rejection, accepting primary fallback.

Both operands are invalid for division. The substituted string operand is dependent, but literal `true` is independently invalid. The checker raises on the left operand before examining the right operand’s admission, so the dependent error hides the independent one.

A separate manifestation is:

```garns
requires supports([M.enabled, 1, "x"])
```

The candidate route again accepts fallback without diagnostics. The closed siblings `1` and `"x"` already make the list invalid independently of `M.enabled`; nevertheless, line 129 attaches the union of every element’s causal tokens.

Direct shared-checker probes confirm that `[member,1,"x"]`, `member / true`, and `member and 1`, with a dependent string `member`, produce operand errors carrying the dependent token.

The promoted route emits hard diagnostics for the parser-authored examples during its broader checking, while the candidate route silently accepts fallback. This is observable route incompatibility.

**Impact:** Invalid programs are accepted through the candidate route, and parent type errors receive overly broad rejection permission.

**Required correction:** Validate all operand admissions before selecting a dependent failure. For homogeneous lists, validate independent known siblings together before allowing a dependent mismatch to escape. Preserve operation-local causal evidence; the mere presence of a substituted element is insufficient.

**Closure/regression test:** Run the division, logical and mixed-list examples through both routes, including reordered operands/elements. Require hard diagnostics and no successful fallback. Retain the original genuinely dependent `M.enabled+"x"` fallback regression.

**Root classification:** New local shared-checker causal-classification defect.

### [P2-5] Candidate lookup rejection escapes before independent siblings are checked

**Location:** `garns/frontend/creation_conditions.py:89`, `108–118`; interaction with `garns/frontend/expression_probe.py:70–79`.

**Violated invariant:** A dependent lookup failure in a validity expression must not prevent validation of independent malformed siblings.

**Reproduction:**

```garns
module P {}
module F<module M> {}

specialize<module M> module F<M>
    requires supports(M.Missing + Unknown)
{}

export create F<P> as x
```

The standalone candidate route reports no errors and records one candidate rejection. The independent unknown name `Unknown` disappears behind the earlier missing dependent member.

The same silent fallback occurs for:

```garns
supports([M.Missing, Unknown])
supports(M.Missing and (1 + "x"))
```

The promoted route emits the expected hard `E_NAME` or `E_CONSTANT_OPERAND_TYPE` diagnostic for these fixtures.

`probe_reference` calls `binder.resolve` directly. A permitted missing-member failure raises `SubstitutionFailure`, whereas the shared traversal collects only `EvaluationError`. The exception therefore bypasses sibling traversal and reaches the outer `except SubstitutionFailure`, which immediately returns false.

This differs from P2-4: no parent-level type decision is reached. The typed lookup-failure transport is missing before traversal can perform its existing independent-error check.

**Impact:** An independent unknown declaration or malformed closed expression can be silently concealed, permitting an otherwise invalid program to use primary fallback.

**Required correction:** Adapt permitted candidate lookup failures into the checker’s typed error/dependence channel, preserving causal provenance. Finish independent sibling validation before converting the resulting dependent failure into false. Keep body errors, ambiguity, unsupported constructs and unexpected exceptions hard.

**Closure/regression test:** Run all three fixtures through both routes and require hard independent diagnostics. Reverse sibling order as well. Also retain a missing-member-only fixture that must still reject just the specialization and select its primary.

**Root classification:** New local candidate-adapter failure-transport defect.

## 2. Invariant analysis

- **Validity versus computation:** Original division counterexamples now pass without operand computation; evaluated division retains its hard unsupported diagnostic.
- **False versus error:** Selected false concept results remain false rather than retrying the concept primary in the passing concept suite. P2-4/P2-5 concern errors incorrectly reduced to candidate nonviability.
- **Causal tokens:** The original nested-environment defect is repaired. The new attacks demonstrate incomplete independent-error validation despite correctly propagated tokens.
- **Rollback and restoration:** After the original dependent arithmetic, unary, logical and comparison probes, promoted substitution frames and tokens were empty and `speculating` was zero. Inspection confirms `finally` restoration of probe environments and journal rollback.
- **Observer/reference isolation:** Promoted probes disable reference/observer hooks under the shared journal; candidate probes buffer references in nested probes. No new observer leak was reproduced.
- **Pending discharge and identity:** Existing concept regressions cover pending binding, captured/defaulted forwarding and selected false preservation. No pending-as-success cache or capture merge was demonstrated by this review.
- **Cycles and budgets:** Named concept expansion still uses shared expansion guards; recursive and cycle regressions pass.
- **Selected-body barriers:** The shared context retains hard body frames, and all 19 focused creation-SFINAE tests pass. The proposed P2-5 correction must preserve that boundary rather than broadly catching failures.

## 3. Risks and next action

The focused suites pass while the new independent-sibling counterexamples fail, so aggregate green results do not establish the causal failure boundary. Full all-kind integration and graph acceptance remain future-gate work.

The next action is one bounded remediation patch addressing P2-4 and P2-5, followed by same-axis verification of these counterexamples and the inherited closure regressions at a newly settled tuple.
