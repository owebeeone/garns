# ExpressionValues Templates Gate 2 — CODE-AXIS REVIEW, AUTHORIZED LOCAL ROUND 4

**Review object:** Gate 2 correction `cc03b94..3e870487077614c5e7a7ccb7d1c77ab4e860d612`, excluding unrelated Concepts documents and retaining prior integration history. Implementation checkpoint, 29 October 2026.

**Baseline:** `D:/projects/limbo/garns-wz/garns` at `3e870487077614c5e7a7ccb7d1c77ab4e860d612`. HEAD verified at review start and completion. Sources were read through inspection commands and the committed-range diff. No tracked working-tree or staged changes existed.

**Date:** 29 October 2026

**Axis:** Code: architecture, evaluator/context interfaces, adapter call graphs, compatibility, typed failures, causal evidence and receiver identity. Independent, adversarial, read-only. This fresh reviewer replaces the preceding Code reviewer under review-loop Step 5.5. No current State report was accessed or relied upon. Filed verbatim by the lane owner.

**Verdict: GO** — no P0, P1, P2 or P3 finding established. All four inherited Code findings remain closed. This verdict covers Gate 2 at the exact tuple only.

---

## Prior-finding closure table

| ID | Disposition claimed | ORIGINAL reproduction verified | Status |
| --- | --- | --- | --- |
| Code P2-1: specialization declaration-kind mismatch | Closed in earlier remediation | Independently reran the original alias-family/`specialize type` program. Both routes reject it; Resolver reports `E_SPECIALIZATION_FAMILY`. The focused suite also passed record/type, module/record and module/world mismatch cases. | **Closed; retained** |
| Code P2-2: successful chained lookup loses causal substitution evidence | Closed in earlier remediation | Independently reran the exact `Source.Inner`, `T.Inner.Missing` program. Both routes succeed through primary fallback and each records one candidate rejection. Chained alias and declaration-order regressions also pass. | **Closed; retained** |
| Code P2-3: general alias publication conflated with schema types | Closed in earlier remediation | Independently reran the original nested `Chosen = F<Text>` module example. Both routes accept it; candidate creation publishes one alias target and allocates only the enclosing component. Focused tests pass module/profile/recipe binding, identity and genuine schema-type rejection controls. | **Closed; retained** |
| Code P2-4: reconstructed method reference loses receiver association | Closed in authorized round 3 | Independently reran all four original failing reference tests. An in-memory observer wrapper confirmed that the exact `used` method object passed to `References.called` is registered in `receivers`. | **Closed; retained** |

The four original P2-4 failures independently passed:

- `test_default_callback_counts_context_slot_but_not_other_slot`
- `test_method_without_type_parameter_still_belongs_to_its_signature_instance`
- `test_templated_signature_reports_concrete_types_and_exact_used_instance`
- `test_using_one_context_method_does_not_satisfy_its_other_methods`

Historical reports provide inherited closure evidence; the originating counterexamples above were also rerun on this actual settled tree.

## Changed-range analysis

The substantive correction changes five implementation files:

- `garns/values/evaluator.py`: adds the optional scoped deferral callback, completes independent-subtree validation before returning a deferrable failure, checks successful independent list siblings together, and limits arithmetic failure evidence to the evaluated prefix.
- `garns/frontend/substitution_context.py`: exposes the existing permission decision through `can_reject` and wraps only typed candidate lookup failures for evaluator traversal.
- `garns/frontend/constant_values.py` and `creation_binding.py`: pass the same shared permission predicate and lookup bridge, then restore an eligible original typed failure.
- `garns/frontend/creation_arguments.py`: retains causal evidence on typed substitution failures.

The range also adds evaluator and cross-route regressions and updates the checkpoint/remediation records. Unrelated intervening Concepts documents were excluded.

The correction changes the evaluator callback and typed lookup call graph, justifying the fresh replacement pair. It retains one operation/list-typing evaluator and one scoped rejection-permission owner. No new per-kind evaluation or selection algorithm was introduced.

## 0. Evidence base

Read and inspected:

- Complete `ExpressionValues-Templates-PromptCode-4.md` and review-loop `SKILL.md`.
- Workspace `AGENTS.md`, `AGENTS_GWZ.md` and member `AGENTS.md`.
- Controlling `ExpressionValues-DRAFT.md`, `ExpressionValues-ImplementationPlan-DRAFT.md`, `ExpressionValues-Integration.md`, `ExpressionValues-Templates-Checkpoint.md`, `ExpressionValues-Templates-RemPlan-4.md` and `ExpressionValues-Core-Verdict.md`.
- All prior Code reports, including the round-2 evidence addendum and round-3 report. No current peer report was accessed.
- Complete current evaluator, shared substitution context, reference constant adapter, value API and candidate probe/selection implementation.
- Candidate constant-binding adapter, typed failure definition, receiver reconstruction and observer consumption.
- Generic-declaration and evaluator regression tests, original reference regressions, and the substantive correction diff.

Executed the permitted expanded focused command:

```powershell
$env:PYTHONPATH='tests'
../.venv/Scripts/python.exe -B -m unittest test_generic_declarations test_values test_value_evaluator test_constant_arguments test_module_creation test_frontend test_specialization test_postgresql_probe test_creation_sfinae test_protocols test_references
```

**Result: 194 tests passed in 64.802 seconds.**

Additional no-write in-memory probes independently established:

- Original P2-1, P2-2 and P2-3 outcomes recorded in the closure table.
- All four original P2-4 tests pass, with direct observer evidence that the returned method object retains its receiver registration.
- These additional evaluator attacks produce hard operand-type failures, with `can_reject(error.dependent)` false:
  - `[v+"x",[[],1,"x"]]`
  - `[[v],[1],["x"]]`
  - `[v+"x",-(1+"x")]`
  - `[v+"x",1-"x"+v]`
  - `[v+"x",1*"x"+v]`

An initial observer probe mistakenly supplied the application/build suffix already appended by the existing test helper and consequently produced duplicate declarations. The corrected probe reused the original tests directly and passed; that harness mistake is not attributed to the reviewed implementation.

The owner’s concurrent full-suite run was not duplicated or assumed successful.

HEAD remained `3e870487077614c5e7a7ccb7d1c77ab4e860d612` at completion. Both staged and unstaged tracked diffs were empty. Only the explicitly excluded untracked prompts and unrelated drafts were present. No file writes, git mutations, installations or backend/database operations were performed.

## Problem, requirement provenance, and scope

The original operator requirement is shared evaluation, binding, identity, substitution, SFINAE, aliases and specialization through thin representation adapters, with staged reviews on main.

The concrete remaining problem was incomplete validation after an early candidate-local list failure: a dependent failure could hide an independent malformed sibling. The operator explicitly authorized a fourth local-only round to fix that validation pass coherently, rerun both reviews and the full suite, and remain on main. This authority permits the local evaluator/context/adapter correction; it does not authorize architectural remediation or a fifth round.

The inspected remedy addresses that problem through the existing evaluator and shared permission boundary. A traversal limited to the original wrong-expected-type branch would leave equivalent failures under correct or absent expected types. Applying complete validation at the shared deferrable-error boundary is a coherent localized alternative. Delegating list compatibility and arithmetic back to the ordinary evaluator avoids introducing another implementation of those rules.

No dependency or infrastructure prerequisite was introduced. Changes remain within the authorized evaluator, shared context, adapters, typed failure evidence, tests and development records. Grammar, dependencies, backends/probes, scopes and migrator remain reference-only in this correction.

Gate 3 inventory, visitor exposure and user documentation remain deferred. Pre-existing candidate import, inheritance, general-body and structural-constraint limitations were not treated as blockers. No missing authority or unsupported prerequisite was established.

## 1. Findings

No findings.

## 2. Invariant analysis

### Surface: defaults, failure semantics and adapter call sites

The evaluator’s added `can_defer=None` parameter is optional and keyword-only. Existing direct callers retain ordinary evaluation behavior. Missing causal evidence becomes an empty token set; it does not implicitly grant candidate rejection.

`can_defer` queries permission rather than owning it. Both adapters supply the same context’s `can_reject`:

- Reference route: `constant_values.py:58–60`.
- Candidate route: `creation_binding.py:72–74`.

`SubstitutionContext.can_reject` and `reject` share the same predicate. The active interface frame and its candidate token determine permission; selected bodies mask outer permission. An inactive token cannot confer rejection permission merely because its set is nonempty.

`constant_lookup` catches only `SubstitutionFailure`. Hard diagnostics and unexpected host exceptions propagate. The adapters restore the original typed exception only when current scoped permission accepts its causal evidence. Pending `DEPENDENT` evaluation remains distinct from a fabricated constant value.

No missing default, misleading interface placement or incomplete lifecycle pair was established.

### Complete validation and shared ownership

The focused tests independently exercised the exact `[V+"x",1+"x"]` failure, reverse ordering, both declaration orders and both frontend routes. Nested lists, independent references, unknown names, unsupported operators, contextual empties and dependent-only controls also pass.

The traversal retains deferrable child failures while inspecting remaining children. Successful independent list siblings are checked together before substituted siblings. Thus a dependent first element cannot supply an inferred type that hides an independent sibling mismatch.

Operations and homogeneous-list typing remain in `evaluate`; the validation helper supplies traversal and grouping. It does not perform separate arithmetic or name resolution. Both frontend representations consume that same implementation.

### Arithmetic prefix causality

For sums and products, causal evidence accumulates only through operands evaluated before the failed operation. A later substituted operand cannot retroactively make `1+"x"` deferrable in `1+"x"+v`.

The focused regression and independent subtraction/multiplication variants remained hard. Nested and grouped independent failures likewise remained hard after an earlier dependent sibling failed.

### Typed failure restoration and lookup effects

The shared bridge preserves the original typed failure as the evaluator error’s cause, including its candidate evidence. The focused tests verify restoration identity, independent-error precedence, and propagation of an unexpected `RuntimeError`.

Repeated validation lookup remains within existing speculative boundaries. Reference-route journals roll back speculative sequences and suspend observer hooks; candidate-route probes retain transient reference buffers. The correction does not add another publication mechanism or broaden exception suppression.

### Receiver identity and compatibility

`resolver.py:528–532` constructs the final reference before registering its receiver and returns that same object. The direct observer probe confirms object-keyed registration survives.

All four original regressions pass, preserving distinctions between methods, context slots and signature instances. Causal substitution evidence and receiver attribution therefore remain jointly intact.

### Historical closure and root classification

The original declaration-kind, chained lookup and general-alias publication counterexamples remain corrected. Existing hard selected-body, ambiguity, explicit caller-error and alias-cycle controls pass.

**New-root classification: zero local roots and zero architectural roots.** No architectural stop condition was triggered.

## 3. Risks and next action

The validation failure path can revisit subtrees and lookups; this review establishes correctness for the inspected paths and tests, not a general performance bound for arbitrarily large expressions. No concrete performance defect was established.

This is a bounded Gate 2 Code GO, not Gate 3 or whole-project acceptance. The next action is to merge this verdict with the independent State verdict and the owner’s exact-tuple full database-free suite evidence. No further remediation is proposed.

HEAD remained `3e870487077614c5e7a7ccb7d1c77ab4e860d612` at review completion.
