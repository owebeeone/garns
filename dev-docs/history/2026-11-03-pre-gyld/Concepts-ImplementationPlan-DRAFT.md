# Concepts: implementation plan

Status: plan draft, 29 October 2026. Deliverable: this document only. No concepts
implementation is started or authorized by creating this plan. The operator
requested an implementation plan following the dual-GO concepts design review.

Design authority: Concepts-DRAFT.md at member revision
`63c6a593ec402100a7772e65fa6c76c58a41e4a7`, document blob
`b22189104c978181b6a99fc4abb67a283b6bd985`; see Concepts-Verdict.md and the
verbatim Consistency/Safety reports. Preserve those selected rules, not an earlier
version of the draft or an inferred C++ compatibility requirement.

## Outcome and boundaries

Implement immutable BooleanValue, named concepts, explicit `supports(...)` and
`evaluate(...)`, candidate-local `requires`, primary-only family-wide
`requires all`, and full/partial concept specialization through existing shared
template services. Identical patterns with different guards are admitted; guards
filter candidates, while existing pattern ordering determines specificity.

Expected editable components, once implementation is authorized: grammar/parser;
`garns/values/`; shared frontend binding/evaluation/substitution/selection and their
representation adapters; resolved-graph views where needed; focused tests and
language/development documentation. External dependencies are reference-only.
No new third-party dependency is needed. Do not implement naming scopes, migration
hints, identifier aliases, record inheritance or backend changes in this work.
Continue on main under the operator's existing workflow; no branch, PR or push.

## 0. Establish the accepted integration baseline

Before changing shared code, confirm acceptance of the separate expression-values/
shared-template implementation and record its exact revision and test results.
Its correction/review work is active while this plan is written; a committed
checkpoint alone is not evidence of acceptance. Inspect final shared-service APIs
at that baseline rather than treating today's moving source signatures as frozen.

Produce a compact call-site matrix for parse/check/analyze and the standalone
candidate route. For each, identify collection, argument binding, value evaluation,
candidate-interface entry, family admission, selected-body entry, rollback,
applied identity and result publication. Inventory modules, worlds, builds,
deployments, types/intents, records, traits, values, recipes, profiles and aliases;
add concepts as another adapter. Existing unsupported entry-path behavior must
be recorded and resolved within the agreed outcome, not silently called complete.

Current landmarks to revalidate: `frontend/template_core.py`,
`substitution_context.py`, `templates.py`, `specialization.py`,
`creation_binding.py`, `creation_selection.py`, `creation_probe.py`,
`constant_values.py`, `module_collector.py` and `module_structures.py`.
The two representations may retain thin adapters; they may not own separate
eligibility, evaluator or selection algorithms.

## 1. Extend the shared value/evaluation core

Add BooleanValue and its ValueKind, typed payload validation, canonical identity,
equality/hashing and type admission. Keep BooleanValue distinct from IntegerValue
even though Python considers bool an integer subtype. Update both representation
adapters and recursive list typing, including typed-empty Boolean lists.

Extend the one AST evaluator with Boolean literals, supported comparisons and
short-circuit `and`/`or`/`not`. Comparisons produce BooleanValue; logical operands
must be BooleanValue. Do not introduce truthiness or numeric coercion. Reuse
existing operand/type and EvaluationError contracts and resolved causal evidence.
Retain the current Integer/String operation policies; do not add unrelated
runtime operations to make examples convenient.

Evidence: Boolean/integer distinction, immutable payloads, Boolean template
arguments/defaults/lists, supported comparison results, invalid operand kinds,
short-circuit lookup suppression and pending-value propagation in both routes.

## 2. Parse and collect the selected surface

Add a concept declaration with the shared parameter header and condition body;
add primary/full/partial concept specialization forms. Represent local and
family-wide guards distinctly in the CST/model. Preserve existing value-level
`requires` on types/intents and existing host requirements without conflation.

Add explicit `supports(operand)` and `evaluate(expression)` condition nodes.
These are resolution constructs, not ordinary host function calls. Preserve
operand categories and authored ASTs for entity references, applied modules/types,
aliases and call expressions. An application must not be converted into text and
reparsed. Verify template delimiters, nested modes, parentheses, and guard placement
before every declaration kind's existing definition tail.

Reject `requires all` on specializations. A primary can carry both guard kinds;
absence of `requires all` must not infer a family guard from a local condition.
Use one common guard-header/collection path, with kind adapters only for the
existing definition tails. Define/test repeated-clause diagnostics rather than
letting parser ambiguity or declaration order choose a meaning.

Evidence: minimal syntax fixtures across the full declaration inventory,
unambiguous nested template/probe expressions, preserved value predicates and
positioned rejection of malformed clauses. Fixtures are proposed feature tests,
not a claim that the accepted design examples parse before this stage.

**Review gate A — shared core and public surface:** checkpoint the first value,
condition and declaration adapters. Dual Code/Surface and State review checks
shared ownership, explicit modes and compatibility before broad integration.

## 3. Implement shared condition resolution

Keep the existing shared AST evaluator as the traversal owner for values,
comparisons and Boolean composition. Add one shared condition/context integration
for explicit modes, with representation callbacks for name/type/member resolution
and applied-definition descriptions. `supports` routes its unevaluated operand
to resolution rather than evaluating children first. Do not embed either
resolver's objects into the value library or build a second condition interpreter.

`supports` resolves and type-checks without execution/allocation. It validates
call arguments/signatures and applied-definition arguments rather than just
finding a matching name. Well-formed runtime expressions can pass it. It does
not prove execution success, termination or constant-evaluability.

`evaluate` computes an admitted resolution-time expression. Truth requirements
need a BooleanValue result; false is a valid result, while invalid/unsupported/
runtime-only evaluation follows the accepted typed error rules. Named concept
applications bind through the shared template machinery and evaluate their
selected condition. A selected false concept result does not retry a less
specific concept definition.

Reuse pending-state and causal substitution evidence, not syntax-only tests for
whether an expression contains a name. Named concept expansion is transparent
in candidate-interface checking, while separately selected non-alias bodies keep
hard-error barriers. Nested ambiguity, nondependent malformed definitions,
unsupported compiler operations, cycles and budget failures remain hard.

Route speculative references, caches and result publication through existing
rollback boundaries. Preserve captures, selected owners and canonical arguments.
Do not merge separate creations or cache pending/failed checks as true.

Evidence: direct/named/alias parity; missing member and wrong signature;
true/false/runtime-only members; pending and short-circuit conditions; genuine
dependent rejection versus independent errors; nested selected-body failures;
cycles; and no leaked effects from failed probes.

## 4. Integrate family and candidate eligibility

After ordinary actual-argument binding, apply the primary's family guard using
family bindings. Retain pending guards until complete binding and require their
discharge at concrete acceptance. Family admission must not re-enter the same
selection recursively.

Bind/deduce each matching candidate and evaluate its local guard in the shared
candidate-interface context before ordering survivors. The primary's local guard
does not restrict specializations. Do not eagerly enter unrelated candidate
bodies merely to discover whether a header guard passes.

Change duplicate registration only as needed to admit equivalent patterns with
different guards. Keep genuine duplicate-definition checks. Apply the unchanged
shared pattern ordering after filtering: equally specific survivors are ambiguous;
conditions provide neither logical-strength ranking nor source-order preference.
Concept definitions use the same primary/full/partial selection service as all
other declarations. Do not implement a concept-only selector.

Evidence: family guard versus local guard including the zero/positive example;
matching specialization excluded by family admission; disjoint and overlapping
same-pattern guards; more-specific eligible winners; primary fallback; concept
full/partial selection; defaults/captures; order permutations; and no retry after
selected-body errors or a concept's selected false result.

**Review gate B — integration and failure boundaries:** dual review of a settled
checkpoint, with call-site evidence across both representations and concrete
failure/identity/isolation traces. Reviewers verify the common owner, not merely
similar output from duplicated code.

## 5. Explorer, regression and documentation acceptance

Expose concept declarations/applications, guard roles, bound arguments and their
ASTs through the existing graph API where required. Keep original names, case,
structured paths and identities. Eligibility evaluation must not replace runtime
predicate ASTs or add backend naming/storage interpretations.

Add representative end-to-end parse/check/analyze fixtures and standalone-route
parity fixtures. Use compact observable goldens where useful; direct tests remain
appropriate for value identity and failure boundaries. Do not add a serialized IR.
Update README, frontend structure/feature documentation and known limitations to
the behavior actually supported. Unsupported cases need explicit diagnostics.

Run focused concept/value/template/reference tests, then the repository's complete
database-free unit suite. Current runner from the member root:

```powershell
..\.venv\Scripts\python.exe -B tools/run_tests.py unit
```

Existing focused groups include `test_values`, `test_value_evaluator`,
`test_constant_arguments`, `test_generic_declarations`, `test_module_creation`,
`test_frontend`, `test_specialization`, `test_creation_sfinae`, `test_references`,
`test_protocols` and `test_postgresql_probe`. Add focused concepts modules as part
of implementation. Corpus compatibility checks affected by grammar changes
should use the existing explicit corpus group; live database groups are not a
prerequisite for this language feature. Record exact commands, counts and skips
at the accepted checkpoint rather than copying earlier test totals.

**Review gate C — final settled acceptance:** dual review of full declaration/
entry-path coverage, public syntax/diagnostics, shared-service ownership,
reference tracking, regression evidence, AST preservation and documentation.
Do not claim completion for a family or entry path left unsupported silently.

## Acceptance test contract: cases and expected results

The following is the planned acceptance suite, not tests already implemented or
results already obtained. A passing negative test observes the specified error
or candidate rejection; it does not mean accepting the invalid program. Record
each case as implemented/pass/fail at the final checkpoint, with its fixture,
entry paths, observed result and diagnostic origin. Do not substitute an aggregate
test count for this coverage map.

Operator clarification: this matrix is the **minimum required coverage**, not a
ceiling or an exhaustive list. Implementers and reviewers may add relevant tests
as they identify edge cases, regressions or integration risks, without additional
permission. Additions must stay within the implementation scope; they do not
replace or weaken the listed minimum cases.

### A. Values, modes and composition

| ID | Test input/scenario | Expected result |
|---|---|---|
| A1 | Construct true/false BooleanValue; attempt mutation and integer payloads | Immutable typed Boolean values; wrong payloads rejected; Boolean and Integer canonical kinds stay distinct |
| A2 | Boolean argument/default, captured forwarding, `list<Boolean>` including `[]` | Bind and preserve the same typed values through each route; incompatible elements rejected |
| A3 | Supported integer/string comparisons, `not`, `and`, `or` | Correct BooleanValue results; no implicit integer/string truthiness |
| A4 | `supports(M.enabled)` where the accessible member is constant false | True validity result, without evaluating its value |
| A5 | `evaluate(M.enabled)` for constant true and false | True and false results respectively; only true satisfies the guard |
| A6 | Well-typed runtime-only member/call under `supports` versus `evaluate` | Validity can succeed without execution; constant evaluation cannot silently succeed or reinterpret it as an existence check |
| A7 | Bound candidate parameter M lacks enabled; condition is `supports(M.enabled) and evaluate(M.enabled)` | False without evaluating the missing right operand; record candidate nonviability, not a spurious lookup diagnostic |
| A8 | True left operand of `or`; invalid/unsupported right operand | Right operand not evaluated; no effects from that operand; separately validate malformed nondependent declarations according to the accepted boundary rules |
| A9 | M is genuinely unbound, then bound to present/missing members | Condition stays pending until binding, then resolves correctly; no cached early true/false |

### B. Validity probes and error classification

| ID | Test input/scenario | Expected result |
|---|---|---|
| B1 | Accessible member, inaccessible dependent member, missing dependent member | True for the first; false/nonviability for permitted immediate dependent failures, with positioned rejection reasons |
| B2 | Module/type application with correct versus substituted invalid argument kinds/arity | Correct application supported; permitted dependent formation failure yields false; neither allocates a component |
| B3 | Same application reached through an entity alias | Same validity, identity and failure classification as the direct form |
| B4 | Named callable exists but supplied argument has wrong type | Probe checks the signature and rejects the dependent invalid call; finding the callable name alone does not pass |
| B5 | Nondependent unknown name or invalid constant operation in a needed declaration | Hard diagnostic, including when constant operands are referenced through aliases; no fallback hiding the error |
| B6 | Nested application has no viable selection during dependent argument formation | Reject enclosing candidate under the existing interface rules |
| B7 | Nested application is ambiguous, or its selected non-alias body fails | Hard diagnostic; outer `supports` cannot conceal it |
| B8 | Unsupported compiler operation, recursion/cycle or exhausted budget | Positioned hard diagnostic, never false eligibility or primary fallback |
| B9 | A rejected probe records references or starts a reusable definition result | Effects are rolled back; a subsequent candidate and ordinary resolution see no leaked references, allocations or success cache |

### C. Guard scopes and candidate selection

| ID | Test input/scenario | Expected result |
|---|---|---|
| C1 | Primary has local positive guard; specialization for zero has no local guard | Zero specialization accepted despite the primary-local false result |
| C2 | Add primary `requires all evaluate(N >= 0)`; add a matching negative specialization | Negative application rejected by the family rule; specialization cannot bypass it |
| C3 | Primary carries both local and family guards | Each is evaluated in its documented scope; no duplicated or inherited local check on specializations |
| C4 | Specialization declares `requires all` | Positioned declaration error |
| C5 | Identical patterns with positive/negative guards and an unguarded primary | Positive and negative select their own candidates; zero uses the primary |
| C6 | Identical patterns with overlapping guards, both true for one application | Ambiguity at that application; declarations not rejected merely for having identical patterns and different guards |
| C7 | More-specific pattern is false; less-specific pattern is true; reverse their guard outcomes | False candidate excluded before ordering; correct eligible winner in each case |
| C8 | Permute specialization declarations and alpha-rename deduced parameters | Same selected declaration/result or same ambiguity; no source-order tie-break |

### D. Named concepts, templates and identity

| ID | Test input/scenario | Expected result |
|---|---|---|
| D1 | Inline condition versus named concept versus alias to the concept | Same result, pending behavior and dependent/hard error boundary |
| D2 | Concept primary, exact specialization and partial `list<T>` specialization | Shared selection chooses the expected definition; parameter kinds/defaults/captures preserved |
| D3 | Selected concept specialization returns false while its primary would return true | Concept result stays false; no retry of the concept primary; outer consumer may become ineligible |
| D4 | Concept application inside another concept with captured/defaulted arguments | Correct binding and result through shared services; no new evaluator/binder |
| D5 | Direct, indirect and changing-argument recursive concept applications | Shared cycle/budget behavior; finite terminating specialization accepted; unbounded recursion diagnosed |
| D6 | Two selected instances with identical local member names but different bindings | Correct receiver-specific result and reference tracking; instances never merged by spelling |
| D7 | Equivalent literal/constant-expression arguments and repeated applications | Canonical applied identity agrees where semantics agree; provenance remains available per use |

### E. Concrete source fixtures to write first

These proposed-language fixtures should become small executable tests, with
synthetic declarations only. They pin down outcomes before broad integration.

**E1 — explicit validity versus truth:**

```garns
concept Enabled[module M] = supports(M.enabled) and evaluate(M.enabled)

module Flags {
    public alias enabled = false;
}

module NeedEnabled[module M] requires evaluate(Enabled<M>) {
}

create NeedEnabled<Flags> as rejected
```

Expected: Flags' member is supported, but the guard is false and the concrete
NeedEnabled application is rejected. Change false to true: accept. Replace
the member with a well-typed runtime-only value: support can pass, but constant
evaluation must not. Obtain that runtime variant through the existing admitted
runtime-member syntax rather than inventing a new source construct for the test.

**E2 — primary-local versus family-wide:**

```garns
module Count[value N:Integer]
    requires all evaluate(N >= 0)
    requires evaluate(N > 0)
{
}

specialize module Count[0] {
}

create Count<0> as empty
```

Expected: accepted via the zero specialization. A separate `Count<-1>` test must
fail family admission, even if an exact negative specialization is present.

**E3 — identical-pattern guards:** create a Choice family with positive and
negative guarded specializations of the same pattern. Confirm C5. In a separate
fixture change the negative guard to `evaluate(N > 10)` and apply Choice<20>:
expect ambiguity, not a preference for the numerically stronger condition.

**E4 — failure transparency:** pair a direct dependent member check with a named
concept and an alias-mediated equivalent. Repeat with an independent invalid
constant, a nested ambiguous application and a failing selected non-alias body.
Confirm B5–B8 and D1 without turning unrelated errors into false results.

### F. Breadth matrix and ownership checks

For **every** templatable kind in step zero's inventory, including concepts:

- At least one concrete true/false local guard pair and one pending-to-bound case.
- Primary/full/partial application with guards wherever the selected kind admits
  those forms; family guards and their primary-only restriction.
- Existing definition tail and runtime/value-predicate behavior preserved.
- Alias/default/capture coverage distributed across the inventory, with the same
  common services observed by instrumentation or traceable call-site tests.

Run applicable fixtures through both the Ref/Symbol and standalone candidate
routes, and through supported check/analyze entry points. Record coverage by
kind and route. A route's inability to exercise a promised family is an explicit
acceptance gap, not a silently skipped successful test.

Representative integration cases must also verify no lost method-receiver use
edges, authored predicate AST/casing/structured-name preservation, and unchanged
PostgreSQL probe output for unaffected inputs. These are compatibility checks,
not an expansion into database operations.

The suite need not take the Cartesian product of every case and kind. Use the
all-kind smoke matrix plus deep shared-service/error fixtures, and show why each
claimed kind/entry path reaches those shared owners. Complete regression remains
the last check, not a substitute for the explicit expected outcomes above.

## Review and delivery discipline

Use the review-loop skill at each gate: exact committed checkpoint, two independent
peer-blind reviewers, complete verbatim reports, one merged remediation per round,
and a maximum of two remediation rounds. File all findings/dispositions and
the final acceptance scope. Stop for a required scope/redesign decision under
the skill's rules rather than silently growing the review budget.

Checkpoint only this task's files through GWZ from the workspace root. Parallel
implementation/review artifacts and unrelated drafts must not enter its commits.
No code starts merely because this plan exists. The next action is to review the
plan and establish the accepted shared-template baseline before implementation.
