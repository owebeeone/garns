# Concepts implementation plan: review brief

29 October 2026. Documentation-only review of
Concepts-ImplementationPlan-DRAFT.md at the exact immutable member revision
specified by the reviewer prompts. This is a new plan object, distinct from the
already accepted concepts design and the separate shared-template implementation.

## Operator authority and deliverables

The operator requested an implementation plan following concepts design review,
asked to add concrete expected-result tests to assess breadth, and clarified that
the enumerated tests are minimum coverage, with additional relevant tests allowed.
The operator then asked whether the sizeable plan should be reviewed. This loop
checks plan readiness; it does not implement concepts or reopen selected language
semantics. Editable products are this brief, the plan and its review/remediation/
verdict documents. Source, tests, external dependencies and unrelated drafts are
reference-only. No branch, PR or push.

Accepted design: Concepts-DRAFT.md at
63c6a593ec402100a7772e65fa6c76c58a41e4a7, blob
b22189104c978181b6a99fc4abb67a283b6bd985; see Concepts-Verdict.md.
Original language selections are recorded in Concepts-ReviewBrief.md. They include
explicit supports/evaluate, BooleanValue, local requires and primary-only family
requires all, full shared concept specialization, eligibility-only filtering and
same-pattern guarded alternatives with use-site ambiguity. Protect these outcomes
from preference-based relitigation, but review their implementable expression,
coverage, compatibility and scope.

## Axes

Consistency plus Surface: trace every design promise to a planned integration
point, shared owner, verification case and gate; inspect call-site matrix and
all-kind/entry-path coverage obligations. Read the plan cold before related docs.
Check scope, feasibility and sequencing against actual shared-template contracts,
without demanding a fully implemented feature for a plan GO. Challenge unnecessary
prerequisites or hidden larger rewrites with concrete evidence.

Safety: attack the expected-result matrix and sequencing for false/invalid/pending
confusion, hidden fallback, selected-body failures, speculative effects, owner
identity and compatibility. Check whether planned evidence could pass while a
specific accepted-design invariant fails. Additional relevant tests are allowed;
the listed cases are a floor, not an exhaustive ceiling.

Both axes use the shared common problem/necessity/authorization check and report
only concrete roots with locations, reproductions, impact, bounded correction and
closure evidence. Do not turn exact file naming or optional additional examples
into blocking policy, and do not demand database/backend implementation.

## Tuple and process

The repository is shared with the implementation chat. Read only immutable
git-show objects at the supplied plan revision; HEAD/working-tree movement from
that chat is out of scope. Verify the plan blob at start and end. No tests/builds,
source writes, git mutations or current-peer-report access. Reports are returned
in full for verbatim filing. No CurrentProgramCheckpoint.md or AgentProcessRules.md
exists in the checked workspace/member dev-docs; repository instructions and the
review-loop skill govern. Maximum two remediation rounds; no extra reviewer axis.
