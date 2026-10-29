# ExpressionValues Templates Gate 2 — STATE-AXIS REVIEW

**Review object:** Gate 2 specialization/context and alias integration, final remediation round 2, at `bd6244e70260958b2717e9abb63afe59c02839c3`. Implementation checkpoint; final implementation acceptance remains separate.

**Baseline:** `D:\projects\limbo\garns-wz\garns` — `bd6244e70260958b2717e9abb63afe59c02839c3`. Original checkpoint: `fd84aae759bf22d55dee448f5a94e774b1b5a663`. Round-1 checkpoint: `915553536e2982ca800ba294e291d3d62f8abee4`. Sources were inspected from the working tree and committed diffs. HEAD matched the supplied tuple at start and end. Final `git diff HEAD -- garns tests dev-docs/ExpressionValues-DRAFT.md dev-docs/ExpressionValues-ImplementationPlan-DRAFT.md` was empty.

**Date:** 29 October 2026.

**Axis:** State — binding identity, speculative isolation, causal dependency classification and fail-closed diagnostics. Independent, adversarial, read-only. This fresh reviewer replaces the preceding State reviewer and inherits its findings. No current peer report was accessed. Filed verbatim by the lane owner.

**Verdict: NO-GO** — the six inherited originating counterexamples are corrected, but one new local P2 finding blocks Gate 2. This is the final permitted remediation round; the gate must stop.

---

## 0. Evidence base

Read the complete final State prompt, review-loop skill, workspace/member `AGENTS.md`, workspace `AGENTS_GWZ.md`, original and round-1 State reports, and both merged remediation plans.

Controlling documents inspected:

- `ExpressionValues-DRAFT.md`: value and list contracts, normative immediate-substitution table, seven closure cases, alias and identity requirements.
- `ExpressionValues-ImplementationPlan-DRAFT.md`: authorized scope, shared ownership and mandatory staged gates.
- `ExpressionValues-Integration.md`.
- `ExpressionValues-Templates-Checkpoint.md`.
- `ExpressionValues-Core-Verdict.md`.

Neither member nor workspace `dev-docs/CurrentProgramCheckpoint.md` exists at the inspected paths. The supplied exact tuple and object-specific checkpoint governed this review.

Inspected `HEAD^..HEAD` and the specified correction range `915553536e2982ca800ba294e291d3d62f8abee4..bd6244e70260958b2717e9abb63afe59c02839c3`, including:

- `garns/values/evaluator.py`, lines 19–149: operation and expected-type evidence, inferred list element expectations and independent-subtree validation.
- `frontend/creation_binding.py`: evaluator adaptation, owner-bearing member keys, alias guards, binding and selected-body boundaries.
- `frontend/constant_values.py`: lookup evidence and evaluator failure adaptation.
- `frontend/substitution_context.py`: candidate tokens, rollback, interface/body frames and expansion guard.
- `frontend/creation_selection.py`: defaults, deferred replay, alias viability and rejection publication.
- `frontend/specialization.py`: formal-aware defaults, captured-token assignment, rollback and rejection diagnostics.
- `frontend/composition.py`: alias expansion and propagated receiver evidence.
- Changed reference rebuilding in `frontend/resolver.py`.
- `frontend/creation_probe.py`, `module_creation.py`, `instantiation_context.py` and changed schema validation in `semantics.py`.
- Cross-route fixtures in `tests/test_generic_declarations.py`, especially lines 150–290.

Executed the authorized focused gate:

```powershell
$env:PYTHONPATH='tests'
../.venv/Scripts/python.exe -B -m unittest test_generic_declarations test_values test_value_evaluator test_constant_arguments test_module_creation test_frontend test_specialization test_postgresql_probe test_creation_sfinae test_protocols
```

Result: **166 tests passed in 59.911 seconds**.

Additional no-write in-memory parser/Resolver/collector/creation probes tested the new list-validation path with literal elements, nondependent alias elements, unknown names and both primary/specialization declaration orders. Results appear under P2-7.

No writes, installations, backend operations or Git mutations were performed.

## Problem, requirement provenance, and scope

The operator authorized implementing common expression-value, template and alias services on main, with mandatory staged reviews. Gate 2 specifically claims consistent candidate interfaces, transparent aliases, expected-type binding, pending replay, preserved identity and controlled failure boundaries across both frontend routes.

The observed integration problem is concrete: the existing representations require adapters to shared evaluation, substitution and selection services. The existing Resolver and standalone creation routes are feasible supported routes, demonstrated by the focused suite and independent probes. No dependency, infrastructure, migrator, naming-scope or backend change is necessary for this gate.

The correction remains within the authorized frontend/value/test/document boundary. General alias publication is relevant to the claimed integration because module and callable aliases must retain their actual entity kind without schema-type coercion or allocation.

The new finding requires a localized correction to the new list validation path. It does not justify infrastructure expansion or another selection/evaluation algorithm. The Gate 3 family inventory, visitors, documentation and broader regression obligations remain deferred. P2-7 concerns a needed candidate default and fail-closed classification explicitly required at Gate 2.

## 1. Findings

### [P2-7] Independent list validation treats every reference as substitution-dependent

**Root classification:** Local.

**Location:** `garns/values/evaluator.py:67–70` and `125–149`, particularly the unconditional `return True` for identifier/path/type-reference nodes at lines 132–134.

**Violated invariant:** Nondependent malformed definitions remain hard diagnostics during a candidate probe. Naming a constant through a transparent alias must not convert an independent failure into candidate rejection.

The new early list-shape path checks independent subtrees before rejecting a list against a substituted non-list expected type. Its helper equates the presence of any reference with dependence. It neither resolves that reference nor consults its actual candidate-token evidence.

**Reproduction:**

```garns
alias One=1;
alias Choose<type T> = T;
specialize<type T,value W:T=[One,"x"]>
    alias Choose<list<T>> = T;
module M {
    public record Row {item:Choose<list<Integer>>}
}
export create M as x
```

The specialization deduces `T=Integer`. Its needed default is a heterogeneous list whose elements are independently `Integer` and `String`. No substitution can make `[One,"x"]` a valid homogeneous list.

Observed:

```text
Resolver errors: []
Standalone creation errors: []
Resolver candidate rejection records: 2
Standalone candidate rejection records: 1
```

Both routes silently reject the specialization and retain the primary.

Controls and variants:

| Needed default | Resolver | Standalone creation |
| --- | --- | --- |
| `[1,"x"]` | Hard `E_CONSTANT_OPERAND_TYPE: constant has wrong result type` | Hard resolution error with the same reason |
| `[One,"x"]`, with `alias One=1` | Silent primary fallback | Silent primary fallback |
| `[1,TextValue]`, with `alias TextValue="x"` | Silent primary fallback | Silent primary fallback |
| `[Unknown]` | Hard `E_NAME: unresolved identifier Unknown` | Silent primary fallback |

The `[One,"x"]` and `[Unknown]` results were independently reproduced with the specialization preceding and following the primary.

For `[One,"x"]`, the helper marks the first element as dependent solely because it is an identifier. The containing list is therefore never evaluated for its independent heterogeneous-element failure. The outer list-shape error receives the expected type’s candidate token and becomes SFINAE. For `[Unknown]`, the standalone path does not perform the lookup before that rejection, suppressing an independent unknown-name error.

**Impact:** Invalid nondependent definitions silently change selected implementations. Transparent constant aliases alter failure classification, and unknown-name handling can disagree across supported routes.

**Required correction:** Classify references by resolved causal evidence rather than syntax. Validate independent list formation, including reference lookup and element compatibility, before granting rejection on the substituted expected-type mismatch. Preserve the shared evaluator, contextual handling of empty lists, candidate-token isolation and selected-body barriers.

**Closure/regression test:** Exercise the exact program and both alias-element variants through both routes and declaration orders; require hard diagnostics. Require hard unknown-name diagnostics for `[Unknown]` in both routes. Retain successful fallback for valid `[]` and `[1]` checked against substituted `Integer`, valid list substitutions, and genuinely substituted heterogeneous expressions such as `[V,"x"]` whose mismatch depends on `V`.

This is a separate local root in the newly introduced validator. It does not reopen the original expected-type evidence omission or establish a new architectural root.

## 2. Invariant analysis

### Prior-finding closure table

These results are independently established by this replacement reviewer through executed regressions and call-site retracing. Closure concerns each originating counterexample; it does not imply overall acceptance.

| Inherited State finding | Disposition | Independent evidence |
| --- | --- | --- |
| P2-1: captured member keys omit selected owner | Closed | Executed the captured and parameterized member regression. Distinct component allocations produce different keys; repeated references and same-owner aliases agree. Inspected both owner-bearing return branches in `creation_binding.py`. |
| P2-2: enclosing-expression dependence suppresses independent failures | Closed for originating counterexamples | Executed `V+(1+"x")` in both declaration orders, the `Bad<T>` forwarding case and nested-token isolation controls. Independent inner failures remain hard; genuinely substituted operand failures reject candidates. P2-7 is a new local escape through the added list validator. |
| P2-3: reference defaults bypass expected-type binding | Closed for originating counterexamples | Executed typed `list<Integer>=[]`, nondependent `Integer="x"` and dependent expected-type defaults. Both routes accept the valid typed empty list and hard-fail the independent wrong-type default. Retraced formal-aware argument formation. |
| P2-4: specialized alias recursion precedes guarding | Closed | Executed direct and indirect specialized cycles, growing application and finite-chain controls. Inspected the selection guard entered before recursive target viability. No host recursion exception occurred. |
| P2-5: reference rejection reasons discarded | Closed | Executed the no-primary missing-member fixture with two applications. Diagnostics expose `Missing`; rejection records distinguish argument identities. Inspected rollback followed by intentional rejection publication. |
| P2-6: early list checks discard expected-type evidence | Closed for originating counterexamples | Executed both `W:T=[]` and `W:T=[1]` with `T=Integer`: both routes fall back and retain rejection evidence. List-type substitutions succeed; nondependent expected mismatches remain hard. Inspected expected-token propagation into early shape errors and inferred element expectations. |

### Changed-range analysis

Successful reference rebuilding now preserves candidate tokens through lexical lookup, member lookup, bases, value-type traversal and alias expansion. The executed chained-member tests cover `T.Inner.Missing`, an additional alias chain, both declaration orders and an independent concrete-prefix control.

General alias publication adds `InstantiationContext.resolved_aliases`, with the same mapping-freeze policy as other published maps. `scan_members` resolves alias targets into that map, suppresses the synthetic root reference and continues before schema-type validation. Executed module/profile/recipe fixtures preserve applied `Text` bindings and equal target keys without creating another component. Schema fields and ordinary type declarations still reject concrete module targets.

Alias publication occurs in member scanning rather than candidate viability. Candidate lookup continues buffering reference effects; only the selected probe commits them. Reference selection rolls back speculative sequence additions and suspends graph hooks. Candidate tokens, argument-cause truncation and selected-body context cleanup retain their explicit unwind paths.

The list correction properly attaches expected-type tokens and propagates inferred element expectation evidence. Its new syntactic independent-subtree check introduces P2-7: references are treated as dependent before their actual provenance is established.

### Immediate-substitution table and seven closure cases

The focused fixtures and inspected call sites support:

1. **Dependent missing member:** Candidate-local rejection remains functional.
2. **Transparent alias parity:** Direct and alias-mediated lookup failures retain the same classification.
3. **Substituted operand mismatch:** Direct/alias mismatch rejects candidates; explicit invalid caller arguments remain hard.
4. **Needed defaults:** Dependent defaults and skipped unused defaults work; originating expected-type defects are corrected. P2-7 exposes independent failures hidden by the new list path.
5. **Nondependent alias errors:** Existing independent inner-expression and forwarding fixtures remain hard. List references expose the new exception.
6. **Nested selection:** No-viable nested selection can reject the outer candidate; ambiguity and selected non-alias body errors remain hard.
7. **Post-selection failures and recursion:** Body barriers and typed cycle/budget diagnostics remain active; finite alias chains succeed.

No additional reproducible owner-identity, rejected-candidate allocation or callback-publication defect was found. The passing suite does not establish the independent-reference invariant refuted above.

## 3. Risks and next action

P2-7 adds **one local root**. With the supplied ledger, Gate 2 now records **one architectural root and eleven local roots**. No new architectural root was established.

The single next action is to record Gate 2 as **stopped, NO-GO**, and return the remaining defect and exhausted remediation count to the operator for disposition. No third remediation is authorized by this review. Gate 3 remains outstanding and must not be treated as accepted.
