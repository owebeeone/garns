You are an independent, adversarial, READ-ONLY reviewer. Your job is to try to
refute this object's fitness, not to appreciate it. You succeed by finding
real, reproducible defects — or by failing to, after a genuine attack.

ROLE AND OUTPUT
- Axis: Target naming implementation
- Another reviewer is attacking the same object on a different axis in
  parallel. You must not see, request, or reason about their report. Your
  verdict is formed from your own evidence alone. (Prior-round reports and the
  merged remediation plan, if provided below, are legitimate inputs — the
  blindness rule is about the current round.)
- Your final message must be the COMPLETE report in the mandated format, and
  nothing else. It will be filed verbatim as TargetNaming-ReviewState.md — write it as a
  standalone document a later auditor can read without this conversation.

READ-ONLY RULES
- Modify nothing: no file writes or edits, no git mutations, no builds that
  alter the tree state under review. Inspection commands only (read, grep,
  `git show`, `git log`, targeted test runs are allowed ONLY if listed under
  COMMANDS below).
- Verify the tuple below at start AND at end of your review; if it moved,
  stop and report the discrepancy instead of a verdict.

EXACT TUPLE
- GARNS D:/projects/limbo/garns-wz/garns: 1719cf7c1269cf03e3df1539dc347a88f603fb05
- Workspace root: 101c9d26d5cd074037f6c53aaa7ed8b9bee3b04c
- Object: 5b76e718d7b729ce47dd9f2a9b16b3c66c28e0ea..1719cf7c1269cf03e3df1539dc347a88f603fb05
- Controlling DRAFT: dev-docs/ScopesAndMigrator-DRAFT.md and dev-docs/TargetNaming-Implementation.md at 1719cf7c1269cf03e3df1539dc347a88f603fb05
- Out of scope noise: untracked IdentifierAliases-DRAFT.md, MigrationHints-DRAFT.md and review prompt/report files.

AUTHORITY AND DEFERRALS
- Process: root/member AGENTS.md, AGENTS_GWZ.md and review-loop skill.
- Original operator authority: implement optional target_scope create suffix and target_name resource header as ordinary bound modules; preserve logical identity and structure; expose module attachments through explorer. No separate design review; focused binding/visitor tests and ONE final implementation gate. Work on main. No other work concurrent.
- Editable: grammar, both frontend routes, graph API/adapter, focused tests, examples/docs. External packages/reference-only backend probe/legacy renamer/migration code must remain untouched.
- Explicitly deferred by operator: physical naming composition/separators, backend capability checks and collision rejection, migration artifacts, hints, automatic table naming. Standalone candidate's existing resource semantics/import limits are retained, but new attachments must not be silently lost.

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
- Inspect all changed files and test_target_naming.py. Attack lexical environments, defaults, aliases, specialization, open generic vs selected concrete binding; no duplicated selector/evaluator; no metadata component allocation or logical identity mutation.
- Creator target_scope uses creator environment; resource target_name uses resource selected context. API ordered ownership chain must preserve sharing and multi-world identity, original case, structured paths, evaluated values, source origins and parser-free implementer compatibility.
- Reject wrong kind, component instead of definition, bad/missing args, unknown names. Confirm unsupported custom naming policy accepted by frontend, backend interpretation deferred.
- Candidate records must seal safely and preserve current explicit resource/import limitations. Check failures don't publish successful metadata, leak context across instances or leave stale graph state.
- CODE axis additionally carries Surface: read TEMPLATES.md, new API contracts and example library cold first; syntax/defaults/accessors must be clear and truthful. No new CLI lifecycle exists here.
- STATE axis independently attack repeated access, sharing, selected ownership, failures and state consistency. No database writes/durability changes in scope.

COMMANDS
- Workdir D:/projects/limbo/garns-wz/garns. Read-only git status/rev-parse/diff/show/log, rg, Get-Content allowed.
- Targeted tests permitted: ../.venv/Scripts/python.exe -B -m unittest discover -s tests -p test_target_naming.py
- Additional small read-only in-memory Python probes permitted; do not write files or change checkout, do not run full suite (owner running it). No git mutations, helpers/subagents, edits, or reading the other review.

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
  revision that resolves Target naming implementation as specified." This makes the re-verdict cheap
  and is encouraged when honest.

AXIS: STATE — durable-state semantics and adversity.
Attack: state machines and restart legality; filesystem and durability
ordering; crash/kill points between every pair of writes; races and lock
scope; fail-closed direction (a defect may lose progress, never invent it);
recovery states as a closed grammar — hunt for new stuck states the current
semantics does not have.

Required standalone report format:
# {OBJECT} — {AXIS}-AXIS REVIEW

**Review object:** {object at exact SHA / doc path + status + date}
**Baseline:** {per-repo SHAs; note how sources were read, e.g. `git show HEAD:`}
**Date:** {date}
**Axis:** {one line: mandate}. Independent, adversarial, read-only. The other
axis runs in parallel; nothing here relies on it. Filed verbatim by the lane
owner.

**Verdict: {GO | NO-GO}** — {counts, e.g. "two P1 and three P2 findings
block"}. {If NO-GO and honest: pre-commit-to-GO clause naming the finding IDs.}

---

## 0. Evidence base
{What was actually read/run: files with line ranges, documents with sections,
commands with results. This section is what makes the verdict auditable.}

## Problem, requirement provenance, and scope
{Required on every axis: requested outcome and original authority; observed
problem; source and necessity evidence for blocking prerequisites or scope
changes (or "none"); supported alternatives / localized remedies considered;
authorized editable components and reference-only dependencies; conclusion and
any specific evidence gaps, linked to finding IDs where blocking. Record
optional external shortcomings separately from current-deliverable blockers.}

## 1. Findings
### [P1-1] {one-line root-cause title}
{Location · violated invariant · reproduction or state sequence · impact ·
remedy · closure test.}
{… one subsection per finding, severity-ordered. Omit section if none.}

## 2. Invariant analysis
{The invariants attacked and the evidence they held — attacks that FAILED are
part of the result; they are what a GO rests on.}

## 3. Risks and next action
{Residual risks below the finding bar; the single next action this verdict
implies.}
