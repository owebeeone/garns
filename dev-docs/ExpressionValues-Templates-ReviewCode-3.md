# ExpressionValues Templates Gate 2 — CODE-AXIS REVIEW, AUTHORIZED LOCAL ROUND 3

**Review object:** Gate 2 integration checkpoint and operator-authorized third local-only correction at `7113596d35f5dce4667ba2a5b9834f0aa611f119`, including `dev-docs/ExpressionValues-Templates-Checkpoint.md`. Implementation checkpoint; final acceptance remains later.

**Baseline:** `D:/projects/limbo/garns-wz/garns`. HEAD verified at start and completion as `7113596d35f5dce4667ba2a5b9834f0aa611f119`. Inspected corrections from stopped report baseline `792ffd0`; preceding source baseline was `bd6244e70260958b2717e9abb63afe59c02839c3`. Sources were inspected using read-only commands.

**Date:** 29 October 2026

**Axis:** Code: architecture, interfaces, compatibility, reference propagation and retained alias/context integration. Independent, adversarial, read-only continuation by the originating reviewer. No current peer report was accessed or relied upon. Filed verbatim by the lane owner.

**Verdict: GO** — Code P2-4 is closed, prior Code closures remain valid, and no new finding was established. Zero new architectural roots were identified. This verdict covers Gate 2 only.

---

## 0. Evidence base

Read and inspected:

- Complete `ExpressionValues-Templates-PromptCode-3.md` and `ExpressionValues-Templates-RemPlan-3.md`.
- Previously read process instructions, controlling design, implementation plan, integration map, checkpoint, original Code reports and round-2 Code addendum.
- Current changes to the implementation-plan and checkpoint dispositions.
- Complete source correction diff in `garns/frontend/resolver.py` and `garns/values/evaluator.py`.
- Added generic-declaration regression fixtures.
- Receiver registration and consumption in `references.py`, associated `Ref` object-identity semantics in `model.py`, and reference-observer call sites.
- Retained specialization-kind validation, chained lookup evidence and general-alias publication paths.

Unrelated Concepts documents were excluded from substantive review. No current State report was accessed.

Executed the authorized command:

```powershell
$env:PYTHONPATH='tests'
../.venv/Scripts/python.exe -B -m unittest test_generic_declarations test_values test_value_evaluator test_constant_arguments test_module_creation test_frontend test_specialization test_postgresql_probe test_creation_sfinae test_protocols test_references
```

Result: **190 tests passed**, in **70.249 seconds**. This includes all four original reference regressions and the complete 22-test reference group.

Additional no-write in-memory probes independently verified:

- The original `provider.used()` counterexample now registers the exact method reference subsequently passed to `References.called`.
- Only `unused` receives the missing-callable finding.
- The report contains a receiver-qualified `used(): Text` edge.
- Original Code P2-1 still produces hard errors in both frontend routes.
- Original Code P2-2 still succeeds with primary fallback and one recorded candidate rejection in each route.
- Original Code P2-3 still accepts the applied nested module alias and publishes its target.

No files were modified, no git mutations were performed, and no installation or backend/database operation was run. HEAD remained the exact requested SHA after testing.

## Problem, requirement provenance, and scope

The original authority requires shared template/context and alias integration while preserving supported check/analyze behavior. Code P2-4 demonstrated that the round-2 reconstruction of a method reference broke the reference observer’s existing object-keyed receiver association.

The operator explicitly authorized a third local-only round to correct the two remaining local findings, rerun reviews and the full test suite, and remain on main. That authorization supersedes the previous stopped disposition for those corrections only.

The Code remedy is localized: construct the final method reference before registering its receiver, then return that same object. It preserves substitution tokens without changing semantic identity or the reference architecture.

The evaluator correction likewise stays within its existing owner and uses existing lookup and causal-evidence callbacks. It introduces no dependency, service, value kind or selection algorithm.

No infrastructure prerequisite or scope expansion was required. Backend, migrator, naming scopes and external dependencies remain reference-only. Gate 3 family coverage, visitor exposure, broad acceptance evidence and user documentation remain separate obligations.

## 1. Findings

No new findings.

## Prior-finding closure table

| Finding | Status | Independently verified evidence |
| --- | --- | --- |
| Code P2-1: candidate specialization declaration-kind mismatch | **Closed; retained** | Original alias/type counterexample still produces hard errors in both routes. Expanded focused tests also retain record/type, module/record and module/world rejection coverage. |
| Code P2-2: chained successful lookup loses causal substitution evidence | **Closed; retained** | Original `T.Inner.Missing` probe succeeds through primary fallback with one rejection recorded by each route. Chained aliases, source-order permutations, literal-prefix controls and selected-body barriers pass in the focused suite. |
| Code P2-3: general alias publication conflated with schema type validation | **Closed; retained** | Original nested applied module alias succeeds and publishes its target. Module/profile/recipe identity, binding, allocation and genuine schema-type rejection fixtures pass. |
| Code P2-4: reconstructed method reference loses receiver association | **Closed** | `resolver.py:528–532` now creates the final reference before `receiver(result, ref)` and returns that object directly. Instrumented original reproducer reports `registered_object True`, only the unused-method finding, and a receiver-qualified used edge. All four original regressions and the complete reference group pass without runtime patches. |

Closure is based on the actual corrected tree and independent reruns, not the owner’s validation narrative.

## 2. Invariant analysis

### Changed-range analysis

The reference correction changes ordering at one adapter handoff:

1. Resolve the member while preserving receiver dependence.
2. Construct the final reference with combined substitution evidence.
3. Register that final object with the reference observer.
4. Return the registered object.

This satisfies both invariants previously separated by P2-4: causal evidence survives reconstruction, and executable-use attribution retains the receiver association. No equality or hashing change was needed.

The evaluator helper now resolves references through ordinary lookup and dependence callbacks instead of treating the mere presence of a reference as evidence of dependence. It recursively validates children and delegates value and list compatibility to the existing evaluator. Context-dependent empty-list inference remains deferred.

The changed range does not introduce parallel binding, evaluation or selection machinery.

### Compatibility and exact receiver isolation

All four original reference failures pass:

- Default callback use distinguishes `usedClock` from `unusedClock`.
- Calling one context method leaves its unused sibling unsatisfied.
- Templated signature edges retain concrete types and the exact receiver.
- A method whose own signature omits the type parameter still belongs to its selected signature instance.

The independent original counterexample also confirms the observer association directly, rather than inferring closure solely from final diagnostic counts.

### Retained substitution and alias boundaries

The expanded suite retains direct/alias missing-member parity, substituted operand rejection, needed and unused defaults, nested no-body rejection, hard ambiguity, selected-body barriers, explicit caller errors and alias recursion diagnostics.

The new list-reference fixtures pass for independent constant aliases and unknown references in both declaration orders, including leading empty-list cases. Contextual empty-list controls and genuine substituted rejection cases also pass.

General aliases continue to preserve target identity and applied bindings without acquiring schema-type restrictions or allocating additional components.

### Public surface and root classification

No public value/template contract changed in this correction. Existing `resolved_aliases` publication and freezing remain intact. No command placement, lifecycle or default issue was established.

Both corrected roots remain **local**. This review identifies **zero new local roots and zero new architectural roots**. The third-round architectural stop condition was not triggered.

## 3. Risks and next action

This is a bounded Code GO for Gate 2 at `7113596d35f5dce4667ba2a5b9834f0aa611f119`. It does not assert completion of Gate 3 or substitute for the owner’s full regression run.

The next action is to merge this verdict with the independent State verdict and the exact-tuple full-suite evidence. Gate 2 acceptance requires those results to support acceptance together. No fourth remediation is proposed.

HEAD remained `7113596d35f5dce4667ba2a5b9834f0aa611f119` at completion.
