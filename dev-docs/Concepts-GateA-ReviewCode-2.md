# Concepts Gate A — Code-AXIS REVIEW

**Review object:** `bf9ed9e38095b09e8f1bfe5212999525c95f14ae..4490904b6b7424eda4d452c0c4b4ab7e4267b36a`; Concepts Gate A, second bounded remediation round. Controlling documents: `dev-docs/Concepts-DRAFT.md` and `dev-docs/Concepts-ImplementationPlan-DRAFT.md`.

**Baseline:** Workspace `D:/projects/limbo/garns-wz` at `6e3cc85a9c99941bdfe929da19a2a96e2a25215e`; member `D:/projects/limbo/garns-wz/garns` at `4490904b6b7424eda4d452c0c4b4ab7e4267b36a`. Sources read from the working tree after verifying HEADs and cleanliness, with the committed remediation inspected using `git diff`. Start and end tuples matched. Only the authorized round-2 review prompts were untracked.

**Date:** 29 October 2026

**Axis:** Code, including Surface, architecture, interfaces, call graphs and compatibility. Independent, adversarial, read-only. The other axis runs in parallel; nothing here relies on it. Filed verbatim by the lane owner.

**Verdict: GO** — all five prior Code findings are closed; no new findings. This verdict covers Gate A’s shared core, syntax and first concept/module adapters only.

---

## Prior-finding closure table

The same replacement reviewer continued from remediation round 1, retaining the prior evidence and independently rerunning the open counterexamples and earlier closure controls.

| Finding | Verification at reviewed revision | Disposition |
|---|---|---|
| P2-1: non-template module guards ignored | Reran local/family true and false guards through both representations. False guards produce the expected requirement diagnostics; true guards pass. Positioned-outcome regressions pass. | Remains closed |
| P2-2: named callable arguments ignored | Reran the original unknown-name and reordered-name fixtures. `wrong=1` rejects with `E_TEMPLATE_REQUIREMENT`; `x=1` and reordered `y="a",x=1` pass. Duplicate/missing/conflicting-name regressions pass. | Remains closed |
| P2-3: guards disable duplicate checks | Reran the original repeated guarded full specialization with unrelated `M<Integer>` use. It produces `E_DUPLICATE_SPECIALIZATION`. Alpha-renamed partial duplicates, different-guard filtering and ambiguity regressions pass. | Remains closed |
| P2-4: primitive type entities treated as values | Reran `Integer+1`, `not Boolean`, and `Text+"x"` through both routes. All now produce hard operand-type/resolution diagnostics with no created components/objects. Bare primitive entities and corresponding valid literal operations pass. The runtime predicate-call result control passes. | Closed |
| P2-5: independent list conflict inherits unrelated dependent provenance | Reran the original `[M.enabled,1,"x"]` fixture and `[1,"x",M.enabled]`. Both routes now report hard list-type diagnostics with no successful creation; standalone records no candidate rejection. Valid `[M.enabled,1,2]` succeeds. Genuinely dependent `[M.enabled,"x"]` retains fallback. Nested independent conflicts also remain hard. | Closed |

## Changed-range analysis

Reviewed `90b97098f53a0bb3e0a738e2ee16ab7ebfb80d01..4490904b6b7424eda4d452c0c4b4ab7e4267b36a`.

The production changes are localized to `concepts.py`, `creation_conditions.py`, and `expression_probe.py`.

The promoted validity adapter now distinguishes bare entity references from value references and call/index results before mapping primitive value types. This directly corrects P2-4 while retaining support for bare entities.

The shared checker now completes parent operand admission before choosing a failure. For homogeneous lists, it checks independent operands first and attributes a mismatch to the incompatible pair rather than every element. A closed element can establish a nested list’s type independently of another substituted element. These changes correct P2-5 without removing genuine dependent rejection.

Both adapters bridge permitted lookup rejection into the checker’s typed error channel so independent siblings can still be checked. The candidate bridge explicitly checks rejection permission; the promoted bridge uses the existing substitution-context helper.

No new interface, selection algorithm, evaluator or architectural owner was introduced. The changes preserve the noncomputing validity service and the existing value evaluator’s computation ownership. No new local or architectural root was established.

## 0. Evidence base

This review continues the Code/Surface review whose cold syntax-contract read, controlling-document inspection and initial source analysis are recorded in `Concepts-GateA-ReviewCode-1.md`.

For this round, read:

- The complete canonical `Concepts-GateA-PromptCode-2.md`.
- The filed own round-1 report and `Concepts-GateA-RemPlan-2.md`.
- All production and test changes in the round-2 range.
- The relevant existing operand-description, substitution, condition-dispatch and shared-checker paths retained from the previous review.

Executed permitted focused tests from the member:

| Pattern | Result |
|---|---|
| `test_concept*.py` | 56 passed |
| `test_expression_probe.py` | 12 passed |
| `test_boolean_values.py` | 8 passed |
| `test_value_evaluator.py` | 10 passed |
| `test_specialization.py` | 14 passed |
| `test_creation_sfinae.py` | 19 passed |

Executed independent in-memory probes using the positioned parser/document builder, `Resolver.run`, and standalone `collect_modules`/`create_components`:

- Every original Code counterexample and earlier closure control.
- All three primitive-entity misuse examples, bare-entity controls and valid literal operations through both representations.
- The original independent mixed-list fixture, reversed element order, homogeneous control, genuinely dependent mismatch and nested-list conflict.
- Callable argument probes combining a dependent missing member with an independent unknown name or malformed arithmetic in both argument orders. Independent hard diagnostics remained visible.

No current peer report was read. No files were written, builds run or Git state mutated. No complete-suite result is inferred.

## Problem, requirement provenance, and scope

The authorized outcome remains reusable resolution-time conditions with immutable Boolean values, explicit `supports`/`evaluate`, candidate-local guards, primary-only family guards and concept specialization through existing shared template services. The baseline lacked named conditions and eligibility filtering.

Original task authority, the controlling drafts and the Gate A checkpoint authorize the affected grammar/parser, values, frontend services/adapters, tests and documentation. External dependencies remain reference-only. The remediation introduces no backend, migration, dependency, infrastructure or branch prerequisite.

The existing supported routes demonstrably deliver these corrections: focused tests and independent probes exercise both representations without external changes. The round-2 remedy addresses observed category and failure-provenance defects within existing owners. A broader redesign is unnecessary.

Broad declaration integration, graph exposure, final documentation and the full acceptance matrix remain Gates B/C work. Existing standalone runtime/import limitations remain separate from this Gate A verdict. No unauthorized expansion or unsupported prerequisite was found.

## 2. Invariant analysis

**Entity/value distinction:** Primitive type entities remain valid support operands by themselves but no longer satisfy primitive value operations. Literal and callable-result controls establish that the correction preserves admitted value expressions.

**Causal failure classification:** Independent incompatible list elements now force a hard error even alongside substituted elements and under nesting. Permutation tests cover order independence. Genuinely dependent mismatches continue to reject the specialization and permit primary fallback.

**Complete validity checking:** The checker retains dependent child failures while checking independent siblings and parent operand requirements. Tests cover missing dependent references combined with independent unknown names, malformed arithmetic and invalid logical operands. Additional callable-argument probes did not hide their independent diagnostics.

**Shared ownership:** `expression_probe.py` remains static type checking. `values/evaluator.py` remains the computation and Boolean-composition owner. Binding, matching and ordering still use the existing template services; the remediation introduces no concept-specific binder or selector.

**Compatibility and earlier corrections:** Concrete-module guard enforcement, named-call binding and guarded-duplicate detection retain their expected outcomes. Focused tests preserve false-value support versus evaluated truth, explicit modes, short-circuiting, pending conditions, selected false concept results, family/local filtering, ambiguity and bounded concept recursion.

The public syntax and guard defaults are unchanged by this patch. No new Surface defect was established.

## 3. Risks and next action

This GO does not certify Gates B/C, broad runtime-call coverage, graph publication or the complete language acceptance matrix. The separately running full suite is outside this report’s evidence.

The next action is the lane owner’s merge of the two independent verdicts for this exact tuple. If both are GO, record Gate A acceptance with its bounded scope before broad implementation proceeds.
