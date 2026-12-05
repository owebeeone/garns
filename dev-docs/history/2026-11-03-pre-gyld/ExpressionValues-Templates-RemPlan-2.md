# Gate 2: merged remediation, round 2

Reviewed member: `915553536e2982ca800ba294e291d3d62f8abee4`.
The replacement reviewers independently closed all originating findings, but
returned NO-GO on three new local adapter omissions. Their complete reports are
filed verbatim. This is the second and final permitted remediation round.

| Finding | Correction | Closure evidence required |
| --- | --- | --- |
| Code P2-2 | Preserve candidate-token evidence across successful lookup/member/alias reference rebuilding. | Exact T.Inner.Missing example, alias chains and source-order permutations; literal prefixes/body errors still hard. |
| Code P2-3 | Publish general alias targets with their own entity kind, separately from schema type validation. | Nested module/profile/recipe aliases preserve applied bindings/identity without allocation; non-type schema fields/type aliases rejected. |
| State P2-6 | Preserve substituted expected-type evidence in early list checks and inferred element expectations. | Needed []/[1] defaults against substituted Integer reject candidates; list substitutions succeed; independent mismatches remain hard. |

Audit equivalent reference rebuilding and expectation-driven evaluator exits
within these paths. Keep each existing shared owner and the candidate-token
contract; no interface redesign or additional algorithm is required.

Ledger: **one architectural root and ten local roots**, counting the two
compatibility roots recorded in round 1. No new architectural root was reported.
There is no third remediation round. The same replacement Code/State reviewers
will be replaced by a fresh pair because the correction adds the shared
`InstantiationContext.resolved_aliases` publication surface and its call path.
The fresh reviewers inherit closure of every finding on their axis, with peer
blindness retained. Any remaining blocking finding after that review is
reported as a stopped gate rather than followed by another patch loop.

No scope/migrator/backend or dependency work is added. The final all-kind,
visitor, documentation and regression acceptance gate remains outstanding.

## Implementation and validation evidence

Successful lexical/member/base/type reference rebuilding retains candidate tokens,
and transparent aliases include receiver evidence after successful expansion.
The body barrier remains active while selected body errors are classified.

General aliases publish to `resolved_aliases`, preserving target kind, applied
arguments and identity. The schema type map continues to require types. Alias
publication skips marking its own root as a use and resolves the actual target's
dependencies. Type/field declarations still reject a module or callable target;
the reference checker now diagnoses those concrete non-type schema targets too.

Early list-shape failures retain expected-type tokens. When element types are
inferred, their causal evidence is carried to later element expectations.
Independent malformed constant subtrees cannot be hidden by an earlier dependent
list-shape mismatch; the existing shared evaluator checks reference-free subtrees,
deferring only empty-list inference that requires context.

The exact original and added chained/order/list/alias fixtures pass in both routes.
The focused group passed **166 tests** and `git diff --check` passed. A full unit
run of the preceding correction passed **494 tests, one skip**; the full unit run
must be repeated at this corrected checkpoint before final acceptance. Reviewers
must establish closure independently; these owner statements are not verdicts.
