# Gate 2: authorized third local-only remediation

The operator explicitly authorized this exception on 29 October 2026:
“Yes, go ahead with the third local-only round. Fix both issues and run the
reviews and full test suite again. Keep it on main.”

Baseline source: `bd6244e70260958b2717e9abb63afe59c02839c3`.
Stopped-state report commit: `792ffd0`.

| Finding | Local correction | Closure evidence |
| --- | --- | --- |
| State P2-7 | Pass the existing lookup and causal-evidence callbacks through list validation; use the same evaluator to validate referenced elements and list formation. Keep contextual empty-list inference deferred. | Exact constant-alias/unknown-element cases in both orders and routes must be hard; genuine substituted failures still fall back; valid empty/list defaults still succeed. |
| Code P2-4 | Construct the final method Ref before registering its receiver; register and return that same object. Preserve substitution tokens and exact receiver isolation. | All four original reference regressions, the complete reference group and focused Gate 2 suite pass. |

Only evaluator/reference-adapter corrections, regression tests and review records
are in scope. No new shared service, value kind, selection algorithm, backend,
migrator, scope syntax or dependency change is authorized by this exception.
Unrelated untracked development drafts remain untouched.

Use the existing round-2 Code/State reviewers for focused re-verdicts with their
context intact; the shared public contracts and architecture are unchanged.
Each retraces its original remaining finding and changed ranges. If either
classifies a new architectural root, stop immediately under the review-loop
exception rule. No fourth remediation round is authorized.

Commit one combined checkpoint on main before review. Run the focused gate,
reference suite and the full database-free unit group; record exact results.
This round can close Gate 2 only. Final all-family/visitor/documentation Gate 3
remains a separate outstanding implementation milestone.

The correction touches only the evaluator and reference adapter plus focused
regression tests. Existing receiver-isolation tests cover Code P2-4. Added list
fixtures cover constant aliases and unknown names in both declaration orders,
including a leading context-dependent empty list; contextual empty-list controls
remain accepted. The same evaluator validates resolved children and list
compatibility; no syntax-based dependence shortcut or parallel evaluator remains.

Owner validation before checkpoint: the expanded 190-test focused/reference group
passed on the initial correction, and the revised validator passed all 51 generic
declaration/reference tests. `git diff --check` passed. The exact committed tuple
will receive independent focused reviews and the full unit run below.

## Executed outcome

Corrected source tuple: `7113596d35f5dce4667ba2a5b9834f0aa611f119`.
Both reviewers passed the exact expanded **190-test** focused/reference group.
Code independently closed P2-4 and reported GO; State independently closed P2-7
but reported NO-GO on new local P2-8, an order-sensitive early exit before a
later independent malformed list element. Reports are filed verbatim as
ReviewCode-3.md and ReviewState-3.md with the full common filename prefix.

The complete database-free unit group ran **499 tests**, with **zero failures and
one skip**, in 392.206 seconds. All four former reference regressions pass.
The new adversarial counterexample remains blocking despite these green gates.
No source correction after review and no fourth remediation were performed.
See ExpressionValues-Templates-Verdict.md for the merged stopped disposition.
