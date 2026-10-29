# Gate 2: authorized fourth local-only remediation

The operator explicitly authorized this exception on 29 October 2026:
“Go ahead with a fourth local-only round. Fix the remaining list-validation bug,
rerun both reviews and the full test suite, and keep it on main. Fix the
validation pass coherently.”

Source baseline: `7113596d35f5dce4667ba2a5b9834f0aa611f119`.
Prior report checkpoint: `cc03b94`.

| Finding | Disposition and local correction | Required closure evidence |
| --- | --- | --- |
| State P2-8 | Correct the shared validation traversal. Retain candidate-local failures until independent siblings have been checked, including compatibility among successful independent list elements. | The exact `[V+"x",1+"x"]` counterexample and reverse order must be hard in both declaration orders and frontend routes. Nested lists, references, pending values, contextual empties, unsupported operations and inactive candidate tokens must preserve their classifications. Genuine dependent-only failures must still reject candidates. |

Deliverables are the coherent correction, regression coverage, two independent
review reports, merged verdict and full database-free suite evidence. Editable
components are the existing value evaluator, shared substitution context and its
two frontend adapters, typed failure evidence, tests and development records.
Dependencies, grammar, backend/probe implementations, scopes and migrators remain
reference-only. Unrelated untracked drafts and the old IR stash remain untouched.

The ordinary evaluator remains the sole implementation of operations and list
typing. Its failure path invokes one post-order validation traversal before
returning a deferrable error, irrespective of whether the list had a wrong,
correct or absent expected type. Successful independent siblings are validated
together before substituted siblings, so an inferred dependent element type
cannot mask an independent mismatch. Contextual empty lists remain deferred.
Arithmetic failure evidence covers only the operands evaluated up to the failed
operation, so a later substituted operand cannot retroactively make an earlier
independent failure deferrable when the validation pass revisits a subtree.

The shared substitution context owns the rejection predicate. The evaluator
queries it rather than interpreting token sets as booleans. Both adapters wrap
only an explicit typed candidate lookup failure for traversal, preserving its
scoped causal evidence and original exception. Hard diagnostics and unexpected
host exceptions are never converted into candidate nonviability. No alternate
evaluator, selector or candidate permission owner is introduced.

Because the evaluator callback and typed lookup call path change, a fresh Code
and State pair replaces the preceding pair under review-loop Step 5.5. There
will be at most two reviewers, peer-blind on one exact committed tuple. They
inherit historical closure duties; State must rerun the original open P2-8.
Code checks shared ownership, API/default compatibility and reference regression;
State checks traversal completeness, candidate-token scope, body barriers,
pending values and speculative isolation. Both independently assess problem,
necessity and authorized scope. Reports will be filed verbatim.

Run the expanded focused/reference suite before checkpoint, then the complete
default database-free unit group and both reviews on the committed source. Keep
everything local on main; no push, PR, branch or fifth remediation is authorized.
Acceptance of Gate 2 does not constitute Gate 3 or whole-project acceptance.

Owner pre-checkpoint focused gate: **194 tests passed** in 62.289 seconds,
including all reference tests and the new validation regressions. `git diff
--check` passed. The full suite and independent reviews remain pending.

## Executed outcome

Source tuple: `3e870487077614c5e7a7ccb7d1c77ab4e860d612`. Fresh replacement
Code and State reviewers both reported **GO**, with no new roots. State reran
the original P2-8 source in all required orders/routes and independently closed
it. Both retained historical closures and independently passed the expanded
194-test focused group. Reports are filed verbatim as ReviewCode-4.md and
ReviewState-4.md with the full common filename prefix.

The complete default database-free suite ran **503 tests**, with **zero failures
and one skip**, in **358.580 seconds**, exit 0. `git diff --check` passed.
The owner merged GO/GO and accepted Gate 2 only; Gate 3 remains outstanding.
No source correction after review, fifth round, branch, PR or push occurred.
