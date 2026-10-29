# ExpressionValues Final Gate 3 — CODE-AXIS REVIEW

**Review object:** Final values/templates/aliases implementation candidate at `66c3efe244c3539b6de99560815455a62ca5276c`, including `23c21d5..66c3efe244c3539b6de99560815455a62ca5276c` and aggregate Gate 1/2 implementation history.

**Baseline:** `D:/projects/limbo/garns-wz/garns`. Sources inspected through read-only working-tree reads and committed-range diffs. HEAD verified at the exact requested revision at review start and completion; scoped staged and unstaged source diffs were empty.

**Date:** 29 October 2026

**Axis:** Code: architecture, ownership, compatibility, declaration and entry-point parity, plus public Surface. Independent, adversarial, read-only. The other axis runs in parallel; nothing here relies on it. Filed verbatim by the lane owner.

**Verdict: NO-GO** — two new local P2 findings block final acceptance. I pre-commit to GO on a revision that resolves P2-1 and P2-2 as specified, subject to regression verification.

---

## Historical finding closure table

Historical IDs below retain their original gate namespaces; the new findings in this report are Gate 3 findings.

| ID | Original reproduction retraced | Status |
| --- | --- | --- |
| Gate 1 Code P2-1: parallel binding/selection owners | Inspected actual shared scheduling, kind-admission, matching and ordering call sites. The focused suite instruments these owners across both representations and the final declaration matrix. Recursive constant-type admission remains centralized in `values/types.py`. | Closed; retained |
| Gate 1 Code P2-2: list addition escapes typed evaluation | Inspected evaluator operand dispatch. Focused tests reran `[1]+[2]` and `[1]+1` through direct evaluation and both frontend consumers. | Closed; retained |
| Gate 2 Code P2-1: specialization declaration-kind mismatch | Independently reran the original alias-family/`specialize type` source. Resolver reports `E_SPECIALIZATION_FAMILY`; candidate creation reports `E_INSTANTIATE_RESOLUTION` with the matching-family diagnostic. | Closed; retained |
| Gate 2 Code P2-2: chained lookup loses causal substitution evidence | Independently reran `Source.Inner`, `Choose<T> = T.Inner.Missing`, and `Consumer<Choose<Source>>`. Both routes succeed through primary fallback and retain exactly one candidate rejection. | Closed; retained |
| Gate 2 Code P2-3: general alias publication conflated with schema types | Independently reran nested `public module F<type T> {}` and `public alias Chosen=F<Text>`. Both routes accept the source. Focused module/profile/recipe alias and allocation regressions pass. | Closed; retained |
| Gate 2 Code P2-4: reconstructed method loses receiver association | Independently reran all four original reference regressions. An in-memory `References.called` observer confirmed the exact `used` reference is present in `receivers`. | Closed; retained |

The four independently rerun reference regressions were:

- `test_default_callback_counts_context_slot_but_not_other_slot`
- `test_method_without_type_parameter_still_belongs_to_its_signature_instance`
- `test_templated_signature_reports_concrete_types_and_exact_used_instance`
- `test_using_one_context_method_does_not_satisfy_its_other_methods`

## Changed-range analysis

The Gate 3 range changes 15 files: seven production implementation files, two test files, and six public/development documents.

The production changes:

- Route specialization patterns through formal-aware formation and shared binding scheduling.
- Replay dependent patterns after deduction and use evaluated constant identities in ordering.
- Validate independent syntax when an expected value type remains pending.
- Add defaulted graph accessors for constants, arguments and alias targets.
- Index actual formal symbols for graph bindings and enumerate authored aliases.

These changes remain within the authorized frontend, values and graph-adapter boundary. They do not introduce dependencies, backend work or another evaluator/selection engine.

The two defects below occur in the aggregate value implementation rather than newly added Gate 3 lines. Aggregate implementation acceptance is explicitly in scope. Both are **local roots**: decimal literal conversion and constant identity rendering. Neither requires replacing the shared template architecture.

**New-root classification: two local roots; zero architectural roots.**

## 0. Evidence base

Read and inspected:

- The complete Gate 3 Code prompt.
- Workspace/member `AGENTS.md`, workspace `AGENTS_GWZ.md`, review-loop `SKILL.md` and canonical reviewer template.
- Public `TEMPLATES.md` and `garns/resolved_graph/api.py` first, before implementation/design inspection.
- `README.md`, `FRONTEND_STRUCTURE.md`, the accepted design and implementation plan, integration map, acceptance checkpoint, and design/Core/Templates verdicts.
- Historical Code reports covering the original Gate 1 findings and Gate 2 P2-1 through P2-4 closures.
- The complete Gate 3 production diff.
- Shared `template_core.py`, value classes, type admission, evaluator, substitution context, constant adapters, graph adapter, and relevant reference/candidate binding and selection call sites.
- Analysis entry-point code, reference receiver registration/consumption, acceptance matrix and focused regression fixtures.

Executed from the member root:

```powershell
$env:PYTHONPATH='tests'
../.venv/Scripts/python.exe -B -m unittest test_template_acceptance test_generic_declarations test_values test_value_evaluator test_constant_arguments test_module_creation test_frontend test_specialization test_postgresql_probe test_creation_sfinae test_protocols test_references
```

**Result: 204 tests passed in 96.082 seconds.**

Additional permitted, no-write in-memory probes established:

- Historical declaration-kind, chained-causality and module-alias outcomes recorded above.
- All four original reference tests pass; the observed `used` method reference retains its receiver registration.
- A 4,301-digit decimal literal raises an uncaught `ValueError` in direct evaluation and both frontend representations.
- A product of 450 ordinary ten-digit integer literals succeeds through candidate creation but raises an uncaught `ValueError` during reference-model constant UID construction.

The owner’s concurrent full default suite was not duplicated, and its outcome is not assumed here.

At completion, HEAD remained `66c3efe244c3539b6de99560815455a62ca5276c`. Scoped staged and unstaged source diffs were empty. Only the excluded untracked prompts and unrelated drafts were present. No files were written, no git mutations were performed, and no current peer report was accessed.

## Problem, requirement provenance, and scope

The operator selected immutable normalized strings, exact arbitrary-precision integers and recursively typed lists; ordinary evaluated value arguments; aliases of every entity kind; and one shared binding/substitution/SFINAE/selection mechanism across all grammar-templatable families. Three staged gates and work on main are explicit requirements.

The concrete integration problem is that the Ref/Symbol and standalone candidate representations must preserve the same value, binding, failure and selection rules while exposing the selected graph to visitors. Gate 3 adds the final inventory, contextual-pattern correction, visitor access and documentation acceptance.

The inspected remedy uses existing services and localized adapters. The contextual empty-list correction is supported by executable cross-route ordering cases, rather than an invented infrastructure prerequisite. No dependency or infrastructure change is required or introduced.

Authorized components are frontend/value integration, resolved graph contracts/adapters, synthetic tests and documentation. Backends/probes, scopes, migrator, dependencies and old IR remain reference-only. Candidate imports, general inheritance, arbitrary bodies and structural resource semantics remain explicit limitations; they are not findings.

Both new findings concern selected exact-integer behavior inside the authorized implementation. They have localized remedies. Neither requires expanding scope or introducing another evaluator, identity system or runtime dependency.

## 1. Findings

### [P2-1] Decimal literal parsing leaks the host integer conversion limit

**Classification:** Local root: constant literal conversion.

**Location:** `garns/values/evaluator.py:61`, `IntegerValue(int(texts[0]))`.

**Violated invariant:** Exact arbitrary-precision integer literals are supported values. Evaluation must not expose an untyped host conversion exception for valid admitted syntax.

**Reproduction:**

Generate this source entirely in memory:

```python
source = (
    'module M<value V:Integer> {} export create M<'
    + '9' * 4301
    + '> as x'
)
```

Parse it with the existing parser, construct its document, then independently invoke:

```python
Resolver({path: document}).run()
create_components(collect_modules({path: document}))
```

Both calls escape with:

```text
ValueError: Exceeds the limit (4300 digits) for integer string conversion:
value has 4301 digits
```

Direct `evaluate` of a `number` node containing the same decimal token also escapes with that `ValueError`.

**Cause:** The evaluator admits arbitrary decimal digit strings and converts them using Python’s bounded decimal-to-integer conversion. Its typed boundary catches `EvaluationError`, not this host exception.

**Impact:** A valid source containing approximately 4.3 KiB of numeric text crashes both semantic representations instead of producing the selected exact value. This is well below the documented ordinary parser byte budget. It is not exhaustion caused by an enormous allocation.

**Required correction:** Parse supported exact integer tokens without depending on the process’s decimal conversion threshold. Preserve the selected arbitrary-precision contract and ordinary typed failure behavior. Avoid making success depend on externally changing interpreter-wide settings.

**Closure/regression test:** Under the normal finite conversion setting, evaluate and bind a decimal token exceeding that threshold through direct evaluation and both frontend routes. Assert its exact mathematical value using arithmetic or bit-level checks that do not themselves require decimal rendering. Retain malformed/unsupported-number diagnostics. P2-2 must also be corrected for the reference route to complete.

### [P2-2] Constant UIDs cannot represent valid large computed integers

**Classification:** Local root: reference-model constant identity encoding.

**Location:** `garns/frontend/model.py:85–87`, particularly:

```python
return 'constant:' + repr(self.constant.canonical_key)
```

The reproduced failure is reached from `garns/frontend/templates.py:226` while recording the bound actual’s UID.

**Violated invariant:** Applied-definition and argument identity must support every admitted exact value and preserve entry-point parity. Identity construction must not fail merely because a supported arithmetic result has many decimal digits.

**Independent reproduction:**

This source uses only short integer tokens, avoiding P2-1:

```python
expression = '*'.join(['9999999999'] * 450)
source = (
    'module M<value V:Integer> {} export create M<'
    + expression
    + '> as x'
)
```

After parsing once:

- Candidate creation completes without error diagnostics.
- `Resolver.run()` escapes with `ValueError: Exceeds the limit (4300 digits) for integer string conversion`.
- The traceback terminates at `Symbol.uid` calling `repr(self.constant.canonical_key)`.

The arithmetic result exists successfully as a Python integer and GARNS `IntegerValue`; the failure occurs when converting its canonical key to a decimal-based string.

**Cause:** Constant UID encoding uses unrestricted host `repr` over integer payloads. Unlike the canonical tuple and integer hashing, that rendering invokes the host’s bounded integer-to-decimal conversion.

**Impact:** Supported multiplication can crash check/analyze and graph construction even after literal parsing is corrected. The standalone candidate route accepts the same source, establishing concrete parity failure. Large integers nested inside list canonical keys are exposed to the same UID mechanism.

**Required correction:** Encode constant identity using a representation that supports the complete admitted integer domain without bounded decimal rendering, preserving kind, payload, nested list structure and canonical equality. Keep graph identities opaque and nonpersistent as documented.

**Closure/regression test:** Bind the multiplication expression above through both representations and exercise reference identity construction. Verify equal computed values share constant identity, adjacent unequal values remain distinct, and nested-list integers work. Include a selected-world graph case so visitor identity/bindings cannot defer the failure until access.

## 2. Invariant analysis

### Surface and first-day source-to-visitor walkthrough

The cold public surface gives a coherent progression: author declarations and applications, distinguish syntax parsing from semantic checking, select worlds for analysis, then inspect direct graph views. The documentation’s GARNS snippets parse and resolve together in the acceptance test.

The real selected-world visitor fixture exercises source parsing, semantic analysis and `from_documents`, then checks:

- Evaluated integer, normalized string and list bindings.
- Authored alias enumeration and structured case-preserving paths.
- Alias targets, followed lookup and unapplied alias-template `None`.
- Ordered applied arguments.
- Preserved requires ASTs and constant-referencing name expressions.
- Read-only syntax views.

The new ABC properties have explicit defaults: `arguments=()`, `constant_value=None`, `alias_target=None`. Parser-free smoke implementations continue passing. No new mutable lifecycle command or incomplete lifecycle pair is introduced by these read-only views.

No independent naming, placement or default defect was established. The exact-integer claim fails operationally in the two cases above.

### Declaration inventory and entry points

The grammar-derived inventory and executed acceptance matrix cover:

| Families | Executed coverage |
| --- | --- |
| module, world, build, deployment | Primary/full/partial selected definitions through both representations |
| type, intent, record, trait, value | Primary/full/partial selection through both representations |
| recipe read, recipe mutate, profile, alias | Primary/full/partial selection through both representations |

The test asserts selected body locations or concrete type results, rather than acceptance alone. Functions, predicates and field `use` declarations are accurately excluded from newly admitted template parameter clauses.

Check uses the ordinary Resolver. Analyze and graph access retain that resolver and selected-world analysis. Candidate creation consumes the shared template mechanisms with its documented body/import limitations. P2-2 demonstrates a concrete supported-value parity failure despite this otherwise passing matrix.

### Shared ownership and formal-aware replay

Actual call sites retain:

- `template_core.bind_formals` for scheduling.
- `accepts_kind` for common kind admission.
- `match_pattern` for recursive matching and capture consistency.
- `most_specific` for ordering.
- `values.types.constant_type_identity` for recursive value-type admission.
- `values.evaluator.evaluate` for supported operations.
- `SubstitutionContext` for scoped failure permission.
- `ExpansionGuard` for alias recursion/budget boundaries.

Formal-aware pattern formation remains adapter work using those owners. The executed tests cover empty, nested and grouped lists; preceding type context; independent malformed patterns; canonical non-deduced expression values; and full/partial ordering in both declaration orders.

The attacks did not establish another binding, evaluation or selection owner.

### Failure boundaries, identity and compatibility

The focused suite retains hard caller errors, malformed independent expressions, unsupported operations, ambiguity and selected non-alias body failures, alongside candidate-local dependent rejection and alias transparency.

Historical receiver identity and causal lookup repairs remain intact. The public value classes retain exact scalar payloads, normalization, immutable lists, kind-sensitive canonical keys and typed supported operations.

The failures found are at integer text boundaries, not arithmetic precision or matching. Passing ordinary-value and historical regressions does not cover these boundaries.

## 3. Risks and next action

The tests and inspection establish broad family, visitor and historical regression coverage, but the new integer counterexamples are outside the checked-in suite and block final acceptance.

The next action is one bounded remediation covering P2-1 and P2-2, with their regression tests, followed by this Code reviewer’s closure verification and the required gate evidence on the revised exact tuple. No architectural redesign or additional reviewer is indicated.

HEAD remained `66c3efe244c3539b6de99560815455a62ca5276c` at review completion.
