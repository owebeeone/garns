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
  nothing else. It will be filed verbatim as ExpressionValues-Templates-ReviewState-4.md — write it as a
  standalone document a later auditor can read without this conversation.

READ-ONLY RULES
- Modify nothing: no file writes or edits, no git mutations, no builds that
  alter the tree state under review. Inspection commands only (read, grep,
  `git show`, `git log`, targeted test runs are allowed ONLY if listed under
  COMMANDS below).
- Verify the tuple below at start AND at end of your review; if it moved,
  stop and report the discrepancy instead of a verdict.

EXACT TUPLE (the object under review — nothing else is in scope)
- D:\projects\limbo\garns-wz\garns: 3e870487077614c5e7a7ccb7d1c77ab4e860d612 
- Object: Gate 2 correction cc03b94..3e870487077614c5e7a7ccb7d1c77ab4e860d612 excluding unrelated intervening Concepts docs; prior integration history retained
- Controlling DRAFT document: dev-docs/ExpressionValues-DRAFT.md and ExpressionValues-ImplementationPlan-DRAFT.md at 3e870487077614c5e7a7ccb7d1c77ab4e860d612
- Out of scope: Untracked unrelated IdentifierAliases-DRAFT.md and MigrationHints-DRAFT.md, unrelated Concepts documents, and current review prompt/report outputs only. No source changes permitted during review.

AUTHORITY AND DEFERRALS
- Process authority: review-loop SKILL.md at C:/Users/gianni/.codex/skills/review-loop/SKILL.md; root/member AGENTS.md and AGENTS_GWZ.md; explicit fourth local-only operator override below
- Controlling documents to check the object against: dev-docs/ExpressionValues-DRAFT.md, ExpressionValues-ImplementationPlan-DRAFT.md, ExpressionValues-Integration.md, ExpressionValues-Templates-Checkpoint.md, ExpressionValues-Templates-RemPlan-4.md, ExpressionValues-Core-Verdict.md
- Original task authority: Operator selected one shared implementation of value evaluation/binding/identity/substitution/SFINAE/aliases/specialization with thin per-kind adapters and staged reviews on main. Latest explicit authority: "Go ahead with a fourth local-only round. Fix the remaining list-validation bug, rerun both reviews and the full test suite, and keep it on main. Fix the validation pass coherently." This overrides prior stopped state only for this local correction and reviews. No fifth or architectural remediation authorized.
- Requested deliverables and scope: Owner editable scope: existing value evaluator, shared substitution context and both frontend adapters, typed failure evidence, tests and review docs. Deliver coherent correction, independent reviews and full database-free suite. Grammar, dependencies, backends/probes, scopes and migrator are reference-only. No branch/PR/push/stash restoration.
- Explicitly deferred (do not report as findings): Gate 3 full family inventory, visitor exposure and user-facing documentation; pre-existing candidate import/inheritance/general-body/structural-constraint limitations. Do not defer defects blocking the claimed Gate 2 shared context/alias/error semantics..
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
AXIS: STATE — binding identity, speculative state, causal classification and fail-closed errors.
Attack validation traversal completeness, every sibling order and nesting, successful independent-element mismatches, pending values, typed lookup failures, wrong/correct/absent expected list types, contextual empties, stale inner candidate tokens and body barriers. Rejected candidate trace/reference effects must roll back. Arithmetic chains must not let later substituted operands make earlier independent failure deferrable.
Fresh replacement under Step 5.5, not additional reviewer. Inherit State P2-1..P2-8 from all prior State reports. Rerun EXACT open P2-8 source in ReviewState-3.md in both declaration orders and routes, not only checked-in tests. Retrace P2-1..P2-7 historical closures and controls. Include prior-finding closure table and changed-range analysis. Classify every new root local or architectural. Read-only; no architecture implementation authorized.

COMMANDS
Working directory D:/projects/limbo/garns-wz/garns. Allowed read-only commands: Get-Content, rg, git show/status/diff/log/rev-parse. Verify HEAD equals the exact tuple at START and END and no in-scope source diff exists. No CURRENT peer report access.
Allowed focused command: $env:PYTHONPATH='tests'; ../.venv/Scripts/python.exe -B -m unittest test_generic_declarations test_values test_value_evaluator test_constant_arguments test_module_creation test_frontend test_specialization test_postgresql_probe test_creation_sfinae test_protocols test_references
Allowed individual tests and synthetic no-write in-memory parser/Resolver/collector/create_components/evaluator probes. No installs, builds, git mutation, file fixtures, corpus or live databases. Owner runs ../.venv/Scripts/python.exe -B tools/run_tests.py concurrently; no need to duplicate that run. Return COMPLETE report; owner files verbatim.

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

REQUIRED REPORT FORMAT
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

Add before section 0: Prior-finding closure table (ID, disposition claimed, ORIGINAL reproduction verified, status) and Changed-range analysis. Fresh pair replaces prior pair; no extra reviewer. Owner cannot self-close a finding. Return only COMPLETE standalone report.
