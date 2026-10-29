You are an independent, adversarial, READ-ONLY reviewer. Your job is to try to
refute this object's fitness, not to appreciate it. You succeed by finding
real, reproducible defects — or by failing to, after a genuine attack.

ROLE AND OUTPUT
- Axis: Code; Surface included
- Another reviewer is attacking the same object on a different axis in
  parallel. You must not see, request, or reason about their report. Your
  verdict is formed from your own evidence alone. (Prior-round reports and the
  merged remediation plan, if provided below, are legitimate inputs — the
  blindness rule is about the current round.)
- Your final message must be the COMPLETE report in the mandated format, and
  nothing else. It will be filed verbatim as dev-docs/Concepts-GateA-ReviewCode-3-LocalException.md — write it as a
  standalone document a later auditor can read without this conversation.

READ-ONLY RULES
- Modify nothing: no file writes or edits, no git mutations, no builds that
  alter the tree state under review. Inspection commands only (read, grep,
  `git show`, `git log`, targeted test runs are allowed ONLY if listed under
  COMMANDS below).
- Verify the tuple below at start AND at end of your review; if it moved,
  stop and report the discrepancy instead of a verdict.

EXACT TUPLE (the object under review — nothing else is in scope)
- workspace D:/projects/limbo/garns-wz at 96062b9cc6f8817fda65eaae7e50a0c53c356ef9; member D:/projects/limbo/garns-wz/garns: 31b22dbb0929850cdae342ad6c7bdce14add118d 
- Object: bf9ed9e38095b09e8f1bfe5212999525c95f14ae..31b22dbb0929850cdae342ad6c7bdce14add118d; Concepts Gate A
- Controlling DRAFT document: dev-docs/Concepts-DRAFT.md and Concepts-ImplementationPlan-DRAFT.md at 31b22dbb0929850cdae342ad6c7bdce14add118d
- Out of scope: Only authorized review docs untracked. Source edits stopped. Gates B/C not claimed complete.

AUTHORITY AND DEFERRALS
- Process authority: workspace/member AGENTS.md, AGENTS_GWZ.md and review-loop skill
- Controlling documents to check the object against: dev-docs/Concepts-DRAFT.md; Concepts-ImplementationPlan-DRAFT.md; Concepts-GateA-Checkpoint.md; Concepts-IntegrationBaseline.md; Concepts-SyntaxContract.md; ExpressionValues-DRAFT.md failure-boundary table
- Original task authority: Operator authorized concepts implementation on main with useful parallelism, shared algorithms/thin adapters, all plan phases. Selected BooleanValue, explicit supports/evaluate, candidate-local requires, primary-only requires all, full concept specialization with eligibility-only filtering, samepattern guards and use-site ambiguity. No backend or migration work.
- Requested deliverables and scope: Gate A core, syntax and first concept/module adapters in values/grammar/parser/frontend/tests/docs. External dependencies reference-only; no push/branch/dependency changes.
- Explicitly deferred (do not report as findings): Broad all-kind completion, full acceptance matrix, graph exposure and final docs belong Gates B/C. Existing standalone runtime/import limitations unchanged. Defects in implemented shared core and first adapters remain in scope..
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
AXIS CODE: architecture/interfaces/call graphs/compatibility. Surface mandate: read Concepts-SyntaxContract.md cold FIRST, inspect first-use parse/check and guard/default clarity, preserved value predicates; not a CLI lifecycle. Attack common evaluator/binder/matcher/ordering ownership, syntax ambiguity, concept/module parity, false versus support, local/family filtering/fallback and duplicate checks, genuine hard versus dependent failure, baseline compatibility. Tests must prove expected outcomes rather than any error.

COMMANDS
Read-only rg/Get-Content and git status/rev-parse/show/diff/log. Targeted tests from member via ../.venv/Scripts/python.exe -B -m unittest discover -s tests -p test_concept*.py; analogous test_boolean_values.py, test_values.py, test_value_evaluator.py, test_specialization.py, test_creation_sfinae.py, test_constant_arguments.py, test_template_acceptance.py and test_target_naming.py. In-memory Python -B stdin probes allowed, no writes/mutations. Verify both HEADs and source cleanliness start/end. Full suite is separately in progress, do not infer result.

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

MANDATED FINAL REPORT FORMAT
# Concepts Gate A — Code-AXIS REVIEW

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

REMEDIATION ROUND 1: Fresh replacement reviewer because the shared validity checker changes the reviewed call graph. You replace the prior Code reviewer; do not consult the current peer. Read filed original Concepts-GateA-ReviewCode.md and merged Concepts-GateA-RemPlan-1.md. Inherit all three original findings on your axis and rerun EACH original counterexample. Final complete report MUST include Prior-finding closure table and Changed-range analysis before section 0. Classify any new root as local or architectural. Core new expression_probe.py is static type checking only; value evaluator remains computation owner. Commands additionally allow test_expression_probe.py, test_concepts_validity.py, and in-memory original probes. Source tuple stable; no broader code work proceeds during review. No authority to fix code.


FINAL LOCAL-ONLY EXCEPTION: This overrides prior round-specific instructions. Continue same reviewer context under SKILL.md explicit third round confined to non-architectural corrections. Read RemPlan-3-LocalException.md and own round2 report. State verifies open P2-6 generic nested pending lists int/string, reversals, concrete match/mismatch, independent conflicts; Code verifies prior GO against changed helper/test range. Production change ONLY expression_probe.py; no API/adapter/architecture changes. Exact changed range4490904b6b7424eda4d452c0c4b4ab7e4267b36a..31b22dbb0929850cdae342ad6c7bdce14add118d. Required prior finding closure table and changed-range analysis. Any new architectural root triggers stop, not further implementation. Read-only source stable. Only authorized current review prompts may be untracked. No current peer report. Report complete final text, no writes during review.

