# ExpressionValues Final Gate 3 — CODE-AXIS RE-REVIEW, REMEDIATION 1

**Review object:** Corrected final values/templates/aliases implementation at `0e2bdeb1b82407ecfbbed12c66fd544855777e46`. Gate 3 implementation candidate, 29 October 2026.

**Baseline:** `D:/projects/limbo/garns-wz/garns`; correction range `66c3efe244c3539b6de99560815455a62ca5276c..0e2bdeb1b82407ecfbbed12c66fd544855777e46`, retaining the aggregate implementation and original review evidence. Sources inspected through read-only reads and committed diffs. HEAD matched the requested tuple at start and completion.

**Date:** 29 October 2026

**Axis:** Code: shared-service ownership, compatibility, declaration and entry-point parity, numeric boundaries, graph access and public Surface. Independent, adversarial, read-only. The current peer re-verdict was neither accessed nor relied upon. Filed verbatim by the lane owner.

**Verdict: GO** — both originating Code P2 findings are independently closed. No new P0, P1, P2 or P3 finding established. Historical Code closures remain intact. This verdict covers the exact corrected tuple; final acceptance also requires the independent State verdict and owner’s full-suite evidence.

---

## Prior-finding closure table

| ID | Original reproduction rerun and evidence | Status |
| --- | --- | --- |
| Gate 3 Code P2-1: decimal literal parsing leaks the host conversion limit | Independently reran the exact 4,301-digit token through direct evaluation, Resolver and candidate creation. All produce exactly `10**4301-1`. The host conversion setting remained finite at 4,300 before and after execution. | **Closed** |
| Gate 3 Code P2-2: constant UIDs cannot represent large computed integers | Independently reran the exact product of 450 `9999999999` factors through direct evaluation and both frontend representations. The exact value, UID construction and reference identity hashing succeed. Additional positive/negative, recursive-list, equality/adjacent-inequality and selected-world graph controls pass. | **Closed** |

## Historical finding closure table

| ID | Original reproduction retraced | Status |
| --- | --- | --- |
| Gate 1 Code P2-1: parallel binding/selection owners | Shared call-site evidence from the initial review is unchanged. The corrected focused suite again passes instrumented binding, matching and ordering tests across the declaration inventory. Recursive constant-type admission remains centralized in `values/types.py`. | Closed; retained |
| Gate 1 Code P2-2: list addition escapes typed evaluation | Existing evaluator and both-consumer list-addition regressions pass. The correction does not change operand dispatch. | Closed; retained |
| Gate 2 Code P2-1: specialization declaration-kind mismatch | Independently reran the original alias-family/`specialize type` source; both representations reject it. | Closed; retained |
| Gate 2 Code P2-2: chained lookup loses causal substitution evidence | Independently reran `Source.Inner`, `Choose<T> = T.Inner.Missing`, and `Consumer<Choose<Source>>`. Both routes succeed through primary fallback and retain exactly one rejection. | Closed; retained |
| Gate 2 Code P2-3: general alias publication conflated with schema types | Independently reran the nested applied-module `Chosen=F<Text>` example. Both routes accept it; existing profile/recipe and allocation controls also pass in the focused suite. | Closed; retained |
| Gate 2 Code P2-4: reconstructed method loses receiver association | Independently reran all four original reference regressions. An observer again confirmed that the exact `used` method passed to `References.called` is registered in `receivers`. | Closed; retained |

The four reference regressions were:

- `test_default_callback_counts_context_slot_but_not_other_slot`
- `test_method_without_type_parameter_still_belongs_to_its_signature_instance`
- `test_templated_signature_reports_concrete_types_and_exact_used_instance`
- `test_using_one_context_method_does_not_satisfy_its_other_methods`

## Changed-range analysis

Four production files change:

- `garns/values/evaluator.py:61–67` replaces whole-token decimal conversion with nine-digit chunks and exact integer accumulation.
- `garns/frontend/model.py:87–96` recursively renders constant canonical keys, using hexadecimal for integer payloads.
- `garns/frontend/specialization.py:194–198` sends fixed resolved reference patterns through existing formal-aware value admission while retaining parameter/dependent references.
- `garns/frontend/creation_binding.py:82–95,456–468` extracts existing pending-value construction and preserves pending expected-type replay for referenced constants.

The range also adds four regression tests and files the initial reports, remediation plan, verdict and checkpoint update.

The production changes correspond to the three merged dispositions. Public canonical keys, equality, hashing, supported value kinds, graph accessor defaults and template-service interfaces remain unchanged. The UID text remains an opaque in-graph identifier.

**New-root classification: zero local roots and zero architectural roots.** The correction does not introduce a new evaluator, selector or identity architecture.

## 0. Evidence base

Read and inspected:

- The complete `ExpressionValues-Acceptance-PromptCode-1.md`.
- `ExpressionValues-Acceptance-RemPlan-1.md`, the filed initial Code report, the legitimate prior-round State report and the corrected checkpoint.
- Every production and test change in `66c3efe..0e2bdeb`.
- The aggregate and historical evidence retained from the originating review, including the cold public-surface read, shared-service call-site analysis and declaration inventory.
- Current numeric conversion, UID rendering, fixed-reference admission and pending-value construction.

Executed the authorized focused command:

```powershell
$env:PYTHONPATH='tests'
../.venv/Scripts/python.exe -B -m unittest test_template_acceptance test_generic_declarations test_values test_value_evaluator test_constant_arguments test_module_creation test_frontend test_specialization test_postgresql_probe test_creation_sfinae test_protocols test_references
```

**Result: 208 tests passed in 81.323 seconds.**

Additional no-write in-memory probes independently verified:

1. Both exact original numeric reproductions through direct evaluation and both frontend routes.
2. Exact numeric results using arithmetic comparison, without decimal formatting.
3. UID equality and adjacent inequality for zero, small positive/negative integers and the large positive/negative result.
4. Recursive nested-list UID equality and inequality.
5. A selected-world graph carrying a nested list containing the large product, including formal bindings, immutable value access, alias lookup, repeatable resource identity and identity hashing.
6. An unchanged finite host integer-conversion setting of 4,300.
7. Original Gate 2 Code reproductions and the four reference regressions with receiver observation.
8. Wrong scalar/list fixed aliases in both declaration orders through Resolver, candidate creation and selected-world analysis.

A source/test search found no `set_int_max_str_digits` or `PYTHONINTMAXSTRDIGITS` setting changes.

The owner’s concurrent full database-free suite was not duplicated or presumed successful.

At completion:

- HEAD remained `0e2bdeb1b82407ecfbbed12c66fd544855777e46`.
- Scoped staged and unstaged production/test/public-document diffs were empty.
- Only the excluded untracked re-review prompts and unrelated drafts were present.
- No files were written, git mutations performed, installations attempted or databases accessed.

## Problem, requirement provenance, and scope

The operator selected exact arbitrary-precision integers, immutable normalized strings and typed lists, ordinary evaluated arguments, all-entity aliases and shared template machinery across grammar-templatable declarations. Final Gate 3 requires declaration/entry-point parity, visitor exposure, compatibility and regression evidence.

The initial review established two concrete numeric failures: valid decimal tokens escaped through Python’s decimal-ingress limit, and supported arithmetic results escaped during constant UID rendering. The prior State report established fixed-alias patterns bypassing declared value-type admission.

The correction addresses those observed problems locally:

- Chunked conversion retains the selected integer domain without changing global runtime settings.
- Recursive hexadecimal UID rendering retains canonical distinctions without decimal conversion.
- Existing formal-aware admission validates fixed aliases; existing pending representations preserve genuinely dependent expected types.

These remedies use the supported routes and existing services. No dependency or infrastructure prerequisite is introduced. A new evaluator, persisted identity format or broader frontend rewrite is unnecessary.

Changes remain within authorized values/frontend integration, synthetic tests and review records. Backends, scopes, migrator, dependencies and old IR remain reference-only. The explicit standalone import/body/inheritance limitations remain outside this acceptance scope. No unsupported prerequisite or unauthorized expansion was established.

## 1. Findings

No open Code findings remain.

## 2. Invariant analysis

### Exact integer ingress and identity

The original 4,301-digit literal now succeeds exactly. Each host decimal conversion receives at most nine digits; accumulation uses exact integer arithmetic. Token admission still precedes conversion, preserving typed unsupported-number behavior.

The original 450-factor multiplication succeeds independently of literal conversion. UID rendering traverses tuple structure and renders integers with `hex`, which avoids the bounded decimal conversion. String payloads retain quoted representations, preserving their distinction from integer encodings.

Independent controls establish equal identities for equal large values, different identities for adjacent values, correct negative-value handling and recursive list distinctions. Public canonical tuples and immutable values are unchanged.

### Formal-aware patterns and pending replay

The fixed-reference correction distinguishes concrete references from deduction variables after resolution. Concrete patterns enter the existing `formal_argument` path rather than another type-checking implementation.

Independent wrong scalar/list alias probes now hard-fail in both declaration orders and both representations, including selected-world analysis. The focused suite retains correctly typed aliases, bare deduction variables, dependent expected-type fallback and empty/nested-list ordering controls.

This corroborates the changed-range behavior without assuming the current State reviewer’s verdict.

### Shared ownership and historical compatibility

The correction leaves scheduling, matching, ordering, evaluation, failure permission and alias guards with the owners identified in the originating review. No per-family policy fork was added.

Historical kind validation, chained causal evidence, alias publication and exact receiver registration remain corrected. The focused SFINAE, specialization, frontend, protocol and reference groups pass.

### Family and entry-point assessment

The executed acceptance matrix still covers primary/full/partial selection through both representations for:

- Module, world, build and deployment.
- Type, intent, record, trait and value.
- Read/mutate recipes, profile and general alias.

The grammar inventory guard and selected-body assertions pass. Check, analysis and graph access retain the Ref resolver; standalone creation retains its documented limits while sharing the template mechanisms.

The original numeric parity failures are now corrected on both routes.

### Surface and source-to-visitor walkthrough

No public accessor name, default or command placement changes in this correction. The original cold-read Surface assessment remains applicable.

The documentation examples and selected-world visitor acceptance test pass again. Independent graph probes additionally exercise large nested values through bindings and aliases while preserving repeated resource identity. Authored AST/name views and defaulted parser-free ABC compatibility remain covered by the passing focused suite.

No new lifecycle, naming, default or compatibility defect was established.

## 3. Risks and next action

The review verifies the original numeric counterexamples, their regression controls and the corrected focused gate. It does not establish an unbounded performance guarantee for arbitrarily large expressions or certify deferred runtime/backend semantics.

The next action is to merge this exact-tuple Code GO with the independent State re-verdict and the owner’s full default-suite result. No further Code remediation is proposed.

Final verified HEAD: `0e2bdeb1b82407ecfbbed12c66fd544855777e46`.
