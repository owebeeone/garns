# ExpressionValues Final Gate 3 — STATE-AXIS REVIEW

**Review object:** Final values/templates/aliases implementation and `dev-docs/ExpressionValues-Acceptance-Checkpoint.md` at `66c3efe244c3539b6de99560815455a62ca5276c`. Gate 3 remains unaccepted.

**Baseline:** `D:/projects/limbo/garns-wz/garns` — `66c3efe244c3539b6de99560815455a62ca5276c`. Inspected working-tree sources, the committed range `23c21d5..66c3efe244c3539b6de99560815455a62ca5276c`, aggregate implementation and historical State evidence. HEAD matched the exact tuple at start and completion; scoped source/test/document diffs against HEAD were empty.

**Date:** 29 October 2026.

**Axis:** State — canonical and selected-owner identity, pending evaluation, speculative isolation, causal failure classification and fail-closed behavior. Independent, adversarial, read-only. The other axis runs in parallel; nothing here relies on it. Filed verbatim by the lane owner.

**Verdict: NO-GO** — one new local P2 finding blocks final acceptance. Historical State P2-1 through P2-8 retain their closures. I pre-commit to GO on a revision that resolves P2-9 as specified, provided focused gates remain green and re-review establishes no further blocking defect.

---

## Historical finding closure table

The fresh final-gate State reviewer inherits the originating closure duties. Closure below concerns the original counterexample, not final acceptance.

| ID | Original reproduction retraced | Status |
| --- | --- | --- |
| Gate 1 P2-1: list addition escapes as a host exception | Executed evaluator and both-adapter regressions for `[1]+[2]` and `[1]+1`; inspected explicit scalar addition admission and typed failure handling. | Closed |
| Gate 1 P2-2: lost expected types for empty lists/defaults | Executed explicit/default empty-list and nested-list regressions; inspected recursive expected-type flow through both binding adapters. | Closed |
| Gate 1 P2-3: preceding/captured bindings omitted from constraints | Executed binding/default/capture regressions; inspected accumulated environments passed to expected-type resolution and kind checking. | Closed |
| State P2-1: captured member identities omit owner | Independently reran the exact original captured `Row`/`Link` source with two `M<Text>` allocations. Both routes succeed and standalone `row` keys differ. Executed repetition, alias and parameterized-member controls. | Closed |
| State P2-2: enclosing dependence suppresses independent failures | Executed original `V+(1+"x")` in both declaration orders and the literal-only `Bad<T>` forwarding case. Both routes hard-fail. Direct substituted-operand and nested-candidate controls pass. | Closed |
| State P2-3: defaults bypass expected-type binding | Executed original `list<Integer>=[]` and `Integer="x"` cases. Both routes accept the first and hard-fail the second. Needed-dependent and unused-default controls pass. | Closed |
| State P2-4: specialized alias recursion precedes guard | Executed original specialized `Loop<list<T>>` cycle, indirect cycle, growing application and finite-chain control. Controlled diagnostics replace host recursion. | Closed |
| State P2-5: rejection reasons discarded | Executed original no-primary `M<T,T.Missing>` with two applications. Diagnostics retain `Missing`, and rejection argument identities distinguish applications. | Closed |
| State P2-6: list expected-type failures lose causal evidence | Executed original `W:T=[]` and `W:T=[1]` cases. Both routes permit dependent fallback and retain rejection evidence; valid list and independent wrong-expectation controls pass. | Closed |
| State P2-7: every list reference treated as dependent | Executed constant-alias and unknown-name cases, including `[One,"x"]`, `[1,TextValue]`, `[Unknown]` and `[[],Unknown]`, with both declaration orders. Independent errors remain hard on both routes. | Closed |
| State P2-8: dependent child hides independent sibling | Independently reran the exact original source with `[V+"x",1+"x"]`, reversed elements, both declaration orders and both routes: all eight route/order combinations produce the required hard independent operand error. Executed expanded nested/grouped/sibling controls. | Closed |

## Changed-range analysis

The final-stage delta changes frontend value-pattern formation and replay, pending expected-type handling, evaluated-value ordering, graph accessors, tests and documentation.

- `frontend/specialization.py:153–199` introduces formal-aware pattern formation, while retaining bare references as deduction variables. This distinction is necessary, but fixed constant aliases also take that bypass; missing subsequent value-type validation produces P2-9.
- `specialization.py` and `creation_selection.py` replay dependent patterns after deduction and replace successfully evaluated non-deduced value patterns with canonical values for shared ordering. Bare deduction variables and type/member patterns retain their representations.
- `values/evaluator.py:19–49` adds pending expected-type handling through the existing independent-subtree validator. The executed controls establish that pending context does not conceal malformed closed payload expressions.
- The adapters forward pending expected types and recognize unresolved pattern types without fabricating values.
- `resolved_graph/api.py` and `adapter.py` add evaluated values, ordered arguments and alias targets; actual formal declarations are retained for binding views, and alias declarations are enumerated.
- Tests add the complete family inventory, selected-body assertions, contextual list/order cases, visitor checks and executable public examples.

The changes remain within the authorized feature boundary. **New-root classification: one local root, P2-9; zero new architectural roots established.** The existing expected-type services can supply the missing check without replacing the shared mechanism.

## 0. Evidence base

Read the canonical State prompt, review-loop skill and canonical prompt template, workspace/member `AGENTS.md`, workspace `AGENTS_GWZ.md`, historical Core State reports, historical Templates State reports and accepted gate verdicts.

Read the controlling design, implementation plan, integration map, acceptance checkpoint, design/Core/Templates verdicts, `TEMPLATES.md`, `README.md` and `FRONTEND_STRUCTURE.md`. The supplied exact tuple and object-specific checkpoint govern this review.

Inspected the aggregate boundaries in:

- `garns/values/__init__.py` and `values/evaluator.py`, including canonical identities, immutable payloads, expected types, arithmetic evidence and complete independent-subtree traversal.
- `frontend/templates.py`, especially formal-aware argument formation and ordinary application validation.
- `frontend/constant_values.py`, `creation_binding.py`, `specialization.py` and `creation_selection.py`.
- `frontend/substitution_context.py` and `creation_probe.py`, including token/frame cleanup, effect rollback, typed lookup adaptation and winner-only publication.
- `frontend/analysis.py` and resolved graph API/adapter.
- `tests/test_template_acceptance.py`, `test_generic_declarations.py`, `test_value_evaluator.py` and the retained focused groups.

Executed the authorized focused gate:

```powershell
$env:PYTHONPATH='tests'
../.venv/Scripts/python.exe -B -m unittest test_template_acceptance test_generic_declarations test_values test_value_evaluator test_constant_arguments test_module_creation test_frontend test_specialization test_postgresql_probe test_creation_sfinae test_protocols test_references
```

**Result: 204 tests passed in 95.409 seconds.**

Additional no-write, in-memory probes independently checked:

1. The exact original captured-owner counterexample.
2. Original P2-8 across both element orders, declaration orders and frontend routes.
3. Wrong-type fixed scalar/list alias patterns in both declaration orders, with direct/grouped literal and correctly typed alias controls.
4. The wrong-type fixed alias pattern through `analyze_resolved`.

The complete default unit suite belongs to the lane owner and was not duplicated. No current peer report was accessed. No files were written, Git mutations performed, builds run, dependencies installed or databases accessed.

## Problem, requirement provenance, and scope

The operator requested immutable string/exact-integer/list values, ordinary evaluated arguments, aliases preserving every entity kind, and one shared binding/deduction/substitution/SFINAE/ordering mechanism across all templatable kinds. The operator authorized staged implementation on main and proceeding into this final gate after Gate 2 acceptance.

The observed integration problem is that the Ref/Symbol frontend and standalone candidate representation must preserve the same value, binding, identity and failure contracts. Gate 3 additionally requires a complete declaration inventory, supported entry-point parity, visitor exposure and documentation acceptance.

The existing routes are feasible: the focused gate exercises both representations across the complete family matrix, and independent probes reproduce both the successful historical corrections and the remaining defect. No infrastructure or dependency prerequisite is demonstrated or needed. P2-9 has a localized remedy using existing formal/type validation.

Frontend/value integration, graph API/adapter, synthetic tests and documentation changes are authorized. Backends, probes, scopes/migrator, dependencies and old IR material remain reference-only. The documented standalone import, general inheritance, arbitrary-body and structural-resource limitations do not block this template integration by themselves.

P2-9 is within the selected contract: an independent malformed specialization definition must remain a hard diagnostic, including when it is unused. Its suppression cannot be justified by those deferrals or by prior acceptance.

## 1. Findings

### [P2-9] Fixed constant-alias patterns bypass formal value-type validation on the Ref route

**Root classification:** Local.

**Location:** `garns/frontend/specialization.py:188–195`, particularly the bare-reference branch at lines 189–192; registration at lines 154–158 checks parameter category with `matches_kind`, but does not validate the constant against the formal’s declared value type.

**Violated invariant:** Transparent aliases preserve value semantics. An independently malformed fixed specialization pattern must be a hard diagnostic, regardless of declaration order or whether the candidate matches the current application. Supported entry points must agree.

**Reproduction:**

```garns
alias TextValue = "x";
module F<value V:Integer> {}
specialize module F<TextValue> {}
export create F<1> as x
```

Independently observed:

```text
Resolver.run():
diagnostics = []

create_components(collect_modules(...)):
DiagnosticCode.RESOLUTION: argument has the wrong kind for V
```

Reversing primary and specialization declaration order gives the same disagreement.

A list variant also reproduces it:

```garns
alias Bad = ["x"];
module F<value V:list<Integer>> {}
specialize module F<Bad> {}
export create F<[1]> as x
```

Again, Resolver reports no diagnostics while standalone creation hard-fails. The fixed specialization is independently invalid even though it cannot match the valid integer application.

Controls:

- Replacing `TextValue` with `"x"` or `("x")` correctly produces a hard wrong-result-type diagnostic on both routes.
- Replacing it with an integer alias correctly succeeds on both routes.
- Embedding the malformed scalar-pattern family in a selected world/build and calling `analyze_resolved` also produces **no diagnostics**.

**Cause:** Pattern formation deliberately avoids evaluating bare references so free parameters remain deduction variables. However, that syntax branch also admits aliases resolving to concrete values. After dereferencing, the Ref adapter only checks the broad `value` category. The string constant therefore enters an `Integer` family’s pattern set and is later treated as a harmless nonmatching candidate. The standalone adapter performs `check_kind` against the formal and rejects it.

**Impact:** `check` and `analyze` silently admit malformed independent definitions that standalone creation rejects. Adding an alias changes an invalid literal pattern into an accepted definition, violating alias transparency and the fail-closed boundary.

**Required correction:** Preserve bare deduction variables, but validate concrete resolved value patterns against their formal’s resolved expected type using preceding pattern bindings. Retain pending/dependent formation and causal classification when the expected type genuinely depends on free parameters. Do not validate a fixed bad pattern using caller actuals in a way that hides its independent invalidity.

**Closure/regression test:** Cover scalar and list fixed aliases of the wrong declared type, both declaration orders and both representations; assert hard diagnostics even when the candidate does not match. Include the selected-world analysis route. Keep correctly typed aliases, bare value deduction variables, dependent expected-type fallback, and contextual empty/nested-list ordering controls green.

## 2. Invariant analysis

**All-family selection and entry points.** The executed inventory covers module, world, build, deployment, type, intent, record, trait, value, read/mutate recipe, profile and alias primary/full/partial selection. It asserts selected bodies and instruments the shared binding/matching/ordering owners. Check and analysis share the Ref resolver; standalone selection uses the candidate adapter. P2-9 prevents claiming complete parity.

**Pending and independent validation.** Pending expected types preserve pending results while validating independent payloads. The focused evaluator tests exercise invalid closed arithmetic and unsupported operations behind pending names, contextual empties and successful pending controls.

**Historical causal boundaries.** Original P2-8 now hard-fails in every required ordering. Expanded regressions cover grouped/nested lists, aliased independent values, unknown names, unsupported operations and incompatible successful independent siblings. Outer-token versus inactive-inner-token controls pass; body frames deny rejection based on outer evidence. Host exceptions remain distinct from typed candidate failures.

**Ordering and identity.** Computed strings/lists and contextual empty patterns use canonical evaluated identity. Full-versus-partial tests pass in both declaration orders, including nested/grouped empties and aliased elements. Deduction variables remain available. NFC strings, exact integers, ordered list payloads and nominal type rejection retain their tested behavior.

**Selected-instance isolation.** The exact captured-owner program retains different member keys across allocations. Same-owner repetition, aliases and parameterized-member controls pass. Definition reuse does not merge the tested component allocations.

**Speculative effects.** Reference-side journals roll back applications, resolutions, obligations, traces and nested rejections while suspending publication hooks. Standalone probes buffer references and commit the selected winner. Cleanup remains in `finally` paths; the focused SFINAE/reference regressions pass.

**Visitor and source preservation.** The executed visitor fixture exposes evaluated binding values, applied arguments, authored aliases and resolved targets. Open alias templates remain unresolved through `alias_target`. Requires expressions retain authored syntax and resolved constant-name references; the exposed syntax view rejects mutation.

## 3. Risks and next action

The passing focused gate does not cover the fixed alias-pattern failure established here. The owner’s full-suite result must also be recorded, but cannot close this counterexample.

Apply one localized correction for P2-9 with the specified regression matrix, settle a new tuple and obtain State re-verification under the final gate’s remediation rules. No redesign, dependency change or expansion into deferred runtime/backend work is implied.

Final verified HEAD: `66c3efe244c3539b6de99560815455a62ca5276c`.
