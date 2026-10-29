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
  nothing else. It will be filed verbatim as dev-docs/Concepts-GateC-ReviewCode-1.md — write it as a
  standalone document a later auditor can read without this conversation.

READ-ONLY RULES
- Modify nothing: no file writes or edits, no git mutations, no builds that
  alter the tree state under review. Inspection commands only (read, grep,
  `git show`, `git log`, targeted test runs are allowed ONLY if listed under
  COMMANDS below).
- Verify the tuple below at start AND at end of your review; if it moved,
  stop and report the discrepancy instead of a verdict.

EXACT TUPLE (the object under review — nothing else is in scope)
- GARNS D:/projects/limbo/garns-wz/garns: 00aeb355f2d0428795a28c1b8979fa8d1394fcd5 
- Workspace D:/projects/limbo/garns-wz: 47afa19121d5a2fa4b244a5c4f7f824b112b8513
- Object: Concepts Gate C plus authorized native LALR integration; member diff fe0f9f3f6d0d9f853f04a3c946acea459edca84a..00aeb355f2d0428795a28c1b8979fa8d1394fcd5
- Controlling DRAFT document: dev-docs/Concepts-DRAFT.md; operator syntax amendments in GateC brief and LALR-CST-Contract.md at 00aeb355f2d0428795a28c1b8979fa8d1394fcd5
- Out of scope: Untracked ScopedTemplateExtensions-DRAFT.md belongs to another discussion. Untracked GateC prompts/report outputs authorized only; no source edits during review. Future alias IDs, migration hints and backend redesign outside scope.

AUTHORITY AND DEFERRALS
- Process authority: Workspace/member AGENTS.md, AGENTS_GWZ.md; C:/Users/gianni/.codex/skills/review-loop/SKILL.md
- Controlling documents to check the object against: dev-docs/Concepts-GateC-ReviewBrief.md, Concepts-DRAFT.md, Concepts-ImplementationPlan-DRAFT.md, Concepts-Coverage.md, Concepts-GateB-Verdict.md, ExpressionValues-DRAFT.md, LALR-CST-Contract.md, LALR-Corpus-Migration-Audit.md, Concepts-CorpusBaselineFindings.md; README.md and native/parser/README.md
- Original task authority: Operator directives are recorded in GateC brief: finish concepts on main with useful parallel work; prioritize efficient LALR grammar over old AST, syntax changes permitted; Rust/bridge probes then Rust integration with Python fallback, remove byte cap, commit/push, then Gate C. Use these explicit authorizations, not earlier GO as authority.
- Requested deliverables and scope: Parser/native component/build, direct CST consumers through both resolvers/shared values/graph/probe/audits, concepts minimum A1-D7/F evidence, tests/current docs and audited corpus syntax migration. External source projects and database services reference-only; no live DB or new lowering architecture requested.
- Explicitly deferred (do not report as findings): Future alias-ID/migration-hint/scoped-template features; untested-platform release wheel availability. Known independently reproduced TenantMind runtime-to-constant and TacticalRMM evidence-script hash debt are baseline findings, not strict corpus GO. Verify independence; this does not exempt introduced regressions..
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
Read public help/README/native build docs cold and apply Surface mandate. Attack strict grammar/type admission, new-CST consumers, Boolean/quantifier scope, typed parameter/return/body roles, shared binding/selection/alias ownership across all kinds/routes, graph/callee/source links, SQL goldens, one grammar/deterministic generation, ABI/fingerprint/fallback and exact parser parity. Audit mechanical corpus migration and scope authority.

COMMANDS
Read-only git show/log/diff/rev-parse/status, rg, Get-Content. Member cwd D:/projects/limbo/garns-wz/garns; Python ../.venv/Scripts/python.exe -B. Allowed targeted commands: tools/run_tests.py unit --pattern test_concepts*.py or test_native*.py or test_postgresql_probe.py or test_public_inventory.py or test_static_path*.py; -m unittest discover -s native/parser/tests -v; tools/generate_native_parser.py --check. Synthetic Python -c/stdin probes allowed with files only in OS temp; process safety probes require deadlines. No builds, installs, source/fixture writes, commits/pushes. Parent runs final full unit suite; avoid duplicating. Temporary parser table caches permitted, reviewed bytes must not change.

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
  revision that resolves the finding IDs in your report as specified." This makes the re-verdict cheap
  and is encouraged when honest.

AXIS: CODE — architecture, interfaces, call graphs, and compatibility reality.
Attack: interface contracts vs. actual call sites; ownership and visibility;
API/wire compatibility with retained readers and older writers; error paths
and hidden panic/allocation paths; whether the diff does what its DRAFT doc
claims and nothing it forbids.

SURFACE SECTION — appended as a required section to one of the two axis
prompts (usually Consistency), never a third reviewer. The interface as the
person using it meets it. For this section, read FIRST and cold, before any
code or design or plan document: the object's `--help`
output at every level, its user-facing docs pages, and the existing command
families' `--help` for comparison. Attack: where each command sits against
the families that already exist (would a user look for it there?); names
and one-line summaries read cold (do they say what the thing does, to
someone who does not know the design?); lifecycle pairs (every install has
an uninstall, every create a remove, every write an undo — present, named
symmetrically, documented together); every option has a stated default;
then do the first-day walkthrough from `--help` alone — install it, use it
once, undo it, and report every point where you had to guess, could not
find the next command, or found no command at all. A defect here is what
ships forever; file it as P2 when it will need a compatibility break to
fix after release, P3 otherwise.

MANDATED COMPLETE REPORT FORMAT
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

REMEDIATION ROUND 1 — focused re-verdict, canonical initial prompt retained above.
Read dev-docs/Concepts-GateC-RemPlan-1.md and your own initial report. The only
correction since the initial tuple is static-name admission across both frontend
routes and public inventory, adversarial regressions, and the native lifecycle
instructions. No grammar/table/ABI/evaluator change. Review the correction diff
cddc7a4e889baee08482892bda792a179fe7e2c9..00aeb355f2d0428795a28c1b8979fa8d1394fcd5.
Full settled unit evidence: 769 tests, one existing Windows symlink privilege skip,
164.503 seconds. Both-engine public-command/direct admission 14 pass; admission
plus inventory 30 pass; all 201 corpus files and 10,514 static slots admitted.
These are attributed evidence, not a substitute for your own original-counterexample
closure. Provide a prior-finding closure table. Retain peer blindness; no access
to the other current-round report. Untracked ScopedTemplateExtensions-DRAFT and
re-review prompts are out of scope. No source or HEAD mutations during review.
Reproduce original P2-1 call/index/application labels and alias-as cases through
both installed engines and the public validator; require positioned semantic
errors, not host exceptions. Audit other static slots, preserve valid dotted
bindings and ordinary/application alias distinctions. Close P3-1 through the
install/use/force-Python/remove instructions, without uninstalling the shared
working environment. Check the boundary is complete and does not erase suffixes.
