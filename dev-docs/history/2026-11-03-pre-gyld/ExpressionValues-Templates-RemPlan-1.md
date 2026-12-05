# Gate 2: merged remediation, round 1

Reviewed member: `fd84aae759bf22d55dee448f5a94e774b1b5a663`.
Both initial axes returned NO-GO. Their reports are filed verbatim alongside this
plan. No reviewer finding is self-closed by the owner.

| Finding | Disposition and correction | Required evidence |
| --- | --- | --- |
| Code P2-1, local | Reject mismatched Member/Module specialization kinds before candidate admission; hard diagnostic. | Alias/type, record/type, module/record and module/world cross-route failures. |
| State P2-1, local | Carry selected owner identity in captured and parameterized member keys, including qualified access and transparent aliases. | Distinct allocations differ, repeated/same-owner aliases agree. |
| State P2-2, architectural | Replace enclosing-expression permission with causal failure evidence. Evaluation identifies the actual failed operation, and transparent alias forwarding retains dependence rather than converting all nested errors into SFINAE. Body barriers still mask outer permission. | Literal-only inner failure and Bad<T> stay hard; genuine substituted mismatch stays candidate-local, both routes and source orders. |
| State P2-3, local | Reuse each route's formal-aware argument formation for needed candidate defaults. | Typed empty lists succeed; nondependent wrong types stay hard; dependent/unused defaults retain existing behavior. |
| State P2-4, local | Enter an application guard before alias specialization viability can recursively select the same application. | Direct/indirect specialized cycles emit typed errors; finite distinct applications succeed. |
| State P2-5, local | Retain candidate/application rejection evidence in the reference route and no-viable diagnostic. | Missing-member reason and separate application identities remain inspectable without speculative graph effects. |

One merged correction and regression patch will be committed before re-review.
The causal failure contract changes shared interfaces/call graphs, so fresh Code
and State reviewers will replace the initial pair under the skill's fresh-pair
rule; each inherits and retraces every original finding on its axis. They do not
add a third reviewer. The initial reports remain part of the object history.

Initial review ledger: **one architectural root, five local roots; zero remediation rounds
completed**. This is the first remediation round of at most two. A third new
architectural root on this object requires stopping for a redesign decision.
Final family inventory/visitor/docs acceptance remains Gate 3, and no backend,
scope/migrator, dependency, branch, PR or push work is introduced by remediation.

## Correction mechanics and compatibility evidence

Evaluation errors now retain dependence of the failed operation. Reference and
candidate argument bindings carry transient `substituted` candidate-token sets
outside canonical identity; the shared evaluator uses resolved-reference evidence for each failing
subtree. Literal-only failures remain independent through transparent aliases.
Expected-type dependence is separate, so a literal default checked against a
substituted type can reject a candidate while an unrelated bad inner operation
remains hard. Both paths use the same evaluator/provenance helper and permission
service. Selected non-alias bodies still establish hard barriers.
An inner selection's token cannot grant rejection permission to an outer
candidate. Genuine dependence forwarded from the outer candidate is retained as
a separate token, including through selected full/partial aliases. Tests cover
both independent and outer-dependent nested applications.

Candidate Member keys retain selected owner UUIDs as well as bound-definition
keys; qualified lookup restores that owner frame. Alias selection is guarded
before target viability can recurse, separately from post-selection expansion.
The explicit shared alias budget is 32 active applications, below Python's host
recursion limit on these call paths; growing aliases fail with typed diagnostics.

The reference route records rejection evidence per family/candidate/application,
including argument identity and source site. Rejected nested probes roll back
their trace records; a final no-viable error includes its relevant failure reasons.

A broader pre-correction unit run found four compatibility failures among 486
tests (one skip): one existing SFINAE reason assertion and three tests of supplied
nominal value-carrier entities. These are two additional local compatibility
manifestations, not architectural roots. Correction preserves typed carrier
references rather than forcing them through the new closed scalar evaluator,
and diagnoses a dependent field-as-type with the existing category reason.
The existing `test_creation_sfinae` and `test_protocols` are included in remediation
validation. No test expectation was weakened to hide these regressions.
Including these compatibility roots, the object ledger is one architectural and
seven local roots before re-review; no third architectural root has been reached.

New cross-route fixtures directly cover all six reviewer findings, including
source-order permutations, same-owner aliases, parameterized members, needed
typed empty defaults, direct/indirect/growing alias cycles and separate rejection
applications. Reviewers must retrace their original counterexamples, not accept
this implementation narrative as closure.

Owner validation before the revised checkpoint: the expanded focused gate
(`test_generic_declarations`, values/evaluator/constants, module creation,
frontend/specialization, PostgreSQL probe, creation SFINAE and protocols) passed
**163 tests**. The added selected-body-through-constraint case also passed its
targeted run. `git diff --check` passed. Full default-unit regression is still
required before final acceptance.
