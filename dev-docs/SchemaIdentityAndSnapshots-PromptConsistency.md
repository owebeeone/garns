You are an independent, adversarial, READ-ONLY reviewer. Your job is to try to
refute this object's fitness, not to appreciate it. You succeed by finding
real, reproducible defects — or by failing to, after a genuine attack.

ROLE AND OUTPUT
- Axis: Consistency
- Another reviewer is attacking the same object on a different axis in
  parallel. You must not see, request, or reason about their report. Your
  verdict is formed from your own evidence alone. (Prior-round reports and the
  merged remediation plan, if provided below, are legitimate inputs — the
  blindness rule is about the current round.)
- Your final message must be the COMPLETE report in the mandated format, and
  nothing else. It will be filed verbatim as SchemaIdentityAndSnapshots-ReviewConsistency.md — write it as a
  standalone document a later auditor can read without this conversation.

READ-ONLY RULES
- Modify nothing: no file writes or edits, no git mutations, no builds that
  alter the tree state under review. Inspection commands only (read, grep,
  `git show`, `git log`, targeted test runs are allowed ONLY if listed under
  COMMANDS below).
- Verify the tuple below at start AND at end of your review; if it moved,
  stop and report the discrepancy instead of a verdict.

EXACT TUPLE (the object under review — nothing else is in scope)
- GARNS member: 4f0630b20a12689ac8b881ad017c6b7572ed150a (workspace HEAD 103a412c7d988a68f0f1af1deb74cbbc186ad38e)
- Object: dev-docs/SchemaIdentityAndSnapshots.md
- Controlling DRAFT document: dev-docs/SchemaIdentityAndSnapshots-DRAFT.md at 4f0630b20a12689ac8b881ad017c6b7572ed150a
- Out of scope: garns/frontend/module_policies.py pre-existing edit; runtime implementation; accepted backend contract amendments

AUTHORITY AND DEFERRALS
- Process authority: review-loop SKILL.md and workspace AGENTS.md/AGENTS_GWZ.md
- Controlling documents to check the object against: the DRAFT brief; dev-docs/BackendPluginInterface.md; dev-docs/BackendSchemaIRSlice.md; ../docs/MigrationArchitecture.md (draft reference, not additional mandatory implementation)
- Original task authority: User requested mapping continuity, unified build/deploy target, scoped mapping selection, lowerer-returned names, database hash guards, null transitions, bootstrap/additive tables and initial data, then design review. User authorized commits and suitable initial low-level migration implementation; this gate judges design only.
- Requested deliverables and scope: Review reports and bounded document remediation in GARNS dev-docs only for this gate. Compiler/backend code and dependencies reference-only.
- Explicitly deferred (do not report as findings): Executable GARNS syntax, general data transformation, full migration implementation, rolling upgrades, drivers and physical lowerers. These are not required to approve a discussion design..
  Deferrals cover a decision's OUTCOME only. Its shape — the verb it lives
  under, its name, whether its lifecycle pair is complete, its defaults — is
  always in scope.
  Only traceable operator decisions are protected: an agent-added prerequisite
  labeled "settled", or an earlier GO, cannot exempt it from the checks below.

COMMON CHECK — PROBLEM, NECESSITY, AND AUTHORIZED SCOPE (every axis)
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
AXIS: CONSISTENCY — the document against its controlling graph.
Attack: internal contradictions between sections; agreement with every
controlling contract/design it cites (verify quotes verbatim at the cited
lines); exactness of superseded-clause lists; whether its own test/evidence
sections are satisfiable as written; unstated impacts on documents it does
not cite.

Attack mapping continuity, revision versus physical fingerprints, bootstrap and additive seed recovery, coexistence of superseded sections, and necessity of every mandatory mechanism. Concrete counterexamples only; preferences are not blockers.
Surface: read design shape cold first; walk through initial install, unchanged revision, null transition, additive table and invalid old mapping. Syntax intentionally undecided; do not demand a frozen CLI. Assess consistency with existing contracts while recognizing this is a proposed revision, not an implemented amendment.

COMMANDS
Working directory /Volumes/projects/limbo/garns-wz/garns. Allowed: pwd, git rev-parse HEAD, git -C .. rev-parse HEAD, git show <SHA>:<path>, rg, sed, cat, nl. No writes, commits, tests or network. Read committed design via git show. Check tuple at start/end. Final report must follow canonical report template in skill reference.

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
