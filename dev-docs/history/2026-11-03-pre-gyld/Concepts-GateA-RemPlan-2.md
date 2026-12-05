# Concepts Gate A remediation 2

Status: second bounded remediation; findings remain open until reviewers verify.
Reviewed workspace 6d470128a1a5cdbc5f0355593db3746e90394645; member
90b97098f53a0bb3e0a738e2ee16ab7ebfb80d01. All six original findings closed in
round 1. The fresh reviewers classified new findings as local, not architectural.

| Finding | Disposition | Closure evidence |
|---|---|---|
| Code P2-4 | Preserve entity/value category in promoted validity descriptions; bare type entity remains supported but cannot supply primitive value operands | Both routes reject Integer+1, not Boolean, Text+string; bare entities and literal/runtime value controls pass |
| Code P2-5; State P2-4 | Complete parent operand admission before selecting a failure; determine homogeneous-list conflict from actual incompatible operand pairs, preferring independent evidence | Both routes and shared service reject mixed-list permutations, dependent string divided by true and dependent string combined logically with integer; genuine dependent mismatch still falls back |
| State P2-5 | Bridge only permitted candidate SubstitutionFailure into typed EvaluationError inside validity reference callback; continue independent sibling validation before final false/rejection | Missing member plus Unknown, mixed-list Unknown, or closed invalid logical sibling hard-fail in both orders; missing-member-only retains fallback |

Independent convergence: Code P2-5 and State P2-4 identify the same mixed-list
causal-classification root and share one correction. No implementer self-closure.
Add ordered/permuted/nested tests, preserve unsupported/ambiguity/body barriers,
and rerun the original first-round counterexamples alongside these new cases.

No new shared interface or architecture is needed. Continue the same round-1
replacement reviewer pair for focused verification of this settled patch. This
uses the second remediation round; do not silently extend the review budget.
Gates B/C and broad integration remain blocked pending dual GO.
