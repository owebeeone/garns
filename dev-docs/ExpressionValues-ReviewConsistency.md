# ExpressionValues Consistency Review

- **Object:** `D:/projects/limbo/garns-wz/garns/dev-docs/ExpressionValues-DRAFT.md`
- **Baseline:** `97e85142075d03c0df8ce0e3e3f6dfe5a70a8518`
- **Date:** 29 October 2026
- **Axis:** Consistency
- **Verdict:** **NO-GO**

## Evidence

Verified the member HEAD at review start and end; both matched the baseline above. Read the expanded committed draft, generated Consistency prompt, scope-naming context, repository instructions and review-loop skill. Inspected the reference-only grammar, argument representation, binding, candidate selection, probe isolation and module structures.

No files were modified. No builds or tests were run. No current report from another reviewer was consulted. The interrupted earlier attempt produced no report and supplies no verdict for this revision.

## Problem, requirement provenance, and scope

The requested outcome is a shared immutable value and template contract: StringValue, IntegerValue, ListValue, universal specialization and aliases for all entity kinds. The resumed operator amendment explicitly authorizes this broader design and its selected syntax. Numeric extensions and implementation remain deferred.

Existing `TemplateArgument` keys, binding environments, candidate probes and selection code provide concrete reusable infrastructure. The draft appropriately proposes extending that route without requiring a new evaluator stack, dependency or backend redesign. Existing implementation limitations do not themselves block this design review.

The value surface is understandable when read cold: constructors, immutable properties, supported operators, canonical identity and errors have identifiable responsibilities. The principal completeness gap is the definition of the shared substitution boundary.

## Findings

### P2-1 — Immediate substitution contexts are required but never enumerated

**Location:** `ExpressionValues-DRAFT.md:135–145`, `237–249`, `300–303`, and `346–348`.

**Violated invariant:** The selected universal mechanism must give the same observable candidate-rejection versus hard-error behavior across declaration kinds and alias expansion. Its immediate substitution contexts must therefore be defined, rather than referred to as “shared,” “explicitly specified,” or “agreed.”

The document states the consequences of being inside such a context but does not identify its membership. In particular, it does not settle whether substituting an alias target during candidate deduction remains immediate substitution or enters a definition body.

**Counterexample:**

1. Define a parameterized alias whose target accesses a dependent member, such as `alias Extract<type T> = T.Missing`.
2. Use that alias in a specialization candidate’s dependent pattern or constraint.
3. Supply a type without `Missing`, while another candidate or the primary remains viable.
4. Expanding the alias fails.

One implementation can treat this as substitution of the candidate’s dependent contract, reject the candidate and select the fallback. Another can treat entering the alias target as entering a definition body and issue a hard diagnostic. Both fit the draft’s present wording.

This is a concrete integration boundary in the reference implementation: `creation_selection.py:179` explicitly enters substitution, while `creation_probe.py:47` suspends substitution on entry to a definition body; ordinary alias resolution uses that barrier in `creation_binding.py`. Merely requiring reuse does not determine how parameterized aliases cross it.

**Impact:** The same application can either compile through fallback or fail, depending on how each declaration adapter interprets alias expansion and candidate contexts. The focused acceptance tests cannot establish parity without an expected outcome.

**Required correction:** Add a normative list or table identifying the immediate contexts and their exit boundaries. Cover candidate patterns, constraints, defaults evaluated during candidate substitution, alias targets encountered there, nested template applications, caller-supplied arguments, and selected definition bodies. Specify the outcome of the alias counterexample and distinguish failures in the substituted expression from failures inside a separately instantiated definition.

**Closure test:** Provide paired examples with explicit expected outcomes for direct dependent member failure and the same failure through a parameterized alias. Include a viable fallback, a nondependent malformed alias and a selected-body failure. State that equivalent cases across templatable kinds share the result.

## Invariant analysis

The remaining reviewed contracts are coherent at this draft stage:

- String normalization, prohibited characters, scalar validation and renormalizing concatenation agree with canonical equality.
- Exact integers reject Boolean payloads; unsupported numeric kinds remain honestly deferred.
- Lists include resolved element-type identity, ordered recursive values and typed empty-list behavior.
- Primitive identity remains separate from nominal declaration and selected-owner identity.
- Aliases preserve target identity and do not allocate storage.
- Selection requires uniqueness and candidate isolation rather than declaration-order fallback.
- Ordinary expression parsing and restricted constant evaluation are distinguished; the existing `+`/`++` discrepancy is explicitly acknowledged.

## Risks and next action

Define the substitution-context boundary in the combined draft, then obtain a focused re-verdict. Implementation and broader frontend changes remain outside this review.

I pre-commit to GO on a revision that resolves **P2-1** as specified, provided it introduces no additional contract changes.
