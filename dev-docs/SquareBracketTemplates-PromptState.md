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
  nothing else. It will be filed verbatim as dev-docs/SquareBracketTemplates-ReviewState.md — write it as a
  standalone document a later auditor can read without this conversation.

READ-ONLY RULES
- Modify nothing: no file writes or edits, no git mutations, no builds that
  alter the tree state under review. Inspection commands only (read, grep,
  `git show`, `git log`, targeted test runs are allowed ONLY if listed under
  COMMANDS below).
- Verify the tuple below at start AND at end of your review; if it moved,
  stop and report the discrepancy instead of a verdict.

EXACT TUPLE (the object under review — nothing else is in scope)
- Workspace D:/projects/limbo/garns-wz HEAD 1ba4c8834245bd67b56d4ca0cbceef74e1fd7549; member garns HEAD 45a74c1e107a85ecc2ff3912ee19808ae5171afe
- Object: Square-bracket template switch, member c257a84bac1b29d9447047b3758bb52b983d3545..45a74c1e107a85ecc2ff3912ee19808ae5171afe
- Controlling DRAFT document: dev-docs/SquareBracketTemplates-Implementation.md at 45a74c1e107a85ecc2ff3912ee19808ae5171afe
- Out of scope: Other clones; review prompt/report files and the in-flight dev-docs/SquareBracketTemplates-CorpusInventory.json output are authorized filing outputs, outside the implementation tuple.

AUTHORITY AND DEFERRALS
- Process authority: C:/Users/gianni/.codex/skills/review-loop/SKILL.md and its canonical prompt/report template; root AGENTS.md, AGENTS_GWZ.md, member AGENTS.md.
- Controlling documents to check the object against: TEMPLATES.md, dev-docs/LALR-CST-Contract.md, dev-docs/SquareBracketTemplates-Implementation.md; existing supported frontend and native failure boundaries.
- Original task authority: Human operator explicitly rejected ::<, chose square brackets after the probe, requested the root workspace emergency switch, migration of docs, public GARNS example checks, then importing into lowering/variadic clones. Full/partial specialization, concepts and the shared Python/Rust grammar must keep working. Original directives are recorded verbatim in the implementation document.
- Requested deliverables and scope: Grammar, neutral CST bracket suffix, receiver-based semantic dispatch, optional spelling/unions, generated Rust tables and CST schema v3, tests/fixtures/public examples plus matching evidence hashes, current syntax docs and offline migration tooling. No database operations or new elaboration/variadic features. No changes to other lanes during review.
- Explicitly deferred (do not report as findings): Live database behavior, variadic/elaboration implementation and compile-time indexing (previously unsupported whitelist operation). Known pre-existing TenantMind runtime-to-constant failure and TacticalRMM evidence mismatch are disclosed, not passing. Distinguish new regressions from baseline debt..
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
Attack dependency/SFINAE error boundaries, independent errors versus dependent candidate rejection, supports noncomputation including index operands, value versus type identity for list literals and index results, graph/visitor references, both resolver routes, source-position and complete Python/native parity, unavailable native fallback versus syntax/internal failures, old/new schema/cache handling. Check generated table fingerprint and runtime source agreement. Review actual code rather than accepting green counts; unsupported whitelist operations must remain explicit and not become host exceptions.

COMMANDS
Work explicitly in D:/projects/limbo/garns-wz/garns. Read-only git/rg/Get-Content and git -C .. rev-parse HEAD. Interpreter ../.venv/Scripts/python.exe. Allowed targeted commands: python -B tools/run_tests.py unit --pattern test_square_brackets.py (or test_square_bracket_migration.py, test_concepts*.py, test_generic_declarations.py, test_native*.py, test_parser*.py, test_postgresql_probe.py, test_protocols.py, test_public_inventory.py); python -B tools/generate_native_parser.py --check; python -B -m garns --help, parse --help, check --help. Inline Python synthetic probes are allowed with -B, no source writes or external services; temp/cache writes outside the settled tree are permitted. No builds, installs, or git mutation. Verify both HEADs at start and end. Final full unit run is active; owner will supply its result. Do not rerun the full suite unnecessarily.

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

AXIS: STATE — durable-state semantics and adversity.
Attack: state machines and restart legality; filesystem and durability
ordering; crash/kill points between every pair of writes; races and lock
scope; fail-closed direction (a defect may lose progress, never invent it);
recovery states as a closed grammar — hunt for new stuck states the current
semantics does not have.

Mandated final report format:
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