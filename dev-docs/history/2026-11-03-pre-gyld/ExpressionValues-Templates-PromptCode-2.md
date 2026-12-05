You are an independent, adversarial, READ-ONLY reviewer. Your job is to try to
refute this object's fitness, not to appreciate it. You succeed by finding
real, reproducible defects — or by failing to, after a genuine attack.

ROLE AND OUTPUT
- Axis: Code
- Another reviewer is attacking the same object on a different axis in
  parallel. You must not see, request, or reason about their report. Your
  verdict is formed from your own evidence alone. (Prior-round reports and the
  merged remediation plan, if provided below, are legitimate inputs — the
  blindness rule is about the current round.)
- Your final message must be the COMPLETE report in the mandated format, and
  nothing else. It will be filed verbatim as ExpressionValues-Templates-ReviewCode-2.md — write it as a
  standalone document a later auditor can read without this conversation.

READ-ONLY RULES
- Modify nothing: no file writes or edits, no git mutations, no builds that
  alter the tree state under review. Inspection commands only (read, grep,
  `git show`, `git log`, targeted test runs are allowed ONLY if listed under
  COMMANDS below).
- Verify the tuple below at start AND at end of your review; if it moved,
  stop and report the discrepancy instead of a verdict.

EXACT TUPLE (the object under review — nothing else is in scope)
- D:\projects\limbo\garns-wz\garns: bd6244e70260958b2717e9abb63afe59c02839c3 
- Object: Gate 2 integration checkpoint; diff HEAD^..HEAD and dev-docs/ExpressionValues-Templates-Checkpoint.md
- Controlling DRAFT document: dev-docs/ExpressionValues-DRAFT.md and ExpressionValues-ImplementationPlan-DRAFT.md at bd6244e70260958b2717e9abb63afe59c02839c3
- Out of scope: Untracked review prompts/reports only. Final all-kind coverage and broader candidate import/inheritance/body semantics are not claimed complete at this staged gate; see checkpoint.

AUTHORITY AND DEFERRALS
- Process authority: review-loop SKILL.md; root/member AGENTS.md and AGENTS_GWZ.md
- Controlling documents to check the object against: dev-docs/ExpressionValues-DRAFT.md, ExpressionValues-ImplementationPlan-DRAFT.md, ExpressionValues-Integration.md, ExpressionValues-Templates-Checkpoint.md, ExpressionValues-Core-Verdict.md
- Original task authority: Operator authorized full implementation on main, one common implementation for binding/evaluation/canonical identity/substitution/SFINAE/alias expansion/selection across templatable kinds, with mandatory staged Code/State reviews. Design selected and accepted at 705b340cc617d6602cf8be281ce84141de0427b1. No branches/PRs. This is Gate 2; final acceptance is later.
- Requested deliverables and scope: Review the shared specialization/context and alias integration. Only owner edits frontend/values/grammar/tests/docs. Dependencies, migrator, naming scopes and PostgreSQL architecture are reference-only.
- Explicitly deferred (do not report as findings): Final all-family inventory, visitor exposure, full regression groups and user documentation are Gate 3. Pre-existing candidate import/inheritance/general expression-body/structural-constraint limitations are not claimed fixed. Do not defer actual defects introduced by this stage or defects that prevent its claimed context/alias semantics..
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
AXIS: CODE — architecture, interfaces, call graphs, compatibility. Read public value/template interfaces cold first and report Surface findings. Attack shared algorithm ownership, declaration adapters, lexical/caller argument scopes, public API shape, parsing compatibility and all-entity alias identity. Trace every accepted immediate-substitution table and seven closure cases, direct/alias parity, defaults, pending expression discharge, nested selection, hard selected-body barriers and alias recursion. Inspect actual call sites, not just passing assertions. Counterexamples may be small in-memory programs. Distinguish architectural versus local roots for the remediation cap.

COMMANDS
From D:/projects/limbo/garns-wz/garns: read-only Get-Content/rg/git show/log/diff/rev-parse; PYTHONPATH=tests ../.venv/Scripts/python.exe -B -m unittest test_generic_declarations test_values test_value_evaluator test_constant_arguments test_module_creation test_frontend test_specialization test_postgresql_probe test_creation_sfinae test_protocols. Also small no-write in-memory Python probes calling parser/Resolver/collect_modules/create_components are permitted. No installations, writes, git mutations or backend/database operations. Verify HEAD start/end.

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

Use this complete report format, filling its fields:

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

Classify every new root as architectural or local. No current peer report access. Return complete report; owner files it verbatim.


REMEDIATION ROUND 2 — FINAL PERMITTED ROUND, FRESH REPLACEMENT PAIR
You replace the round-1 Code reviewer because general alias target publication adds a shared context surface/call path. You are one of two, not an additional axis. Read dev-docs/ExpressionValues-Templates-RemPlan-1.md and ExpressionValues-Templates-RemPlan-2.md; original and round-1 ReviewCode reports are legitimate history. Correction range for this round is 915553536e2982ca800ba294e291d3d62f8abee4..bd6244e70260958b2717e9abb63afe59c02839c3. Full Gate 2 original tuple was fd84aae759bf22d55dee448f5a94e774b1b5a663. Required closure table covers every prior finding on your axis, independently rerunning/retracing original counterexamples. Include changed-range analysis and explicit new-root classification. Current peer report forbidden.
Code inherits P2-1 (previously closed), P2-2 chained reference dependence, and P2-3 general alias publication. State inherits P2-1 through P2-5 (previously closed), plus P2-6 list expected-type evidence. Gate 2 ledger: one architectural root and ten local roots. This is second/final remediation; any remaining P0/P1/P2 stops this gate, no third remediation. Final Gate 3 family inventory/visitor/docs remains separate and not claimed complete. Focused command now includes creation_sfinae and protocols (166 tests). Small no-write in-memory adversarial probes permitted. Untracked Concepts-DRAFT.md, IdentifierAliases-DRAFT.md and MigrationHints-DRAFT.md are unrelated user/other-chat work, out of scope; do not modify or rely on them. Return COMPLETE standalone report; owner files verbatim.
