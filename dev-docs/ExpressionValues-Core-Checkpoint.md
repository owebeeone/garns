# Shared value core: first implementation gate

29 October 2026. Gate 1 draft checkpoint. Implementation is incomplete.

Object: first immutable values/evaluator, ordinary expression argument parsing,
and first adapters into both existing frontend binding routes. Existing grammar
overlap for bare references is syntactically canonicalized at argument roots;
genuine ambiguous forests still fail. No all-family specialization or alias
implementation is claimed. Full supported operator, pending-expression and list
typing integration must be checked against the accepted design, not assumed.

Observed tests: `PYTHONPATH=tests python -m unittest test_values
test_value_evaluator test_constant_arguments test_module_creation test_frontend`:
67 tests passed. Direct checks also exercised module string/integer arguments in
both reference and YIDL candidate routes. No backend/database changes.

Required consolidation: shared evaluator and values are implemented; legacy
binding/selection loops remain in place while adapters are introduced. Review
must determine whether these seams are acceptable for gate 1 or need consolidation
before expanding across declaration kinds. Do not mistake passing unit tests for
proof of shared binding/selection. The full implementation plan remains required.

Next stages after this gate: shared binding/context identity services, complete
typed/pending argument integration, general declaration specialization and all-kind
aliases. Existing limitations may not be silently declared completion. Review is
Code/State with at most two reviewers and two remediation rounds for this object.

## Remediation round 1 checkpoint

Both initial reviewers blocked expansion. One merged correction adds shared
bind_formals/accepts_kind/match_pattern/most_specific and constant type admission,
positioned list-addition rejection, expected type flow for explicit/default/nested
empty lists, and captured/preceding binding environments. The original findings
and dispositions are in the adjacent reports and RemPlan-1. The new ownership
matrix is in ExpressionValues-Integration.md. Fresh reviewers replace the initial
pair because shared interfaces and call graphs changed. Later generic declaration
adapters and full alias/context integration remain unimplemented.
