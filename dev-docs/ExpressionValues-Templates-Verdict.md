# Shared templates and aliases — Gate 2 verdict

Status: **third local-only remediation authorized; independent review pending**,
29 October 2026. The preceding stopped tuple was
`bd6244e70260958b2717e9abb63afe59c02839c3`. This is not implementation acceptance.
Gate 1 remains accepted at its recorded tuple; Gate 3 has not started and is not
accepted. See ExpressionValues-Templates-RemPlan-3.md for the exact operator
authorization and two-defect correction scope.

## Exact review history

| Revision | Round | Code | State | Result |
| --- | --- | --- | --- | --- |
| `fd84aae759bf22d55dee448f5a94e774b1b5a663` | Initial | NO-GO | NO-GO | Six findings, including one architectural causal-classification root. |
| `915553536e2982ca800ba294e291d3d62f8abee4` | Remediation 1 | NO-GO | NO-GO | Originating counterexamples verified corrected; three new local integration omissions. |
| `bd6244e70260958b2717e9abb63afe59c02839c3` | Remediation 2 | NO-GO after evidence addendum | NO-GO | Prior counterexamples verified corrected; State P2-7 and Code P2-4 remain open. |

Complete reports are filed verbatim as ExpressionValues-Templates-ReviewCode.md,
ReviewState.md, ReviewCode-1.md, ReviewState-1.md, ReviewCode-2.md and ReviewState-2.md,
with their full common filename prefix. Prompts and merged remediation plans are
filed alongside them. Fresh replacement pairs inherited originating closure
because the corrections changed shared interfaces/call paths; no round exceeded
two reviewers and current-round peer blindness was maintained.
The same round-2 Code reviewer filed ReviewCode-2-Addendum.md after independently
reproducing the later full-unit failures. This supersedes its original GO, retained
verbatim for history; no new reviewer or axis was introduced.

## Remaining blockers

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
The owner has not self-closed this finding and has made no further source patch.

**Code P2-4, local:** method receiver tracking is registered against one Ref
object, then reference rebuilding returns a different object. The observer's
identity-keyed association is lost, omitting real method-use edges and falsely
reporting used context methods as unused. The Code reviewer reproduced all four
reference-test failures and classified them as one local root. Its exact source,
counterfactual evidence and required correction are in ReviewCode-2-Addendum.md.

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
from local findings: the merged ledger is **one architectural root and twelve local
roots**, below the separate third-architectural-root stop threshold.

## Evidence and repository state

- Focused gate: 166 tests passed independently for owner and both final reviewers.
- Preceding correction's full database-free unit run: 494 tests passed, one skip.
- Current checkpoint's complete database-free unit run: **497 tests, four
  failures, one skip** in 393.608 seconds. All four failures are reference-tracking
  regressions: `test_default_callback_counts_context_slot_but_not_other_slot`,
  `test_method_without_type_parameter_still_belongs_to_its_signature_instance`,
  `test_templated_signature_reports_concrete_types_and_exact_used_instance`, and
  `test_using_one_context_method_does_not_satisfy_its_other_methods` in
  `test_references.ReferenceTests`. The existing Code reviewer independently
  reproduced all four failures in 22 reference tests and revised its verdict to
  NO-GO in the filed addendum. No source patch has been made.
- Source is committed on main. No branch, PR or push was created. The old copied
  IR stash was not restored. Backend naming scopes and migrator work were not
  added to this implementation.
- Untracked Concepts-DRAFT.md, IdentifierAliases-DRAFT.md and MigrationHints-DRAFT.md
  are unrelated work and are preserved outside this review/commit.

The operator subsequently authorized the skill's third local-only remediation
exception for both remaining locally classified defects, reviews and full tests
on main. Independent closure is pending. There is no authorization for a fourth
round or an architectural change in this exception.
