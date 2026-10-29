# GARNS concepts and template eligibility

Status: design draft for operator review, 29 October 2026. Not implemented or
accepted by an implementation review. This fork writes this document only;
the expression-values/template implementation continues independently on main.
Grammar, resolver, value library, explorer and backends are reference-only here.
All examples are synthetic and illustrate proposed syntax.

## Purpose and selected direction

Add named, reusable resolution-time conditions on template arguments, with
inline conditions for simple cases. The operator selected `concept` for a named
condition and `requires` for its application to a templated declaration or
specialization. A concept application produces a Boolean satisfaction result.
It resembles a function application, but belongs to resolution: it does not
execute a runtime function, allocate a component or invoke a database.

Concepts filter eligibility only. Existing specialization patterns determine
specificity among eligible candidates. Do not compare concept strength, infer
logical implication, use source-order fallback or adopt C++ constraint subsumption.
Two equally specific eligible candidates remain ambiguous.

Operator decision, 29 October 2026: ordinary `requires` is candidate-local,
including when written on the primary. `requires all` declares a family-wide
condition and is permitted only on the primary declaration. A primary can carry
both clauses. Every specialization remains subject to the family-wide condition
and may add its own local condition; it cannot replace or relax `requires all`.
This closes the primary-versus-family scope decision.

Operator decision, 29 October 2026: use explicit `supports(operand)` and
`evaluate(expression)` modes, rather than `has` or context-sensitive bare
requirements in a `requires { ... }` block. Add BooleanValue to the value library
for these results. The keyword names and Boolean kind are selected; the compiler
implementation is still separate from this document-only draft.

Operator decision, 29 October 2026: concepts have full template support, including
primary definitions, full and partial specializations. Use the same parameter
kinds, binding/defaults/capture/forwarding, deduction, SFINAE, ordering, ambiguity,
aliases and canonical applied-identity services as other templatable declarations.
Thin concept adapters supply the Boolean condition body and its evaluation;
there is no independent concept specialization algorithm. Existing ownership,
visibility and failure-boundary rules remain applicable.

Keep the existing shared binding, constant evaluation, canonical identity,
substitution/error classification and selection services. Do not introduce a
concept-specific binder or separate per-declaration selection algorithms.
The resolved GARNS graph and its expression ASTs remain the backend contract;
this feature introduces no copied IR or backend lowering decisions.

## Proposed declaration and application syntax

```garns
concept Positive<value N:Integer> = evaluate(N > 0)

module Buffer<value N:Integer> requires evaluate(Positive<N>) {
}

module InlineBuffer<value N:Integer> requires evaluate(N > 0) {
}
```

The two requirement scopes are explicit:

```garns
module BufferFamily<value N:Integer>
    requires all evaluate(N >= 0)
    requires evaluate(N > 0)
{
    // Primary candidate: positive counts only.
}

specialize module BufferFamily<0> {
    // Zero satisfies the family rule, despite failing the primary's local guard.
}
```

Negative arguments fail the family-wide condition regardless of available
specializations. The zero specialization does not inherit the primary's local
`N > 0` guard. Writing `requires all` on a specialization is a declaration error.
These clauses do not rank candidates. If no `requires all` is declared, no
additional family-wide condition is inferred from an ordinary `requires` clause.

A concept application uses the ordinary applied-definition spelling, including
the existing parameter kinds, defaults, captures and forwarding rules. It is
not a second function-call argument syntax. The concept body is a condition AST.

The proposed template guard follows the declaration name and template header,
before its existing definition tail. Apply that position uniformly to primary,
full and partial declaration forms. For example:

```garns
module Storage<type T> {
}

specialize<type T> module Storage<list<T>> requires supports(T.Key) {
}

alias CheckedBuffer<value N:Integer> requires evaluate(N > 0) = Buffer<N>;
```

This placement also separates template eligibility from existing value predicates:

```garns
module Types {
    public intent Bounded<value N:Integer> requires evaluate(N > 0)
        = Integer requires $ >= 0 and $ <= N
}
```

The header condition concerns the supplied template arguments at resolution.
The condition after the base type remains the existing predicate on the value
being validated. Reusing `requires` is deliberate; the CST must retain distinct
roles rather than making consumers infer the role from an unlabelled expression.
The examples must be verified against the completed template grammar before
implementation; this draft does not claim they parse today.

## Conditions and validity probes

Each atomic condition explicitly selects a mode: `supports(...)` checks validity,
and `evaluate(...)` evaluates a resolution-time expression. Combine mode-labelled
checks with ordinary `and`, `or`, `not` and parentheses. A whole eligibility
condition must produce a BooleanValue: no integer/string truthiness or implicit
coercion. Named concept applications use `evaluate(Concept<...>)` at truth-check
sites. The explicit modes apply equally inside concept definitions and in local
or family-wide guards; parentheses alone never change the mode.

```garns
concept HasKey<module M> = supports(M.Key)
concept HasTextStore<module M> = supports(M.Store<Text>)
concept Enabled<module M> = supports(M.enabled) and evaluate(M.enabled)

module Consumer<module M, value N:Integer>
    requires evaluate(HasKey<M>) and evaluate(N > 0)
{
}
```

Selected `supports(operand)` tests whether an entity reference, applied definition or expression
is semantically well-formed in the supplied binding context. Thus a probe may
check a member, a module application, an alias application or a call expression.
It resolves and type-checks the operand without executing it. A call probe
must check its argument/signature validity, not merely find a name with that spelling.
Well-formedness does not prove the called implementation's behavior.

`evaluate(expression)` uses the shared constant evaluator with the bound template
environment, including admitted constant members of applied modules. It actually
computes the expression, unlike `supports`. Evaluating a constant false Boolean
successfully produces BooleanValue(false); that makes a truth requirement false.
A runtime-only expression cannot satisfy resolution-time evaluation. Unsupported
evaluation or a failed operation is an evaluation error classified by the existing
substitution/body boundaries, not automatically a false result.

Consequently, a constant member whose value is false can pass `supports` while
failing a truth requirement using `evaluate`. A runtime-only member can also pass
resolution/type checking without being eligible for constant evaluation. Do not
define `supports` as proving that evaluation will terminate or succeed: checking
a call's signature does not execute its implementation. Neither mode executes
arbitrary runtime/host code during resolution.

Preserve the operand's syntax category: a type/module application is not an
expression to reparse from text. The parser can reuse existing syntax nodes;
resolution decides validity with the shared resolver. A missing member or invalid
dependent application inside a probe yields false under the existing immediate
substitution rules. `supports` must never become a catch-all exception handler.

Use left-to-right short-circuit evaluation. For example, a false member-existence
check can guard a later condition that uses that member. Retain dependent
conditions as pending until bindings are available; an unbound parameter is
neither false nor a silently satisfied requirement. A concrete use must discharge
all required pending checks before it is accepted.

The operator selected an immutable BooleanValue alongside IntegerValue,
StringValue and ListValue. BooleanValue has typed Boolean payload and canonical
identity distinct from integer 0/1; equality and hashing must respect that kind
distinction. Comparisons, concept satisfaction and `supports` produce BooleanValue;
logical operations consume it and reject unrelated kinds. Do not leak raw Python
bool/int equivalence into argument matching or value identity. Reuse the shared
type-admission path for Boolean parameters and homogeneous/typed-empty lists of
Boolean values. These are additions to the value contract for the concepts stage,
not a claim that the parallel initial values implementation already has them.

## Resolution and failure boundaries

1. Parse and collect concept definitions and guard ASTs without evaluating runtime
   values or changing the authored ASTs.
2. Form and validate the caller's explicit arguments with the shared binder.
3. Check the primary's `requires all`, if present, using the family bindings.
   It applies independently of which body is selected. Then deduce each matching
   candidate's bindings and substitute its local `requires` condition in the
   shared candidate-interface context. The primary's local guard is checked
   only for the primary candidate; it does not restrict its specializations.
4. Exclude candidates whose requirements are false or whose permitted dependent
   immediate substitutions fail. Preserve positioned rejection reasons.
5. Apply existing pattern ordering to eligible candidates. Enter the unique
   selected body only after eligibility is established.

No viable declaration is a diagnostic. A false requirement on an ordinary
concrete application without alternatives is also a diagnostic, not a successful
empty result. Genuine ambiguity remains a hard diagnostic.
Concept evaluation and family admission must not recurse into the selection
currently being checked; report a resolution cycle rather than assuming eligibility.

Named concept expansion is transparent while checking a candidate interface,
like transparent alias expansion. Reuse the failure boundaries accepted in
ExpressionValues-DRAFT.md: dependent immediate-substitution failures may reject
a candidate; malformed nondependent definitions, unsupported compiler operations,
recursion/budget failures and host exceptions are hard errors. Entering a selected
non-alias body remains a hard-error barrier, including when reached through a
concept probe. A concept must not hide an error merely because it eventually
produces false.

Speculative checks must not publish graph mutations, created components,
references or cache entries from rejected candidates. Shared-definition reuse
must retain captured arguments and selected-instance identity. Any memoization
is per resolution context and uses semantic binding identity, not display names
or persisted Python hash values; pending/failed checks must not become cached true.

## Identical patterns with different conditions

Operator decision, 29 October 2026: permit specializations with identical patterns
and different local conditions. Do not reject them merely because the patterns
match each other. At an application, evaluate eligibility first, then apply the
existing pattern ordering to surviving candidates. If equally specific eligible
candidates remain, report ambiguity at that application.

Do not rank conditions by inferred logical strength or use declaration order
to break ties. Positive and negative guards can distinguish identical patterns;
overlapping guards can produce an ambiguous use. This does not relax existing
rules for genuinely duplicate definitions or equivalent declarations.

## Open decisions

None of the design decisions raised during this discussion remain open. Exact
parser productions, operand-category adapters and integration details still need
implementation planning and review against the selected semantics; those checks
must not silently reopen or change the decisions above.

## Selected concept template forms

Illustrative forms use the shared declaration/specialization signature:

```garns
concept Eligible<type T> = supports(T.Key)

specialize concept Eligible<Text> = evaluate(true)

specialize<type T> concept Eligible<list<T>> = evaluate(Eligible<T>)
```

Selection of a concept definition uses ordinary pattern specificity. The selected
condition produces a BooleanValue. False is a completed result, not permission
to retry a less-specific definition of the concept. An outer candidate requiring
that concept can become ineligible, under the selected guard rules. Do not
confuse concept-definition selection with ranking the consumers of its result.
Recursive concept applications must terminate through the same cycle/budget
checks used by shared template resolution. Specialization does not make runtime
evaluation or malformed selected-body errors eligible for silent fallback.

## Bounded implementation sequence

Wait for the expression-values/shared-template implementation to settle before
editing its shared interfaces. Then:

1. Review this draft, including the concrete guard/operand grammar and the
   primary-versus-candidate rule. Record the selected decisions.
2. Add concept declarations, distinctly represented template guards and explicit
   `supports(...)` / `evaluate(...)` forms using existing argument and expression
   nodes. Preserve current
   value-level `requires` semantics and source compatibility.
3. Extend shared resolution-time condition evaluation with Boolean results,
   comparison/short-circuit operations and typed validity probes. Reuse binding,
   alias expansion, pending-state and error-context services.
4. Connect the same eligibility step to every supported templatable declaration
   and both resolver entry paths. Integrate concept primaries/full/partial
   specializations through those shared services. Keep selection ordering unchanged.
5. Run focused cross-kind tests and existing frontend regressions; review the
   settled implementation before claiming support. Update user documentation.

Acceptance evidence must include direct versus named-condition parity; true,
false and pending guards; defaults/captures; short-circuit member checks; valid
and invalid alias/module/call probes; hard selected-body errors; equally specific
survivors; declaration-order permutations; rejected-probe isolation; recursion;
positioned diagnostics; and unchanged value-predicate ASTs. Instrument shared
call sites as well as checking outcomes, in line with the consolidation requirement.
Include the two-clause example above, family rejection despite a matching
specialization, a primary-local false guard that does not exclude an eligible
specialization, and rejection of `requires all` on specialization declarations.
Verify a false constant passes `supports` and fails an evaluated truth guard;
a runtime member is not mistaken for a constant; BooleanValue is distinct from
IntegerValue(0/1); and each supported operand category retains its original AST.
Resolve the operand grammar during implementation review without reopening the
selected explicit-mode distinction.
Include primary/full/partial concept selection, defaults and captures, aliases,
ambiguity and recursion, selected false results without retry, and cross-entry
path/call-site evidence that concepts use the same shared template services.
Verify identical patterns with disjoint guards are accepted; overlapping guards
produce ambiguity at affected uses; a more specific surviving pattern can win;
and declaration-order permutations do not change the outcome.

## C++ familiarity and deliberate differences

C++ names constraints with `concept`, applies them with `requires`, and provides
requires-expressions for checking syntactic/semantic requirements. GARNS borrows
the familiar declaration/application keywords, but the selected explicit
`supports`/`evaluate` distinction and
eligibility-only behavior are GARNS choices. Do not claim full C++ concepts
compatibility or constraint-based ordering.

Unlike C++'s constrained primary non-function template, an ordinary primary
`requires` in this design is not an implicit family-wide admission condition.
Use the explicit `requires all` clause for that purpose.
Concept full and partial specialization is another deliberate GARNS extension;
C++ prohibits specializing concepts. Familiar keyword spelling does not imply
identical specialization semantics.

References: [concept definitions](https://eel.is/c++draft/temp.concept),
[constrained declarations](https://eel.is/c++draft/temp.constr.decl),
[requires expressions](https://eel.is/c++draft/expr.prim.req).

Related local contracts: ExpressionValues-DRAFT.md,
ExpressionValues-ImplementationPlan-DRAFT.md and ExpressionValues-Integration.md.
