# Shared templates and aliases — Gate 2 verdict

Status: **accepted at `3e870487077614c5e7a7ccb7d1c77ab4e860d612` after
ExpressionValues-Templates-ReviewCode-4.md and ReviewState-4.md reported GO;
this accepts Gate 2 shared specialization/context and alias integration only**,
29 October 2026. State P2-8 is independently closed; all historical blockers
retain their verified closure. The full database-free suite passed.
Gate 1 remains accepted at its recorded tuple; Gate 3 has not started and is not
accepted. See ExpressionValues-Templates-RemPlan-4.md for the explicit fourth
local-only operator authorization and correction scope.

## Exact review history

| Revision | Round | Code | State | Result |
| --- | --- | --- | --- | --- |
| `fd84aae759bf22d55dee448f5a94e774b1b5a663` | Initial | NO-GO | NO-GO | Six findings, including one architectural causal-classification root. |
| `915553536e2982ca800ba294e291d3d62f8abee4` | Remediation 1 | NO-GO | NO-GO | Originating counterexamples verified corrected; three new local integration omissions. |
| `bd6244e70260958b2717e9abb63afe59c02839c3` | Remediation 2 | NO-GO after evidence addendum | NO-GO | Prior counterexamples verified corrected; State P2-7 and Code P2-4 remain open. |
| `7113596d35f5dce4667ba2a5b9834f0aa611f119` | Authorized local-only remediation 3 | GO | NO-GO | State P2-7 and Code P2-4 verified closed; new local State P2-8 remains open. |
| `3e870487077614c5e7a7ccb7d1c77ab4e860d612` | Authorized local-only remediation 4 | GO | GO | State P2-8 independently closed; historical closures retained; 503-test full unit run passes with one skip. |

Complete reports are filed verbatim as ExpressionValues-Templates-ReviewCode.md,
ReviewState.md, ReviewCode-1.md, ReviewState-1.md, ReviewCode-2.md and ReviewState-2.md,
with their full common filename prefix. Prompts and merged remediation plans are
filed alongside them. Fresh replacement pairs inherited originating closure
because the corrections changed shared interfaces/call paths; no round exceeded
two reviewers and current-round peer blindness was maintained.
The same round-2 Code reviewer filed ReviewCode-2-Addendum.md after independently
reproducing the later full-unit failures. This supersedes its original GO, retained
verbatim for history; no new reviewer or axis was introduced.
The same reviewers continued the authorized third local-only round and filed
ReviewCode-3.md and ReviewState-3.md. Both independently verified closure of their
originating findings; State reported the new sibling-order counterexample below.
The fourth-round pair replaces the third-round pair because the evaluator
callback and typed lookup call path changed. Each inherited historical closure
duties. ReviewCode-4.md and ReviewState-4.md are filed verbatim, together with
their canonical-template prompts. There were exactly two reviewers, peer-blind
on the same committed tuple; neither new local nor architectural roots were found.

## Round-2 blockers — independently closed in round 3

**State P2-7, local:** the new list validator treats any reference as dependent,
without resolving whether it denotes an independent constant. A default
`[1,"x"]` is correctly hard-invalid, but `[One,"x"]` with `alias One=1` can
silently reject a specialization and select its primary. `[1,TextValue]` with a
constant string alias has the same problem. `[Unknown]` can also evade the
standalone route's unknown-name diagnostic. Both declaration orders were probed.

The required remedy is to use resolved causal evidence while validating list
formation and lookup before the expected-type mismatch is allowed to reject a
candidate. The reviewer classifies this as a local validator defect, not a new
architectural root. Its exact source and controls are in ReviewState-2.md.
ReviewState-3.md verifies closure of these originating cases on the corrected tree.

**Code P2-4, local:** method receiver tracking is registered against one Ref
object, then reference rebuilding returns a different object. The observer's
identity-keyed association is lost, omitting real method-use edges and falsely
reporting used context methods as unused. The Code reviewer reproduced all four
reference-test failures and classified them as one local root. Its exact source,
counterfactual evidence and required correction are in ReviewCode-2-Addendum.md.
ReviewCode-3.md verifies the actual corrected receiver association and all four
original regression tests on the settled tree.

## Round-3 blocker — independently closed in round 4

**State P2-8, local:** list validation stops when a dependent child fails and
does not inspect later independent malformed siblings. A needed default
`[V+"x",1+"x"]` can silently reject the candidate, while reversing the elements
produces the required hard error. Both routes and both declaration orders were
probed. The complete source, controls and correction requirements are in
ReviewState-3.md. The owner did not self-close this finding; the replacement
State reviewer independently reran its exact source, both element orders and
both declaration orders/routes on the fourth-round tuple and verified closure.

At the third-round stop, Code reported GO and State NO-GO; no fourth round was
then authorized. The operator subsequently explicitly authorized the fourth
local-only correction. Both axes now report GO. Gate 3 remains unaccepted.

## Round-2 stopped disposition and subsequent authorization

Two remediation rounds exhausted the limit then confirmed to the operator
and recorded in the implementation plan and review prompts. Gate 2 was stopped;
all-family coverage, visitor exposure, final documentation and final acceptance
remain outstanding. Passing focused tests or the superseded Code-axis GO do not
override either blocking finding.

The review-loop skill does contain an explicit exception: “A third round confined
to non-architectural corrections is permitted; any architectural root cause
found in it triggers the cap.” This exception was not taken automatically
under the agreed two-round limit. The operator subsequently chose that local-only
round, as recorded below. No redesign need is inferred solely
from local findings: the round-2 ledger was **one architectural root and twelve local
roots**, below the separate third-architectural-root stop threshold.

## Evidence and repository state

- Round-2 focused gate: 166 tests passed independently for owner and both reviewers.
- Round-3 focused gate including references: **190 tests passed** independently
  for both reviewers at the exact corrected tuple. Code explicitly reverified
  all four original reference failures and receiver-object identity.
- Preceding correction's full database-free unit run: 494 tests passed, one skip.
- Round-2 checkpoint's complete database-free unit run: **497 tests, four
  failures, one skip** in 393.608 seconds. All four failures are reference-tracking
  regressions: `test_default_callback_counts_context_slot_but_not_other_slot`,
  `test_method_without_type_parameter_still_belongs_to_its_signature_instance`,
  `test_templated_signature_reports_concrete_types_and_exact_used_instance`, and
  `test_using_one_context_method_does_not_satisfy_its_other_methods` in
  `test_references.ReferenceTests`. The existing Code reviewer independently
  reproduced all four failures in 22 reference tests and revised its verdict to
  NO-GO in the filed addendum. These failures are corrected by round 3.
- Round-3 complete database-free unit run at the corrected tuple:
  **499 tests run, zero failures, one skip**, in 392.206 seconds, using
  `../.venv/Scripts/python.exe -B tools/run_tests.py`. Passing this gate does not
  close State P2-8's new adversarial counterexample outside the checked-in suite.
- Round-4 focused gate: **194 tests passed**, owner in 62.289 seconds, Code in
  64.802 seconds and State in 65.388 seconds. Both independently retained the
  historical closures. State also ran 155 additional evaluator classification
  assertions and the original P2-8 source/order/route matrix.
- Round-4 complete default database-free unit run at
  `3e870487077614c5e7a7ccb7d1c77ab4e860d612`: **503 tests, zero failures, one
  skip**, in **358.580 seconds**, exit 0. Command from the member root:
  `../.venv/Scripts/python.exe -B tools/run_tests.py`. No live database or slow
  corpus group was selected. `git diff --check` passed.
- Source is committed on main. No branch, PR or push was created. The old copied
  IR stash was not restored. Backend naming scopes and migrator work were not
  added to this implementation.
- Unrelated untracked development drafts are preserved outside this review/commit.

The operator subsequently authorized the skill's third local-only remediation
exception for both remaining locally classified defects, reviews and full tests
on main. The two originating findings are now independently closed, but new
State P2-8 remained open at that stop. The historical merged discovery ledger is
**one architectural root and thirteen local roots**. The third-round exception
did not itself authorize a fourth round or an architectural change.

## Fourth-round authorization and accepted scope

The operator then explicitly said: “Go ahead with a fourth local-only round.
Fix the remaining list-validation bug, rerun both reviews and the full test
suite, and keep it on main. Fix the validation pass coherently.” This superseded
the stopped disposition for one local correction, not for architectural work.

The corrected shared failure path completes independent validation before a
candidate-local error escapes, checks successful independent list siblings
together, preserves contextual empties and pending values, and limits arithmetic
causality to the evaluated prefix. One existing evaluator still performs all
operations/list typing, and one shared context owns rejection permission.

Both reviewers found no new roots. State independently closed P2-8; Code
independently retained all four original closures including receiver tracking.
The historical discovery ledger remains unchanged; no blocker remains open at
Gate 2. Full-suite success supports the dual verdict, rather than replacing it.

This acceptance covers the exact source tuple above. A later documentation-only
commit records reports and acceptance without changing the reviewed production
code or tests. Everything stays local on main. No fifth remediation, branch,
PR or push is authorized. The next implementation milestone is the separately
defined Gate 3 inventory/visitor/documentation acceptance work.
