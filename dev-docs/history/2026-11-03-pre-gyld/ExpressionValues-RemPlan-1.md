# ExpressionValues remediation round 1

Reviewed baseline: 97e85142075d03c0df8ce0e3e3f6dfe5a70a8518.

Both independent axes reported the same blocking root: P2-1, undefined immediate
substitution contexts. Disposition: fix both findings in one document patch,
defining a shared context table, transparent alias substitution, nested-body
barriers and paired closure cases. No implementation changes.

Closure test for Consistency P2-1 and Safety P2-1: each original reviewer traces
the direct/alias missing-member examples and dependent value cases, plus caller
arguments, malformed nondependent definitions and selected-body failures, against
the revised normative table. Both must independently return GO on the same tuple.
This plan does not self-close either finding. Remediation round: 1 of at most 2.
