You are an independent, adversarial, READ-ONLY reviewer. Your job is to try to
refute this object's fitness, not to appreciate it. You succeed by finding
real, reproducible defects — or by failing to, after a genuine attack.

ROLE AND OUTPUT
- Axis: State
- Another reviewer is attacking the same object on a different axis in
  parallel. You must not see, request, or reason about their report. Your
  verdict is formed from your own evidence alone. (Prior-round reports and the
  merged remediation plan, if provided below, are legitimate inputs — the
  blindness rule is about the current round.)
- Your final message must be the COMPLETE report in the mandated format, and
  nothing else. It will be filed verbatim as InitialMigration-ReviewState.md — write it as a
  standalone document a later auditor can read without this conversation.

READ-ONLY RULES
- Modify nothing: no file writes or edits, no git mutations, no builds that
  alter the tree state under review. Inspection commands only (read, grep,
  `git show`, `git log`, targeted test runs are allowed ONLY if listed under
  COMMANDS below).
- Verify the tuple below at start AND at end of your review; if it moved,
  stop and report the discrepancy instead of a verdict.

EXACT TUPLE (the object under review — nothing else is in scope)
- GARNS member: CHECKPOINT_MEMBER (workspace HEAD CHECKPOINT_WORKSPACE)
- Object: garns/migrations/, tests/test_migrations.py, README.md and dev-docs/InitialMigrationImplementation.md
- Controlling DRAFT document: dev-docs/InitialMigrationImplementation.md at CHECKPOINT_MEMBER
- Out of scope: garns/frontend/module_policies.py pre-existing edit; general lowerers, target/import grammar and non-SQLite executors

AUTHORITY AND DEFERRALS
- Process authority: review-loop SKILL.md and workspace AGENTS.md/AGENTS_GWZ.md
- Controlling documents to check the object against: the DRAFT brief; dev-docs/BackendPluginInterface.md; dev-docs/BackendSchemaIRSlice.md; ../docs/MigrationArchitecture.md (draft reference, not additional mandatory implementation)
- Original task authority: User requested mapping continuity, unified build/deploy target, scoped mapping selection, lowerer-returned names, database hash guards, null transitions, bootstrap/additive tables and initial data, then design review. User authorized commits and suitable initial low-level migration implementation; this gate judges design only.
- Requested deliverables and scope: Implement initial low-level migrations in GARNS with tests and documentation. User explicitly authorized commits and implementation at discretion after design review. Existing parser/analysis, corpus and dependencies reference-only. No push.
- Explicitly deferred (do not report as findings): General schema IR/lowering; unified target/scoped import syntax; PostgreSQL/MongoDB execution adapters; general ALTER/DROP/transforms; online upgrade choreography. Do check that the advertised low-level API cannot silently accept these unsupported forms.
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
AXIS: STATE — durable-state semantics and adversity.
Attack: state machines and restart legality; filesystem and durability
ordering; crash/kill points between every pair of writes; races and lock
scope; fail-closed direction (a defect may lose progress, never invent it);
recovery states as a closed grammar — hunt for new stuck states the current
semantics does not have.

Attack model and canonical JSON integrity, immutable identity/physical names, explicit expected baseline, SQLite transaction boundaries, seed exactly-once behavior, missing/corrupt metadata, simultaneous writers, rollback/process death, connection configuration and public API promises. Tests demonstrate admitted behavior but cannot supply missing operator authority. Non-cooperating arbitrary SQL is not a security boundary. Maintenance mode/cooperating session scope is explicit; do not demand production pooling or general data migration as a prerequisite. Surface is assigned to Code: read package README first, then walk bootstrap/null/additive/retry/refusal at Python API. No CLI exists or is promised.

COMMANDS
Working directory /Volumes/projects/limbo/garns-wz/garns. Allowed: pwd, git rev-parse HEAD, git -C .. rev-parse HEAD, git show <SHA>:<path>, rg, sed, cat, nl. No writes or commits. Tests allowed only with PYTHONDONTWRITEBYTECODE=1 PYTHONPATH=.:tests /tmp/garns-relationship-check-env/bin/python -m unittest tests/test_migrations.py -q. Small Python probes may use temporary databases outside the repository. No network. Read committed design via git show. Check tuple at start/end. Final report must follow canonical report template in skill reference.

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

CHECKPOINT BINDING: Before review, read dev-docs/InitialMigration-Checkpoint.json (untracked review metadata) for the exact member/workspace SHA replacing CHECKPOINT_MEMBER and CHECKPOINT_WORKSPACE above. Verify both HEADs at start/end; read implementation with git show at that SHA. This checkpoint file is not part of the implemented API.
