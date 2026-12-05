# Concepts Gate A — State-AXIS REVIEW

**Review object:** `bf9ed9e38095b09e8f1bfe5212999525c95f14ae..31b22dbb0929850cdae342ad6c7bdce14add118d`; Concepts Gate A, final local-only exception re-verdict. Controlling documents: `dev-docs/Concepts-DRAFT.md` and `Concepts-ImplementationPlan-DRAFT.md`.

**Baseline:** Workspace `D:/projects/limbo/garns-wz` at `96062b9cc6f8817fda65eaae7e50a0c53c356ef9`; member `D:/projects/limbo/garns-wz/garns` at `31b22dbb0929850cdae342ad6c7bdce14add118d`. Sources were read from the tracked working tree and exact remediation diff. Both HEADs and cleanliness were verified at start and end. Only the two authorized untracked local-exception review prompts were present.

**Date:** 29 October 2026

**Axis:** Speculative state and failure isolation, including pending discharge, causal rejection, rollback, selected-body barriers and identity. Independent, adversarial, read-only. The other axis runs in parallel; nothing here relies on it. Filed verbatim by the lane owner.

**Verdict: GO** — all six inherited State findings are closed; no new findings. This verdict covers Gate A’s shared core and first adapters only.

---

## Prior-finding closure table

| State finding | Verification at this tuple | Disposition |
|---|---|---|
| P2-1: Reference validity accepts invalid operand types | Closed arithmetic, unary, logical and comparison expressions remain hard errors through both routes. Dependent invalid counterparts retain specialization rejection and primary fallback. | **Closed; retained** |
| P2-2: Candidate validity invokes constant computation | Instrumented `supports(1/0)` succeeds without promoted operand evaluation or candidate `resolve_constant`. `evaluate(1/0)` retains its unsupported diagnostic. Member-division regression also passes. | **Closed; retained** |
| P2-3: Candidate probes lose nested causal environment | Original integer-member mixed-kind fixture and dependent unary/logical/comparison controls fall back with recorded candidate rejection. | **Closed; retained** |
| P2-4: Dependent parent operands conceal independent errors | Division/logical cases in both orders and independently conflicting list permutations remain hard through both routes, including nested list conflicts. | **Closed; retained** |
| P2-5: Candidate lookup rejection skips independent siblings | Original lookup-plus-unknown, list-plus-unknown and malformed logical sibling cases remain hard in both orders. Missing-member-only controls retain fallback. | **Closed; retained** |
| P2-6: Pending nested-list identities become hard mismatches | Original generic declaration remains pending without diagnostics. Matching concrete integer/string nested lists pass through both routes in both orders. Genuine dependent nested mismatches reject the specialization; independent nested conflicts remain hard. | **Closed** |

## Changed-range analysis

Reviewed range: `4490904b6b7424eda4d452c0c4b4ab7e4267b36a..31b22dbb0929850cdae342ad6c7bdce14add118d`.

The sole production change is within the list-literal branch of `frontend/expression_probe.py`. Recursive refinement now treats unknown element identity beneath a known list shape as partial information. Independent known siblings are merged separately before all known siblings, preserving hard independent conflicts. Result dependence is cleared only when independent evidence establishes the complete refined shape.

The existing `ExpressionType` interface, adapters, constant evaluator, binder, selection algorithms and mutation boundaries are unchanged. Focused tests add generic/concrete nested-list cases, reversed order, deeper nesting, dependent mismatches and independent conflict permutations.

The correction remains local and non-architectural, within the explicit exception recorded by `Concepts-GateA-RemPlan-3-LocalException.md`. No architectural root was discovered.

## 0. Evidence base

Read or retained from this continuing review:

- Workspace/member instructions and review-loop skill.
- Canonical local-exception State prompt and remediation plan.
- Original State report and own filed round-1 and round-2 reports.
- Concepts design, implementation plan, Gate A checkpoint, integration baseline and syntax contract.
- ExpressionValues immediate-substitution boundary and failure table.
- Complete production/test diff for this revision.
- Existing condition adapters, shared validity service, evaluator and substitution boundaries inspected in the preceding rounds.

Executed from the member root:

- `../.venv/Scripts/python.exe -B -m unittest discover -s tests -p test_concept*.py` — **58 passed**.
- Analogous `test_expression_probe.py` — **14 passed**.
- Analogous `test_creation_sfinae.py` — **19 passed**.
- **37 independent in-memory cross-route controls** through `Resolver.run()` and `collect_modules()` → `create_components()`, covering pending generic declarations, matching concrete integer/string nested lists in both orders, dependent mismatch/fallback, prior malformed-expression and lookup counterexamples, independent nested conflict permutations, and instrumented validity/evaluation controls.
- Exact start/end HEAD and source-cleanliness verification.

No files were written, builds performed, Git mutations made, or current peer report consulted. Full-suite results were not inferred.

## Problem, requirement provenance, and scope

Original operator authority authorizes concepts implementation, explicit validity/evaluation modes, Boolean values, candidate-local and family guards, and specialization through shared services. Gate A reviews the common core and first concept/module adapters.

The concrete remaining problem was rejection of valid generic conditions when a nested list contained an unresolved element type. The controlling design requires unbound conditions to remain pending and discharge after binding; it does not authorize treating partial nested type information as a concrete mismatch.

The correction directly addresses that demonstrated problem within the existing shared checker. Recursive refinement is a localized remedy; no dependency, infrastructure, backend or broader adapter work is required. Changed production and test components fall within the authorized implementation boundary. External dependencies remain reference-only.

Broad declaration-kind integration, graph exposure, runtime callable completion and final acceptance documentation remain Gates B/C work. This verdict neither expands nor certifies those deferred outcomes.

## 2. Invariant analysis

- **Pending remains pending:** Generic integer/string nested-list conditions now retain pending requirement obligations without diagnostics. They do not become cached successful results.
- **Concrete discharge:** Matching integer/string bindings pass in either list order. A genuinely incompatible concrete nested element rejects only the specialization and permits primary fallback.
- **Independent errors remain hard:** Nested integer/string conflicts remain hard despite an earlier dependent or unknown-shaped sibling. Original parent-admission and independent lookup counterexamples remain closed.
- **Validity remains noncomputing:** Instrumented division validity succeeds without operand computation. Evaluated division retains the established unsupported-operation error.
- **Causal rejection remains scoped:** Original mixed-kind and missing-member controls produce recorded candidate rejection. Independent malformed operands do not acquire rejection permission from unrelated bindings.
- **Rollback remains intact:** Probed promoted contexts return to empty token/frame stacks and zero speculation after dependent fallback. The patch introduces no publication or observer changes.
- **Selected-body barriers remain hard:** All 19 creation-SFINAE regressions pass. The correction changes type refinement only and adds no exception interception.
- **False results, cycles and captured identity:** Existing concept regressions continue to preserve selected false results, captured/defaulted forwarding and bounded recursive specialization. No new cache, identity or expansion behavior is introduced.

## 3. Risks and next action

This focused GO does not establish complete all-kind, graph or runtime-body acceptance. Those remain explicitly deferred.

The next action is the lane owner’s peer-blind verdict merge at this exact tuple. If the other axis also reports GO, record acceptance of Gate A’s bounded scope and proceed under the existing implementation plan.
