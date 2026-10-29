# Concepts design — dual review verdict

Status: **accepted at member revision
63c6a593ec402100a7772e65fa6c76c58a41e4a7 after
Concepts-ReviewConsistency.md and Concepts-ReviewSafety.md reported GO; this
accepts the Concepts-DRAFT.md design only, not an implementation.**

29 October 2026. Reviewed document blob:
`b22189104c978181b6a99fc4abb67a283b6bd985`.

## Authority and object

The operator requested a review loop on the concepts draft after selecting the
rules recorded in Concepts-ReviewBrief.md. Both prompts were generated from the
review-loop skill's canonical template, with independent Consistency/Surface and
Safety mandates. Reviewers used immutable Git objects because a separate chat
continues implementation in the same checkout; HEAD movement was explicitly
excluded from this document-only tuple.

Only the concepts document and its review records were in scope. Compiler/test
source, dependencies and the parallel implementation were reference-only.
IdentifierAliases-DRAFT.md and MigrationHints-DRAFT.md were excluded.

## Results and ledger

| Axis | Verdict | P0/P1/P2/P3 findings |
|---|---|---|
| Consistency plus Surface | GO | None |
| Safety | GO | None |

Both complete reports are filed verbatim. Each reviewer independently verified
the exact document blob at start and end and checked the controlling expression
values/shared-template contracts and the recorded original operator choices.
No peer report informed the other axis's verdict. Their convergent conclusions
support the explicit mode distinction, guard scopes, shared-template reuse and
failure-boundary requirements.

Remediation rounds used: **0 of maximum 2**. Architectural roots: 0. Local roots: 0.
No builds/tests were run because this was a normative document design review.
No implementation capability or performance claim follows from these GOs.

## Accepted direction

- Named concepts and explicit `supports(...)` / `evaluate(...)` checks.
- BooleanValue distinct from IntegerValue.
- Candidate-local `requires` and primary-only family-wide `requires all`.
- Full concept templates and full/partial specialization through shared services.
- Guarded identical patterns permitted; equally specific eligible survivors
  produce ambiguity without source-order or logical-strength ranking.
- Existing pending-state, causal substitution, selected-body and speculative
  isolation contracts remain mandatory.

## Next action and limits

Plan implementation against the settled shared-template/value baseline once
that separate work passes acceptance. Verify exact grammar/operand adapters and
cross-kind/cross-entry-point evidence during implementation review. Retain this
immutable document as the accepted design baseline; later normative changes
require a separately recorded amendment/review.

This review creates no source patch, branch, PR or push and does not alter the
stopped or resumed disposition of the separate implementation gate.
