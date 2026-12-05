# Safety re-review — ExpressionValues, remediation round 1

## Object, baseline and verdict

- Date: 29 October 2026
- Axis: Safety
- Repository: `D:/projects/limbo/garns-wz/garns`
- Previous baseline: `97e85142075d03c0df8ce0e3e3f6dfe5a70a8518`
- Corrected baseline: `705b340cc617d6602cf8be281ce84141de0427b1`
- Object: `dev-docs/ExpressionValues-DRAFT.md`
- HEAD matched the corrected baseline at review start and end.
- Verdict: **GO — draft design only**

## Evidence

Read `ExpressionValues-RemPlan-1.md` and the committed document change from the previous baseline. Independently traced the original Safety counterexample and its dependent-value variant through the new normative table and seven closure cases.

Inspection was read-only. No files were modified and no tests or builds were run. No peer review report was read.

## Problem, requirement provenance, and scope

The operator-authorized outcome remains the combined immutable-value, universal-specialization and all-entity-alias design. The remediation defines the missing failure boundary without changing the settled value policies, syntax or implementation scope.

This is a bounded correction to the contract identified by Safety P2-1. It introduces no dependency, infrastructure prerequisite, backend work or implementation change.

## Prior-finding closure

| Finding | Original failure | Corrected contract and verification | Status |
| --- | --- | --- | --- |
| Safety P2-1 | A dependent missing-member lookup through an alias could be interpreted as either candidate rejection or a selected-body error. Immediate contexts were unnamed. | Lines 251–285 enumerate contexts and exit boundaries. Lines 293–311 prescribe direct lookup, alias lookup, dependent evaluation, default, nondependent-definition and selected-body outcomes. | **Closed** |

The original example, `alias Project<type T> = T.Item`, now has a deterministic outcome when expanded within a candidate interface: a missing `Item` caused by substitution rejects the enclosing candidate. Alias expansion is explicitly transparent. Outside candidate-interface checking, invalid concrete expansion is hard.

The dependent-value variant is equally explicit: substitution of an integer into `V + "_x"` within a candidate interface rejects that candidate; the equivalent invalid explicit caller expression is hard.

## Changed-range analysis

The document adds one 66-line normative section at lines 251–316.

- Patterns, parameter requirements, constraints and needed interface defaults share the same dependence-based rejection rule.
- Unused defaults are not evaluated.
- Alias-specialization targets are explicitly candidate interfaces; primary-alias failure after selection has no fallback.
- Nested argument formation and nested selection have stated outcomes.
- Entering a selected non-alias body establishes a hard-error barrier that outer probes cannot suppress.
- Nondependent malformed definitions, alias cycles, unsupported compiler operations, host exceptions and resource exhaustion remain hard.
- Closure fixtures require declaration-order permutations and application across declaration kinds where the interface slot exists.

These additions resolve the original ambiguity without introducing a competing selection mechanism.

## Findings

No open P0, P1, P2 or P3 findings in this focused re-review.

## Invariant analysis

The correction preserves canonical value identity, nominal target identity, pending dependent expressions and candidate isolation. Typed context provenance prevents unwinding from reclassifying a selected-body error as SFINAE.

The seven semantic fixtures cover every closure site requested by the original Safety finding, including transparent aliases, dependent evaluation and nested-body barriers.

## Risks and next action

The fixtures specify expected behavior; they are not executed implementation evidence. Parser, evaluator and declaration-adapter acceptance must later demonstrate these outcomes and the previously stated value invariants.

Safety P2-1 is closed at the corrected tuple. The design may proceed through the owner’s remaining review and acceptance steps.
