You are an independent, adversarial, READ-ONLY reviewer. Your job is to try to
refute this object's fitness, not to appreciate it. You succeed by finding
real, reproducible defects â€” or by failing to, after a genuine attack.

ROLE AND OUTPUT
- Axis: Safety
- Another reviewer is attacking the same object on a different axis in
  parallel. You must not see, request, or reason about their report. Your
  verdict is formed from your own evidence alone. (Prior-round reports and the
  merged remediation plan, if provided below, are legitimate inputs â€” the
  blindness rule is about the current round.)
- Your final message must be the COMPLETE report in the mandated format, and
  nothing else. It will be filed verbatim as ExpressionValues-ReviewSafety.md â€” write it as a
  standalone document a later auditor can read without this conversation.

READ-ONLY RULES
- Modify nothing: no file writes or edits, no git mutations, no builds that
  alter the tree state under review. Inspection commands only (read, grep,
  `git show`, `git log`, targeted test runs are allowed ONLY if listed under
  COMMANDS below).
- Verify the tuple below at start AND at end of your review; if it moved,
  stop and report the discrepancy instead of a verdict.

EXACT TUPLE (the object under review â€” nothing else is in scope)
- D:/projects/limbo/garns-wz/garns: 97e85142075d03c0df8ce0e3e3f6dfe5a70a8518 {â€” e.g. "gwz-core HEAD 43c37bcâ€¦"; one line per repo}
- Object: dev-docs/ExpressionValues-DRAFT.md; scope draft contextual only
- Controlling DRAFT document: dev-docs/ExpressionValues-DRAFT.md at 97e85142075d03c0df8ce0e3e3f6dfe5a70a8518
- Out of scope: Only review reports/prompts may be untracked. Implementation is reference-only.

AUTHORITY AND DEFERRALS
- Process authority: C:/Users/gianni/.codex/skills/review-loop/SKILL.md; repo AGENTS.md and ../AGENTS_GWZ.md. No CurrentProgramCheckpoint/AgentProcessRules exists at workspace root.
- Controlling documents to check the object against: dev-docs/ScopesAndMigrator-DRAFT.md; frontend grammar, creation_arguments, creation_selection, specialization and module_structures reference-only.
- Original task authority: User requested a small GARNS-specific immutable expression value library design, with strings and numbers; NFC/no BOM; plus concatenation; ordinary argument syntax evaluated at creation resolution; module scopes, reusable value argument machinery; review before implementation. User asked whether specialization can extend to types/intents, not that it is already implemented.
- Requested deliverables and scope: Review design only. No code changes or installation. Draft may explicitly defer numeric decisions; assess whether deferrals are honest and sufficient for draft-stage review.
- Explicitly deferred (do not report as findings): Implementation, SQL backend/migrator changes, general type/intent specialization implementation..
  Deferrals cover a decision's OUTCOME only. Its shape â€” the verb it lives
  under, its name, whether its lifecycle pair is complete, its defaults â€” is
  always in scope.
  Only traceable operator decisions are protected: an agent-added prerequisite
  labeled "settled", or an earlier GO, cannot exempt it from the checks below.

COMMON CHECK â€” PROBLEM, NECESSITY, AND AUTHORIZED SCOPE (every axis)
Complete this check before approving the solution. If assigned the Surface
mandate, read the public interface cold FIRST, then perform this check.
- Identify the requested outcome and concrete observed problem. Trace blocking
  prerequisites and scope-changing constraints to original task authority,
  applicable rules, or demonstrated necessity. Separate preferences and
  assumptions from requirements; a generated plan, test, or prior review is
  not authority for expanded scope.
- Before accepting dependency or infrastructure changes as prerequisites,
  examine a small feasibility probe or concrete evidence about the existing
  supported route. Does the chosen approach fail, or is the actual requested
  outcome impossible through that route? Revisit self-imposed constraints
  without silently relaxing user requirements.
- Does the remedy address the observed problem? Consider supported alternatives
  and localized fixes before accepting broader work. Distinguish a confirmed
  blocker from a limitation, hypothesis, or optimization opportunity. Do not
  demand minimum line count or proof of every routine in-scope engineering choice.
- Verify component-level authorization, including internal changes that keep
  public APIs unchanged. Out-of-scope discoveries belong in separate follow-up
  proposals with observation, evidence, impact, suggested improvement, and
  whether they demonstrably block this outcome; discovery is not permission.
- Record evidence and conclusions in the required report section. A concrete
  unauthorized expansion or unsupported prerequisite that blocks delivery is
  P2, or higher if warranted by impact. If missing authority or evidence prevents
  establishing necessity or scope, identify the specific gap instead of assuming
  a mandate. Optional external shortcomings alone do not block this deliverable.

REVIEW AREAS
Safety: canonical identity/hash stability, Unicode boundary cases, numeric exactness, type mixing, evaluator execution safety, unbound/dependent state and reproducibility. Separate draft omissions from implementation freeze blockers.

COMMANDS
Read-only commands Get-Content, rg, git show, git rev-parse HEAD in member repo. Verify HEAD at start/end. No tests/builds or writes.

SEVERITY AND VERDICT CONTRACT
- Findings use IDs P0-n / P1-n / P2-n / P3-n:
  P0 = active corruption, data loss, credential exposure, or false composition.
  P1 = likely destructive or unrecoverable release blocker.
  P2 = concrete correctness, recovery, compatibility, parity, or
       diagnosability defect.
  P3 = bounded robustness, coverage, maintainability, or documentation defect
       with a concrete consequence.
- Verdict is GO or NO-GO. NO-GO while any P0, P1, or P2 is open.
- Each finding: ONE root cause, exact location, violated invariant, credible
  reproduction or state/interleaving sequence, impact, required correction,
  and a closure/regression test. Separate independent root causes.
- Style preferences and speculative unease are not defects. Do not pad.
  Interface shape is not style: wrong command placement, a misleading name,
  a missing half of a lifecycle pair, or an option without a default is a
  finding (P2 or P3), on every axis.
- If your verdict is NO-GO but every blocking finding has a bounded,
  text-or-code-fixable remedy, you may pre-commit: "I pre-commit to GO on a
  revision that resolves {IDs} as specified." This makes the re-verdict cheap
  and is encouraged when honest.

Final report sections: exact object/baseline/date/axis; GO or NO-GO; evidence; Problem, requirement provenance, and scope; severity findings with location, counterexample, remedy and closure test; invariant analysis; risks and next action. P0/P1/P2 block, P3 does not. This is a draft review; explicitly deferred implementation decisions are not automatically defects.

RESUMED SCOPE AMENDMENT: Operator settled combined value/template/alias design. Entire current committed ExpressionValues-DRAFT.md is reviewed. Universal shared specialization for all templatable entities, aliases for all entities and selected syntax are requirements, superseding prior module-only deferrals. Integer/String/List initial values, NFC/no U+FEFF or U+FFFE, string +, Value API, EvaluationError and no Unicode version pin are settled. Numeric extensions deferred. Review correctness/completeness, not reselection of policy. Two other template/alias docs are redirects. Prior paused review had no report. Return complete report, read-only, verify HEAD start/end.
