You are an independent, adversarial, READ-ONLY reviewer. Your job is to try to
refute this object's fitness, not to appreciate it. You succeed by finding
real, reproducible defects — or by failing to, after a genuine attack.

ROLE AND OUTPUT
- Axis: Consistency
AXIS: CONSISTENCY — the document against its controlling graph. Attack internal contradictions, scope provenance, reference-implementation claims versus specified interface, IR semantic completeness and satisfiable conformance tests. Include Surface: read garns/backends/README.md cold FIRST, before code or design; walk the public profile/admission API, names/defaults/lifecycle where applicable. There is no new backend CLI: do not invent a requirement for one. Then read the draft and design. Assess which unresolved choices are implementation blockers versus explicitly bounded future work.
- Another reviewer is attacking the same object on a different axis in
  parallel. You must not see, request, or reason about their report. Your
  verdict is formed from your own evidence alone. (Prior-round reports and the
  merged remediation plan, if provided below, are legitimate inputs — the
  blindness rule is about the current round.)
- Your final message must be the COMPLETE report in the mandated format, and
  nothing else. It will be filed verbatim as BackendPluginInterface-ReviewConsistency-2.md — write it as a
  standalone document a later auditor can read without this conversation.

READ-ONLY RULES
- Modify nothing: no file writes or edits, no git mutations, no builds that
  alter the tree state under review. Inspection commands only (read, grep,
  `git show`, `git log`, targeted test runs are allowed ONLY if listed under
  COMMANDS below).
- Verify the tuple below at start AND at end of your review; if it moved,
  stop and report the discrepancy instead of a verdict.

EXACT TUPLE (the object under review — nothing else is in scope)
- /Volumes/projects/limbo/garns-wz/garns: 5092d883f74c822cd1b14c27f4dc31b0ee2ee211 
- workspace /Volumes/projects/limbo/garns-wz: e3473a5f058ba3b4b4800b10950543638ae1dece
- Object: dev-docs/BackendPluginInterface.md (logical schema IR and plugin contract), draft design gate
- Controlling DRAFT document: dev-docs/BackendPluginInterface-DRAFT.md at 5092d883f74c822cd1b14c27f4dc31b0ee2ee211
- Out of scope: pre-existing garns/frontend/module_policies.py edits; reference-only backend scaffold is not implementation acceptance; no frontend repair, SQL/Mongo emission, runtime or database execution

AUTHORITY AND DEFERRALS
- Process authority: /Users/owebeeone/.claude/skills/review-loop/SKILL.md and repository AGENTS.md/../AGENTS.md/../AGENTS_GWZ.md. GWZ-specific program checkpoint documents are absent in this fresh workspace; no policy from an unrelated project applies.
- Controlling documents to check the object against: dev-docs/BackendPluginInterface-DRAFT.md; dev-docs/BackendPluginInterface.md; ../docs/LoweredLibraryInterfaces.md C1/C2 and ../docs/LoweredLibraryArchitecture.md as architectural reference, not newly mandatory implementation scope
- Original task authority: The user asked for an in-repo backends directory, shared plugin interface, version-aware unsupported-feature errors; amended scope to PostgreSQL/MongoDB/SQLite together, selectors instead of per-release matrices, GARNS test schemas and a logical database schema IR consumed by each plugin. They requested this design review with the review loop and authorized checkpoint commits without pushing. See original-authority section in the DRAFT brief.
- Requested deliverables and scope: A draft-stage design review and bounded design remediation only. Editable owner outputs: controlling design/brief, review reports and dispositions under member dev-docs. Code scaffold/fixtures/dependencies/services are reference-only. GO establishes design fitness for the next implementation increment, not full IR implementation, command emission or production certification.
- Explicitly deferred (do not report as findings): Migrations, code generation, real adapters/execution, physical type choices not yet selected, frontend intent enforcement and direct-insert reference-coverage repair. Do not require implementation of deferred outcomes as a prerequisite; the proposed interface shape and failure semantics remain reviewable..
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
- Attack the logical-schema-IR records, describe/admit/lower boundary, version selector rules and artifact versioning. Compare to C1/C2 reference architecture without treating all runtime draft goals as current implementation requirements. Verify that all three backends exercise the abstraction. Check the design claims against committed scaffold/fixture code as evidence; implementation-only defects belong in separate follow-up unless they establish a design contradiction. Include the cold Surface walkthrough and common scope check.

COMMANDS
Use read-only inspection from /Volumes/projects/limbo/garns-wz/garns: git rev-parse HEAD at start/end; git show 5092d883f74c822cd1b14c27f4dc31b0ee2ee211:<path>; read-only rg/nl/sed/cat against scoped files. For workspace baseline: git -C /Volumes/projects/limbo/garns-wz rev-parse HEAD. Do not mutate Git, create files, run builds or tests; existing 42-test evidence is bounded admission evidence only. Read ../AGENTS.md and ../AGENTS_GWZ.md. Do not read peer reports or prompts. Return the complete report in final output, with exact locations and reproducible counterexamples. No external messaging.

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

MANDATED REPORT TEMPLATE
# BackendPluginInterface — Consistency-AXIS REVIEW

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


REPLACEMENT REVIEWER — REMEDIATION ROUND 1
You replace the prior same-axis reviewer under review-loop Step 5.5 because the shared input/evidence contract changed. Exactly two reviewers cover this revision. Inherit the original findings on your axis from dev-docs/BackendPluginInterface-ReviewConsistency.md and independently rerun/retrace every original counterexample. Prior-round reports and the merged remediation plan are legitimate inputs; no current peer reports may be read. Read dev-docs/BackendPluginInterface-RemPlan.md and BackendPluginInterface-OperatorAmendment.md. User clarification: this is an iterative initial design, not a complete frozen general IR. Do not demand unimplemented future outcomes; identify concrete semantic defects if present.
The revised controlling design includes linked dev-docs/BackendSchemaIRSlice.md. Its contract examples are design oracles, not executed lowering code. Review fitness of the revised document without requiring reference-only capability scaffolding to implement the new IR. No backend or frontend code changed in remediation.
Read-only diff allowed: git diff bf4ace3d39d7de73af7c3a5eb62ccccf80942609..5092d883f74c822cd1b14c27f4dc31b0ee2ee211 -- dev-docs/BackendPluginInterface.md dev-docs/BackendPluginInterface-DRAFT.md dev-docs/BackendSchemaIRSlice.md . Verify exact tuple at start and end.
Ahead of section 0, add a Prior-finding closure table (finding ID, claimed disposition, original counterexample retraced on corrected tree, status) and Changed-range analysis. Classify any NEW ARCHITECTURAL root cause explicitly; the bounded loop's stop rule depends on reviewer classification. Final report must be complete and standalone. Do not write files or communicate externally.
