# Concepts Gate A — State-AXIS REVIEW

**Review object:** `bf9ed9e38095b09e8f1bfe5212999525c95f14ae..4490904b6b7424eda4d452c0c4b4ab7e4267b36a`; Concepts Gate A remediation round 2, not accepted. Controlling documents: `dev-docs/Concepts-DRAFT.md` and `Concepts-ImplementationPlan-DRAFT.md`.

**Baseline:** Workspace `D:/projects/limbo/garns-wz` at `6e3cc85a9c99941bdfe929da19a2a96e2a25215e`; member `D:/projects/limbo/garns-wz/garns` at `4490904b6b7424eda4d452c0c4b4ab7e4267b36a`. Sources were read from the tracked working tree and exact remediation diff. Both HEADs and cleanliness were verified at review start and end. Only the two authorized untracked round-2 review prompts were present.

**Date:** 29 October 2026

**Axis:** Speculative state and failure isolation: causal failure classification, pending discharge, rollback, selected-body barriers and identity. Independent, adversarial, read-only. The other axis runs in parallel; nothing here relies on it. Filed verbatim by the lane owner.

**Verdict: NO-GO** — both previously open State findings close, and original closures hold, but one new P2 finding blocks. P2-6 is local and admits a bounded correction within the existing `ExpressionType`/`probe_expression` contract. No new architectural root was established. I pre-commit to GO on a revision resolving P2-6 as specified, with focused regressions passing and no new blocking regression.

---

## Prior-finding closure table

| State finding | Independent verification at this tuple | Disposition |
|---|---|---|
| P2-1: Reference `supports` accepts invalid operand types | Closed arithmetic, unary, logical and comparison counterexamples remain hard errors through both routes. Dependent invalid counterparts retain candidate fallback. | **Closed; closure retained** |
| P2-2: Candidate expression `supports` invokes constant evaluation | `supports(1/0)` succeeds with promoted `_evaluate` or candidate `CreationBinder.resolve_constant` patched to raise. Integer-member division is supported. `evaluate(1/0)` retains its unsupported diagnostic. | **Closed; closure retained** |
| P2-3: Candidate probes discard nested causal environment | Original integer-member mixed-kind fixture and dependent unary/logical/comparison controls select primary fallback with recorded rejection. | **Closed; closure retained** |
| P2-4: Dependent parent operands conceal independent type errors | Original string-member division by `true`, logical integer sibling, both operand orders, and mixed-list permutations now produce hard diagnostics through both routes. Nested wrapping of the independently invalid list also remains hard. Genuine dependent mismatch retains fallback. | **Closed** |
| P2-5: Candidate lookup rejection escapes sibling checking | All three original fixtures now produce hard independent diagnostics in both routes, including reversed sibling order. Missing-member-only probes still reject the specialization and permit primary fallback. Unsupported siblings remain hard in both orders. | **Closed** |

## Changed-range analysis

Reviewed remediation range: `90b97098f53a0bb3e0a738e2ee16ab7ebfb80d01..4490904b6b7424eda4d452c0c4b4ab7e4267b36a`.

Production changes are confined to:

- `frontend/concepts.py`: distinguishes entity references from primitive value operands and bridges permitted lookup rejection into the checker’s typed error channel.
- `frontend/creation_conditions.py`: transports permitted `SubstitutionFailure` into `EvaluationError` so independent siblings are checked.
- `frontend/expression_probe.py`: completes parent operand admission before choosing failure, and derives list conflicts from incompatible pairs with independent evidence preferred.

These changes repair the previously demonstrated causal-classification defects. They retain the shared validity service, existing immutable description type, constant evaluator ownership and substitution boundaries.

The additional pending nested-list attack below reaches the same existing list-description machinery. Its correction requires local handling of partially known nested type identities; no new interface, architecture or declaration-family expansion is necessary.

## 0. Evidence base

Read or retained from this continuing review:

- Workspace/member instructions and review-loop skill.
- Canonical round-2 State prompt, original State report, own filed round-1 report, and merged remediation plans.
- Concepts design, implementation plan, Gate A checkpoint, integration baseline and syntax contract.
- ExpressionValues normative immediate-substitution boundary and failure table.
- Complete remediation diff in the three production files above.
- Shared expression-probe tests, promoted validity tests, candidate concept tests, condition dispatch and relevant selected-body regressions.
- Previously inspected substitution contexts, journals, candidate probe support and value-evaluator ownership.

Executed from the member root:

- `../.venv/Scripts/python.exe -B -m unittest discover -s tests -p test_concept*.py` — **56 passed**.
- Analogous `test_expression_probe.py` — **12 passed**.
- Analogous `test_creation_sfinae.py` — **19 passed**.
- In-memory parser-authored probes through `Resolver.run()` and `collect_modules()` → `create_components()` for all original and round-1 State counterexamples, permutations, reversed operands, nested lists, dependent fallback controls and unsupported siblings.
- Instrumented division probes verifying the validity/computation separation.
- Direct shared-checker reproduction of the pending nested-list defect.
- Exact start/end HEAD and source-cleanliness checks.

An extra probe batch intentionally asserting dependent nested-list fallback stopped on the promoted hard diagnostic described in P2-6. That case was then isolated and reproduced independently, including a valid concrete binding and a generic-only declaration.

No files were written, Git mutations made, or current peer report consulted. Full-suite results were not inferred.

## Problem, requirement provenance, and scope

Original operator authority authorizes concepts, Boolean values, explicit validity/evaluation modes, candidate-local and family guards, and concept specialization through shared services. Gate A includes the common core and first concept/module adapters.

The requested outcome requires genuinely unbound conditions to remain pending until binding. The Concepts design’s “Conditions and validity probes” section expressly states that an unbound parameter is neither false nor silently satisfied. The implementation plan likewise requires pending-state preservation and concrete discharge.

The remediation uses authorized frontend and test components. No external dependency, backend, migration or infrastructure prerequisite was added. Existing supported resolution routes suffice; the remaining defect has a localized correction.

Broad all-kind integration, runtime callable completion, graph exposure and final documentation remain deferred. P2-6 concerns nested list syntax already admitted and tested by the shared validity core, rather than demanding a deferred feature.

## 1. Findings

### [P2-6] Pending nested-list element types are compared as concrete incompatible types

**Location:** `garns/frontend/expression_probe.py:134–150`, particularly the direct kind comparison at line 141 and nested list description construction at line 150.

**Violated invariant:** A partially known type derived from an unbound operand must remain pending. Unknown nested element identity must not establish a hard mismatch against a known compatible list type.

**Reproduction:**

```garns
module P {
    public alias enabled = (1);
}

module F<module M>
    requires supports([[M.enabled], [1]])
{}

export create F<P> as x
```

The promoted route emits:

```text
E_CONSTANT_OPERAND_TYPE: list elements require matching types
```

The candidate route succeeds without diagnostics.

The promoted diagnostic also occurs if the concrete creation is removed, leaving only the valid generic declaration.

During generic checking, `[M.enabled]` becomes a pending description with kind `('list', None)`. The outer list treats that tuple as a known concrete kind and compares it directly with `('list', ValueKind.INTEGER)`. Their inequality produces a hard error despite the concrete binding making both inner lists integer lists.

A direct shared-checker probe reproduces the same result:

```python
probe_expression(
    syntax_for('[[member], [1]]'),
    lambda node: ExpressionType(None, frozenset(), True),
)
```

It raises `OPERAND_TYPE` with an empty causal set instead of returning a pending type description.

The analogous nested string fixture fails the same way. By contrast, a simple list such as `[M.enabled, "x"]` retains the intended dependent behavior.

**Impact:** The supported promoted validator rejects valid generic declarations and valid concrete applications. Pending-state handling disagrees between entry paths.

**Required correction:** Preserve partially known nested list element types during compatibility checks. Distinguish an unknown nested element identity from a proven incompatible type, while continuing to diagnose independently conflicting known siblings. A bounded recursive comparison/refinement inside the existing `ExpressionType` and `probe_expression` representation suffices.

**Closure/regression test:**

- Require the generic-only declaration above to remain pending without diagnostics.
- Bind `M.enabled` to integer and require successful concrete resolution through both routes.
- Repeat with matching string inner lists and reversed element order.
- Keep a specialization with genuinely incompatible concrete nested lists and require dependent rejection/fallback.
- Retain hard rejection of nested independently conflicting lists, including the P2-4 permutations.

**Root classification:** New local pending-type compatibility defect. It does not require an architecture change, a new shared interface, or additional declaration-family integration.

## 2. Invariant analysis

- **Independent versus dependent failure:** The original P2-4 and P2-5 attacks now produce the intended hard diagnostics. Missing-member-only and genuine dependent type errors retain fallback.
- **Unsupported failures:** Unsupported comparison siblings remain hard even when another sibling first fails dependently. Reversing their order does not change classification.
- **Validity versus computation:** Instrumented `supports(1/0)` succeeds without invoking operand computation; `evaluate(1/0)` retains its hard unsupported diagnostic.
- **Pending discharge:** Existing scalar pending regressions pass. The new nested-type attack exposes the narrower failure in P2-6.
- **Rollback:** Probed promoted contexts restore empty frames/tokens and zero speculation after errors and fallback. Inspection retains the adapter `finally` restoration paths.
- **False results and identity:** Passing concept regressions retain selected false results, captures/defaults and terminating recursive specialization. No false/pending success cache or identity merge was demonstrated.
- **Selected-body barriers:** All 19 creation-SFINAE tests pass, including selected-body hard-error behavior. The new lookup bridge catches only permitted typed substitution failure; it does not introduce a general exception catch.

## 3. Risks and next action

Aggregate focused tests remain insufficient for nested pending type descriptions: the shared tests cover concrete nested lists and scalar pending operands, but not their combination.

The next action is a bounded local correction for P2-6 with the specified regression cases, followed by a settled re-verdict under the review-loop rule permitting a further correction round confined to non-architectural issues. This report does not authorize implementation or any architectural change.
