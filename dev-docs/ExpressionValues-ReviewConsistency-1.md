# ExpressionValues Consistency Re-review — Round 1

- **Object:** `D:/projects/limbo/garns-wz/garns/dev-docs/ExpressionValues-DRAFT.md`
- **Previous baseline:** `97e85142075d03c0df8ce0e3e3f6dfe5a70a8518`
- **Reviewed baseline:** `705b340cc617d6602cf8be281ce84141de0427b1`
- **Date:** 29 October 2026
- **Axis:** Consistency
- **Verdict:** **GO**

## Evidence

Verified member HEAD at review start and end; both matched the reviewed baseline. Read `ExpressionValues-RemPlan-1.md` and the draft’s complete remediation diff. Independently traced the original counterexample and all seven added semantic closure cases.

No files were modified, no tests or builds were run, and no current peer report was consulted.

## Problem, requirement provenance, and scope

The operator-authorized outcome remains the combined immutable value, universal specialization and all-entity alias design. This remediation supplies the missing failure-context contract without changing the selected feature scope, syntax, dependencies or implementation.

The existing binder’s separate substitution and definition-body contexts remain useful implementation evidence. The corrected design now explicitly specifies where transparent parameterized alias expansion must differ from an ordinary non-alias body barrier.

## Prior-finding closure

| Finding | Original defect | Verification | Disposition |
| --- | --- | --- | --- |
| P2-1 | Immediate substitution contexts were referenced but not enumerated, leaving dependent alias failure ambiguous | The normative table at lines 251–284 defines each requested site and exit boundary. Closure cases 1–2 explicitly equate direct `T.Missing` with `Extract<T>` expanding to `T.Missing`. | **Closed** |

For the original counterexample, expanding `Extract<T>` within a candidate pattern or constraint now unambiguously rejects only that candidate when `T.Missing` fails dependently. A unique viable alternative is selected. Alias expansion itself does not create a body barrier.

## Changed-range analysis

The added contract covers every requested site:

- Invalid concrete caller arguments are hard errors; genuinely unbound expressions remain pending.
- Candidate patterns, kind/type requirements, constraints and needed defaults participate in dependent substitution.
- Alias targets remain transparent within those contexts.
- Nested argument formation and nested selection have explicit outcomes; nested ambiguity is hard.
- Entering a selected non-alias body creates a hard-error barrier that survives unwinding.
- Ordinary alias application outside candidate checking has no enclosing candidate fallback.
- Alias-specialization targets receive an explicit interface rule; primary alias failure after selection is hard.
- Nondependent errors, alias cycles, unsupported compiler operations and unexpected implementation failures cannot trigger fallback.

The seven semantic fixtures cover the original direct/alias pair, dependent value operands, defaults, nondependent alias errors, nested applications and selected-body failures. They require declaration-order permutations and application across declaration kinds where the relevant interface exists.

## Findings

No open P0, P1, P2 or P3 findings in this focused re-review.

## Invariant analysis

The correction preserves shared selection, canonical identity, nominal identity and candidate isolation. It resolves the ambiguity without adding a separate alias-selection mechanism. Earlier references to “shared” or “agreed” immediate contexts now have a concrete normative definition.

## Risks and next action

This GO accepts the corrected design document only. The closure cases are specified semantic fixtures, not executed implementation tests. Implementation acceptance must demonstrate those outcomes, including provenance-preserving hard-error barriers and consistent behavior across declaration adapters.
