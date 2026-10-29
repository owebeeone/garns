# ExpressionValues Final Gate 3 — STATE-AXIS REVIEW, REMEDIATION 1

**Review object:** Final values/templates/aliases implementation at `0e2bdeb1b82407ecfbbed12c66fd544855777e46`, including `dev-docs/ExpressionValues-Acceptance-Checkpoint.md`. First remediation of the final implementation gate.

**Baseline:** `D:/projects/limbo/garns-wz/garns` — corrected tuple `0e2bdeb1b82407ecfbbed12c66fd544855777e46`, compared with initial final-gate tuple `66c3efe244c3539b6de99560815455a62ca5276c`. Sources inspected through working-tree reads and committed diffs, retaining aggregate Gate 1/2 and initial Gate 3 evidence. HEAD matched the requested tuple at start and completion; the scoped working-tree diff was empty.

**Date:** 29 October 2026.

**Axis:** State — canonical and selected-owner identity, pending evaluation, speculative isolation, causal failure classification and fail-closed behavior. Independent, adversarial, read-only continuation by the originating State reviewer. The other axis runs in parallel; nothing here relies on its current report. Filed verbatim by the lane owner.

**Verdict: GO** — State P2-9 is independently verified closed. Historical State and Gate 1 closures remain intact. No new P0, P1, P2 or P3 finding established.

---

## Historical finding closure table

“Closed” concerns the originating counterexample and controls. Final acceptance additionally requires the independent Code verdict and owner’s complete-suite evidence on the same tuple.

| ID | Original reproduction retraced | Status |
| --- | --- | --- |
| Gate 1 State P2-1: list addition escapes as a host exception | Reran direct evaluator and both-adapter regressions for `[1]+[2]` and `[1]+1`; typed failure behavior remains intact. | Closed; retained |
| Gate 1 State P2-2: lost expected types for empty lists/defaults | Reran explicit/default empty-list and nested-list regressions through both adapters. Recursive expected-type propagation remains present. | Closed; retained |
| Gate 1 State P2-3: preceding/captured bindings omitted from constraints | Reran dependent constraint/default/capture regressions and inspected current formal-type environment flow. | Closed; retained |
| Gate 2 State P2-1: captured member identities omit owner | Retained the initial final-gate independent retrace of the exact captured `Row`/`Link` program; reran owner, repeated-reference, alias and parameterized-member regressions on this tuple. | Closed; retained |
| Gate 2 State P2-2: enclosing dependence suppresses independent failures | Reran original `V+(1+"x")` declaration-order permutations, literal-only alias-forwarding failures, direct dependent controls and nested-token controls. | Closed; retained |
| Gate 2 State P2-3: defaults bypass expected-type binding | Reran original `list<Integer>=[]` success and `Integer="x"` hard-error cases, needed-dependent and unused-default controls. | Closed; retained |
| Gate 2 State P2-4: specialized alias recursion precedes guard | Reran direct specialized cycle, indirect cycle, growing application and finite-chain controls. Failures remain controlled. | Closed; retained |
| Gate 2 State P2-5: rejection reasons discarded | Reran no-primary `M<T,T.Missing>` with separate applications; diagnostics retain reasons and distinct argument evidence. | Closed; retained |
| Gate 2 State P2-6: list expected-type failures lose causal evidence | Reran `W:T=[]` and `W:T=[1]`, valid list substitutions and independent wrong-expectation controls. | Closed; retained |
| Gate 2 State P2-7: every list reference treated as dependent | Reran constant-alias and unknown-name list cases in both declaration orders. Independent errors remain hard. | Closed; retained |
| Gate 2 State P2-8: dependent child hides independent sibling | Independently reran the exact original `[V+"x",1+"x"]` source, reversed elements, both declaration orders and both routes. All eight route/order combinations hard-fail. Expanded sibling/nesting controls also pass. | Closed; retained |
| Gate 3 State P2-9: fixed alias patterns bypass formal value types | Independently reran original scalar and list alias examples in both declaration orders through Resolver, standalone creation and selected-world analysis. All now produce hard diagnostics. Correct aliases, grouped aliases, bare deduction and pending-type controls pass. | Closed |

## Changed-range analysis

The correction changes four production files and two test files, with filed review/remediation records and checkpoint updates.

- `frontend/specialization.py`, `pattern_arguments`, now routes resolved fixed references through existing `formal_argument` admission. Parameter/dependent references retain their deduction representation. The preceding-pattern context supplies expected types.
- `frontend/creation_binding.py` extracts the existing pending-constant construction into `pending_constant` and retains fixed values as pending expressions when their formal expected type is unresolved. This permits later replay instead of prematurely rejecting a potentially valid pattern.
- `values/evaluator.py` converts decimal tokens in bounded chunks using exact arithmetic.
- `frontend/model.py` renders integer components of opaque constant UIDs in hexadecimal, recursively through tuple keys. Public canonical keys, equality and hashing remain unchanged.
- Added tests cover the original alias-pattern counterexamples, selected-world analysis, large literal/computed integers, recursive identity and graph access.

The alias correction addresses P2-9 within existing formal-aware admission and replay paths. The integer corrections correspond to prior-round Code P2-1/P2-2 in the merged remediation plan; their originating closure belongs to the Code reviewer.

**New-root classification:** zero new local roots; zero new architectural roots established. The corrected State P2-9 remains a local omission, without changing the shared evaluator, selector or failure-permission architecture.

## 0. Evidence base

Read the complete remediation State prompt and merged `ExpressionValues-Acceptance-RemPlan-1.md`, together with the filed initial Code report as legitimate prior-round evidence. Retained the initial State review’s repository instructions, review-loop skill/template, accepted design, implementation plan, integration map, gate history and public documentation context.

Inspected the complete production/test correction from `66c3efe244c3539b6de99560815455a62ca5276c` to `0e2bdeb1b82407ecfbbed12c66fd544855777e46`, particularly:

- `frontend/specialization.py`: fixed-reference formal admission and preceding-pattern context.
- `frontend/creation_binding.py`: `resolve_formal_argument`, pending construction, expected-type admission and `check_kind`.
- `values/evaluator.py`: exact decimal-token ingress.
- `frontend/model.py`: recursive constant UID rendering.
- Added acceptance/evaluator regressions and the updated acceptance checkpoint.
- Retained candidate replay, ordering, causal evidence and journal cleanup paths.

Executed the authorized focused command:

```powershell
$env:PYTHONPATH='tests'
../.venv/Scripts/python.exe -B -m unittest test_template_acceptance test_generic_declarations test_values test_value_evaluator test_constant_arguments test_module_creation test_frontend test_specialization test_postgresql_probe test_creation_sfinae test_protocols test_references
```

**Result: 208 tests passed in 81.371 seconds.**

Additional no-write, in-memory probes independently established:

1. Original P2-9 scalar/list failures in both declaration orders, both binding representations and selected-world analysis.
2. Correct scalar/list aliases and grouped-reference controls.
3. Bare value-parameter deduction.
4. Dependent fixed-alias fallback for `Integer` and specialization selection for `Text`.
5. Empty/nested-list full-over-partial ordering in both declaration orders.
6. Original P2-8 across both element orders, declaration orders and routes.
7. Balanced Resolver substitution frames, candidate tokens and speculative-effect count after dependent fixed-alias rejection.

The owner’s complete default unit suite was not duplicated. No current Code re-verdict was accessed. No files were written, Git mutations performed, builds run, dependencies installed or databases accessed.

At completion, HEAD remained `0e2bdeb1b82407ecfbbed12c66fd544855777e46`; scoped implementation, test and controlling-document diffs against HEAD were empty.

## Problem, requirement provenance, and scope

The operator selected immutable string/exact-integer/list values, ordinary evaluated arguments, aliases preserving entity kind and identity, and shared binding/deduction/substitution/SFINAE/ordering across all templatable declarations. Staged implementation and final gate review on main are explicit requirements.

The concrete P2-9 problem was that replacing an invalid literal specialization pattern with a transparent constant alias changed a hard definition error into silent acceptance on the Ref route. The standalone route rejected the same source.

The remedy directly addresses that discrepancy using the existing formal-aware value admission service. Preserving pending fixed values on the candidate route is necessary to retain the accepted dependent expected-type behavior; it avoids treating an unresolved expected type as a concrete mismatch.

The supported routes demonstrate feasibility through the independent probes and focused gate. No infrastructure, dependency or broader frontend rewrite is required. The changes remain within authorized evaluator/frontend/identity/test/document components. Backends, scopes/migrator, dependencies and deferred standalone runtime/body capabilities remain outside this correction.

The integer changes retain the selected arbitrary-precision value domain and opaque, nonpersistent identity contract. They do not add an interpreter-global prerequisite or relax public value equality.

No unauthorized scope expansion or unsupported blocking prerequisite was established.

## 2. Invariant analysis

### Original P2-9 now fails closed

The exact scalar program was rerun:

```garns
alias TextValue = "x";
module F<value V:Integer> {}
specialize module F<TextValue> {}
export create F<1> as x
```

The exact list variant was also rerun:

```garns
alias Bad = ["x"];
module F<value V:list<Integer>> {}
specialize module F<Bad> {}
export create F<[1]> as x
```

Both declaration orders now produce hard diagnostics through Resolver and standalone creation. Selected-world `analyze_resolved` variants also report diagnostics. The independently malformed fixed patterns are no longer treated as harmless unused candidates.

### Deduction and pending expected types survive the correction

Correct integer/list aliases and grouped aliases succeed.

A bodyless family with a bare value deduction variable remains viable:

```garns
module F<value V:Integer>;
specialize<value N:Integer> module F<N> {}
export create F<1> as x
```

The dependent fixed-alias pattern remains contextual:

```garns
alias TextValue = "x";
module F<type T,value V:T> {}
specialize<type U> module F<U,TextValue> {}
```

Independent probes verified that `F<Integer,1>` rejects the specialization and uses the primary, while `F<Text,"x">` selects the specialization. Both routes succeed with the appropriate selected body.

This establishes that the remedy validates fixed aliases without converting bare deduction variables into prematurely evaluated constants.

### Ordering, causal boundaries and cleanup remain intact

Independent empty/nested-list ordering probes select the full specialization over its partial counterpart in both declaration orders. The focused matrix additionally covers grouped lists, computed values, alias elements and nominal-type rejection.

Original P2-8 remains corrected in all required order/route combinations. Independent malformed siblings remain hard; dependent-only failures retain fallback behavior. Outer versus inactive-inner candidate evidence, selected-body barriers and unsupported/host failure controls pass.

After dependent fixed-alias rejection, Resolver frames and candidate-token stacks are empty and its speculative-effect count is zero. Existing reference buffering, rollback and winner-only publication regressions pass.

### Aggregate family and visitor assessment

The focused gate retains the grammar-derived inventory and primary/full/partial selected-body checks for module, world, build, deployment, type, intent, record, trait, value, read/mutate recipe, profile and alias.

Check and selected-world analysis retain the same Ref resolver. Standalone creation retains its documented body/import limitations while sharing the supported binding/selection/value mechanisms.

Visitor regressions continue exposing immutable values, ordered arguments, authored aliases, alias targets and formal bindings. Authored requires syntax and resolved name references remain intact. Selected-owner, repeated-reference and alias-identity regressions pass.

## 3. Risks and next action

No new blocking or advisory finding was established. This is the first final-gate remediation, and the originating State finding is closed.

The owner should file this report verbatim and merge it with the independent Code re-verdict and complete default-suite result at `0e2bdeb1b82407ecfbbed12c66fd544855777e46`. This State GO does not independently declare final acceptance or authorize work outside the existing feature boundary.

Final verified HEAD: `0e2bdeb1b82407ecfbbed12c66fd544855777e46`.
