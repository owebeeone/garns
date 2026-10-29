# Core remediation round 1

Baseline acac1b5734fd3d58f0ae4829bc81badb70a82f1f. One merged patch; no expansion
of supported declaration families or backend changes. Findings are not self-closed.

| Finding | Disposition | Closure evidence |
| --- | --- | --- |
| Code P2-1 | Introduce template_core shared binding scheduling, kind admission, recursive pattern capture and maximal-specific ordering; adapt both routes | Inspect call sites, instrument shared owners, default/forwarding/wrong-kind/selection regression tests |
| Code P2-2 / State P2-1 | Dispatch supported scalar addition explicitly; lists fail with EvaluationError | Positioned direct-evaluator and both-adapter list-addition tests |
| State P2-2 | Retain expression/formal correspondence, resolve expected type before evaluating explicit/default list values | Both routes accept typed empty/nested lists and reject mixed/untyped values |
| State P2-3 | Pass accumulated bindings/enclosing captures through value constraint checking | Both routes test dependent T/list<T>, defaults and wrong kinds |

84 focused tests pass on the working correction. Reviewers must verify the
original counterexamples and whether the new common owners meet Gate 1.
Because shared interfaces/call graphs changed, fresh Code/State reviewers replace
the original pair for the next numbered review. They inherit all findings and
perform originating closure checks; this is not an added third axis.
