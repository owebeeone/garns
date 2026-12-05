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
  nothing else. It will be filed verbatim as ExpressionValues-Acceptance-ReviewCode-1.md — write it as a
  standalone document a later auditor can read without this conversation.

READ-ONLY RULES
- Modify nothing: no file writes or edits, no git mutations, no builds that
  alter the tree state under review. Inspection commands only (read, grep,
  `git show`, `git log`, targeted test runs are allowed ONLY if listed under
  COMMANDS below).
- Verify the tuple below at start AND at end of your review; if it moved,
  stop and report the discrepancy instead of a verdict.

EXACT TUPLE (the object under review — nothing else is in scope)
- D:\projects\limbo\garns-wz\garns: 0e2bdeb1b82407ecfbbed12c66fd544855777e46 
- Object: Final Gate 3 values/templates/aliases implementation. Inspect 23c21d5..0e2bdeb1b82407ecfbbed12c66fd544855777e46 plus the aggregate feature and accepted Gate 1/2 history, not merely this last delta.
- Controlling DRAFT document: dev-docs/ExpressionValues-DRAFT.md, ExpressionValues-ImplementationPlan-DRAFT.md, ExpressionValues-Acceptance-Checkpoint.md at 0e2bdeb1b82407ecfbbed12c66fd544855777e46
- Out of scope: Untracked unrelated IdentifierAliases-DRAFT.md and MigrationHints-DRAFT.md, unrelated Concepts documents and current review prompts/reports only. No in-scope source edits during review.

AUTHORITY AND DEFERRALS
- Process authority: C:/Users/gianni/.codex/skills/review-loop/SKILL.md and its canonical template; workspace/member AGENTS.md and AGENTS_GWZ.md. This is the mandatory final dual gate, not an extra pre-gate review.
- Controlling documents to check the object against: dev-docs/ExpressionValues-DRAFT.md (accepted design), ExpressionValues-Verdict.md, ExpressionValues-ImplementationPlan-DRAFT.md, ExpressionValues-Integration.md, ExpressionValues-Acceptance-Checkpoint.md, ExpressionValues-Core-Verdict.md, ExpressionValues-Templates-Verdict.md; public TEMPLATES.md, README.md and FRONTEND_STRUCTURE.md
- Original task authority: Operator selected immutable string/exact-integer/list values, ordinary evaluated value arguments, aliases of all entity kinds, one full/partial deduction/substitution/SFINAE/ordering mechanism across all templatable kinds, thin adapters only, and three staged implementation gates on main. After Gate 2 GO/GO, operator directed proceeding into Gate 3 ("What are you waiting for"), with "No other reviews, just the gate". Gate 2 was accepted and pushed; Gate 3 is not accepted. A voice frontend prematurely claimed Gate 3 success; that was corrected and is NOT evidence or authority.
- Requested deliverables and scope: Final declaration inventory and entry-point parity, visitor exposure of values/aliases, regression and documentation acceptance. Owner scope is existing values/frontend template/alias integration, resolved graph API/adapter, synthetic tests and docs. Backends/probes, scopes/migrator, dependencies and old IR stash are reference-only. Stay on main. Reviewers are read-only.
- Explicitly deferred (do not report as findings): Standalone candidate import loading, general inheritance, arbitrary runtime bodies/structural resource semantics remain explicitly unsupported, not certified by template selection. New value kinds, backend/migrator/scopes and graph-wide mutation sealing are outside this work. Do not defer actual regressions or failures of the selected language/binding/identity/visitor contract..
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
AXIS: CODE — architecture, interfaces, call graphs and compatibility reality. Surface mandate included.
Read TEMPLATES.md and resolved_graph/api.py FIRST and cold, before implementation/plan. Check their names/defaults/failure behavior and a practical first-day source-to-visitor walkthrough. Verify actual owning call sites, not output equivalence alone: shared binding/evaluation/identity/substitution/error/alias/selection services, thin per-kind adapters, every grammar-templatable family in both representations, direct check/analyze and graph API limits.
Attack new formal-aware pattern formation/replay and canonical non-deduced value ordering, constant/argument/alias visitor views, formal symbol indexing, path/case/AST/nominal identity, compatibility of parser-free ABC implementations, publication and scope discipline. Inspect aggregate accepted implementation, including numeric/string/list API, unsupported operations and all-entity aliases. Necessity/scope common check mandatory.
Fresh Gate 3 reviewer; inherit Code P2-1..P2-4 closures and Gate 1 root history from filed reports. Retrace original counterexamples and four reference regressions. Include historical closure table, changed-range analysis, complete family/entry-point assessment, Surface section and exact evidence. Classify every new root local or architectural. No extra helper/reviewer agents. Two-remediation cap applies to this final gate.

COMMANDS
Working directory D:/projects/limbo/garns-wz/garns. Allowed read-only: Get-Content, rg, git show/status/diff/log/rev-parse and equivalent inspections. Verify HEAD is the exact tuple at START and END; inspect scoped working-tree diff for source stability. No CURRENT peer report access.
Allowed focused gate: $env:PYTHONPATH='tests'; ../.venv/Scripts/python.exe -B -m unittest test_template_acceptance test_generic_declarations test_values test_value_evaluator test_constant_arguments test_module_creation test_frontend test_specialization test_postgresql_probe test_creation_sfinae test_protocols test_references
Allowed individual tests and synthetic no-write in-memory parser/Resolver/analysis/collector/create_components/evaluator/visitor probes, including public documentation examples. No file fixtures, installs, git mutation, builds, database or corpus runs. Owner concurrently runs ../.venv/Scripts/python.exe -B tools/run_tests.py; do not duplicate it. Return COMPLETE report; owner files verbatim.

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

Add before section 0: Historical finding closure table (ID, original reproduction retraced, status) and Changed-range analysis. Report new roots individually and classify local/architectural. Return only COMPLETE standalone report. At most two peer-blind reviewers; no additional reviewers or helper agents.

ORIGINATING REVIEWER RE-VERDICT — REMEDIATION 1
Continue as the SAME initial final-gate reviewer with your context intact. Baseline correction diff: 66c3efe244c3539b6de99560815455a62ca5276c..0e2bdeb1b82407ecfbbed12c66fd544855777e46. Read ExpressionValues-Acceptance-RemPlan-1.md and the filed initial Code/State reports (legitimate prior-round input). This is the FIRST of at most TWO remediation rounds for Gate 3. No extra review axis or helper agent. Current peer re-verdict remains forbidden.
Public value keys/equality and opaque nonpersistent identity contracts remain unchanged; corrections are within existing evaluator, Symbol UID renderer and formal-aware pattern adapters. Independently decide whether remedies meet the problem/scope contract; prior GO or owner correction claims cannot supply missing authority.
Code must rerun ORIGINAL Code P2-1 4301-digit literal and P2-2 450-factor product, both routes and direct evaluation, plus recursive UID/equal/unequal/selected-world graph controls. Verify no interpreter-global conversion setting changes. Retain Gate 1/2 closures.
State must rerun ORIGINAL P2-9 scalar/list alias examples in BOTH declaration orders and routes, including analyze_resolved; retain correct aliases, bare deduction variables, dependent expected-type fallback, empty/nested ordering, original P2-8 and other historical closures.
Include prior-finding closure table (original reproduction rerun, evidence, open/closed), changed-range analysis, necessity/authorized scope, explicit local/architectural classification of any new roots, and GO/NO-GO. Allowed focused command remains the same and now discovers 208 tests. Owner runs full database-free suite on the corrected tuple concurrently; do not duplicate it. Verify exact HEAD start/end and no scoped source diff. Return COMPLETE standalone report, owner files verbatim.
