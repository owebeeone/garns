# Whole-library predicates corrective round 1

Single patch on f5d9bf1 under predicates.gyld.py. Reproduced all four failures using the installed candidate. No scope expansion or threshold change.

| Finding | Disposition | Closure test |
| --- | --- | --- |
| Code P2-1 | Reject non-value formals as runtime values. | Check open and bound type T versus Boolean value T. |
| Code P2-2 | Validate scheduled concrete requirement kinds, preserving existing validator references. | Require Text as a predicate and contrast Boolean constants. |
| State P2-1 | Observe resolved predicate parameter applications with their original sites and current depth. | Exercise R[Integer] and R[Text] intent parameters under both completeness modes. |
| State P2-2 | Follow the preserved declaration reference to the published selection before considering its carrier. | Exercise declared type uses in both orders, including nested applications. |

Rerun installed checks, resolver tests, regression suite and both independent axes before accepting.
