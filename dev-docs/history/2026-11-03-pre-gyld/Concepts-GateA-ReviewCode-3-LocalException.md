# Concepts Gate A — Code-AXIS REVIEW

**Review object:** `bf9ed9e38095b09e8f1bfe5212999525c95f14ae..31b22dbb0929850cdae342ad6c7bdce14add118d`; Concepts Gate A, final local-only exception review. Controlling documents: `dev-docs/Concepts-DRAFT.md` and `dev-docs/Concepts-ImplementationPlan-DRAFT.md`.

**Baseline:** Workspace `D:/projects/limbo/garns-wz` at `96062b9cc6f8817fda65eaae7e50a0c53c356ef9`; member `D:/projects/limbo/garns-wz/garns` at `31b22dbb0929850cdae342ad6c7bdce14add118d`. Sources read from the verified working tree and committed diff. Start and end tuples matched. Only the two authorized local-exception review prompts were untracked.

**Date:** 29 October 2026

**Axis:** Code, including Surface, architecture, interfaces, call graphs and compatibility. Independent, adversarial, read-only. The other axis runs in parallel; nothing here relies on it. Filed verbatim by the lane owner.

**Verdict: GO** — all five prior Code findings remain closed; no new findings. The local nested-list refinement preserves the prior Code GO. This verdict covers Gate A’s shared core, syntax and first concept/module adapters only.

---

## Prior-finding closure table

The same Code reviewer continued from round 2. No current peer report was read.

| Finding | Verification at revised tuple | Disposition |
|---|---|---|
| P2-1: non-template module guards ignored | Original local/family false guards still produce their expected requirement diagnostics through both representations. Existing true/false positioned-outcome tests pass. | Remains closed |
| P2-2: named callable arguments ignored | Original `wrong=1` rejects; correct `x=1` and reordered `y="a",x=1` pass. Named-binding regressions pass. | Remains closed |
| P2-3: guards disable duplicate checks | Original repeated guarded full specialization still produces `E_DUPLICATE_SPECIALIZATION` with unrelated `M<Integer>` use. Partial-duplicate and distinct-guard regressions pass. | Remains closed |
| P2-4: primitive type entities treated as values | `Integer+1`, `not Boolean`, and `Text+"x"` remain hard operand-type/resolution errors through both routes, without created components/objects. Bare-entity and valid-value controls pass. | Remains closed |
| P2-5: independent list conflict inherits unrelated dependence | Original mixed-list fixture and reversed order remain hard errors through both routes, without successful creation or standalone candidate rejection. Homogeneous control succeeds; genuinely dependent mismatch retains fallback. Nested independent conflict remains hard. | Remains closed |

The merged remediation plan describes State P2-6 as the reason for this exception. Code independently checked the changed helper and pending/concrete nested-list behavior without assuming the other axis’s closure verdict.

## Changed-range analysis

Reviewed `4490904b6b7424eda4d452c0c4b4ab7e4267b36a..31b22dbb0929850cdae342ad6c7bdce14add118d`.

The only production change is the list branch of `garns/frontend/expression_probe.py`. It recursively refines partially known nested list identities instead of treating `('list', None)` as incompatible with a known element type. Independent operands are still checked separately before all known operands are merged.

The result retains dependent evidence when a partial independent shape does not establish the complete refined type. Conversely, a complete independently established shape can retain independent type identity. This preserves the distinction needed for dependent rejection versus hard conflicts.

The remaining implementation changes are focused tests in `test_expression_probe.py` and `test_concepts_validity.py`. Filed process documents account for the other changed files.

No adapter, API, binding, computation, selection or publication owner changed. The correction is local and within the recorded exception. No architectural root was discovered.

## 0. Evidence base

Read the complete canonical local-exception prompt, `Concepts-GateA-RemPlan-3-LocalException.md`, the filed own round-2 report, and the entire changed production/test range.

The controlling-document, repository-rule and cold Surface inspections from the continuing review remain recorded in the earlier Code reports. The public syntax contract is unchanged by this patch.

Executed permitted tests from the member:

| Pattern | Result |
|---|---|
| `test_concept*.py` | 58 passed |
| `test_expression_probe.py` | 14 passed |
| `test_specialization.py` | 14 passed |

Executed independent in-memory probes through the positioned parser/document builder, promoted resolver and standalone collection/creation:

- Original counterexamples for all five Code findings, with valid controls.
- Mixed-list order reversal, homogeneous lists, genuinely dependent mismatch, and nested independent conflict.
- Generic-only `[[M.enabled],[1]]` and its reversal.
- Equivalent string nested-list fixtures and their reversals.
- Concrete matching integer and string bindings for those generic declarations.

Generic-only nested-list requirements produced no hard diagnostic and retained pending obligations in the promoted resolver. Concrete matching applications succeeded through both representations. Focused regressions additionally cover mismatching concrete bindings, deeper nesting, partial independent shapes and independent conflicting permutations.

No files were written, builds run or Git state mutated. No current peer report was read. No complete-suite result is inferred.

## Problem, requirement provenance, and scope

The authorized outcome remains resolution-time concepts and eligibility conditions using explicit validity/truth modes and shared frontend services. The original baseline lacked named conditions and guard filtering.

This exception addresses a concrete local limitation: a partially known nested list type could be mistaken for an incompatible concrete type before template binding. The existing shared checker can deliver the requested pending-to-bound behavior through recursive type refinement; no infrastructure, dependency or architectural prerequisite is needed.

The recorded remediation plan confines source changes to `expression_probe.py` and focused tests. Inspection confirms that boundary. The review-loop skill explicitly permits a third round confined to non-architectural corrections, with an architectural discovery requiring a stop. No such discovery occurred.

External dependencies remain reference-only. Backend work, migration, broad declaration integration, graph exposure, final documentation and the full acceptance matrix remain outside this Gate A verdict.

## 2. Invariant analysis

**Pending versus incompatible:** Unknown element identity now refines recursively under known list structure. Integer and string examples remain pending before binding and succeed with matching concrete bindings. Order reversals preserve these outcomes.

**Failure provenance:** Independent known conflicts remain hard even when another nested element is pending or substituted. Genuine dependent mismatch continues to reject the specialization and permit primary fallback. The previous mixed-list provenance correction remains effective.

**Shared ownership:** The helper compares static type identities and does not compute values. The value evaluator remains the computation and Boolean-composition owner. Existing binders, matchers, ordering and representation adapters are unchanged.

**Compatibility and Surface:** Earlier concrete-module guard, named-call and duplicate-specialization corrections remain effective. The focused concept suites retain guard scope, explicit modes, pending conditions, short-circuit behavior, specialization filtering and ambiguity coverage. The patch introduces no public syntax or default change.

## 3. Risks and next action

This GO does not establish Gates B/C, broad runtime-call support, graph publication or the complete acceptance matrix.

The next action is the lane owner’s merge of the two independent local-exception verdicts for this exact tuple. Dual GO permits recording bounded Gate A acceptance before broad implementation proceeds.
