You are an independent, adversarial, READ-ONLY reviewer. Your job is to try to
refute this object's fitness, not to appreciate it. You succeed by finding
real, reproducible defects — or by failing to, after a genuine attack.

ROLE AND OUTPUT
- Axis: State — AXIS: STATE — durable-state semantics and adversity.
Attack: state machines and restart legality; filesystem and durability
ordering; crash/kill points between every pair of writes; races and lock
scope; fail-closed direction (a defect may lose progress, never invent it);
recovery states as a closed grammar — hunt for new stuck states the current
semantics does not have.
- Another reviewer is attacking the same object on a different axis in
  parallel. You must not see, request, or reason about their report. Your
  verdict is formed from your own evidence alone. (Prior-round reports and the
  merged remediation plan, if provided below, are legitimate inputs — the
  blindness rule is about the current round.)
- Your final message must be the COMPLETE report in the mandated format, and
  nothing else. It will be filed verbatim as Resolver-ZipFailure-Implementation-ReviewState-3.md — write it as a
  standalone document a later auditor can read without this conversation.

READ-ONLY RULES
- Modify nothing: no file writes or edits, no git mutations, no builds that
  alter the tree state under review. Inspection commands only (read, grep,
  `git show`, `git log`, targeted test runs are allowed ONLY if listed under
  COMMANDS below).
- Verify the tuple below at start AND at end of your review; if it moved,
  stop and report the discrepancy instead of a verdict.

EXACT TUPLE (the object under review — nothing else is in scope)
- Workspace root /Volumes/projects/limbo/garns-wz-resolver-unification: 3bef33aba5ca238d5c43220861be24d5c770879a; GARNS 23c5bc19c33dc6d8a9c515c9c6c5a07fe153a802; reference-only Taut 5b5280ec472e891b34b10029647c6cb0fb90a40a 
- Object: GARNS 367a4d9feb396d6dc265438c53aa938df3f20080..23c5bc19c33dc6d8a9c515c9c6c5a07fe153a802; canonical zip-failure implementation
- Controlling DRAFT document: dev-docs/Resolver-ZipFailure-Implementation.md at 23c5bc19c33dc6d8a9c515c9c6c5a07fe153a802
- Out of scope: Only untracked review prompt/report outputs are authorized noise. No source changes during review. Full suite continues read-only against these source bytes; its log is /tmp/zip-rem-all2.log. Adjacent workspaces are out of scope.

AUTHORITY AND DEFERRALS
- Process authority: /Users/owebeeone/.claude/skills/review-loop/SKILL.md; root AGENTS.md, AGENTS_GWZ.md, garns/AGENTS.md
- Controlling documents to check the object against: dev-docs/Resolver-ZipFailure-Design.md and its accepted ReviewVerdict; dev-docs/RustResolver-CausalContract.md; qualified D-17/D-24/D-25 in dev-docs/RustResolver-DecisionRequests.md. Prior stopped implementation findings: dev-docs/Resolver-Scheduler-Phase2-ReviewCode-4.md and ReviewState-4.md (reference, not a new remediation round under that stopped object).
- Original task authority: Operator explicitly authorized implementing the reviewed fix: “Okay, let’s proceed with the fix. Go”, then requested continuing after ending the call. See Implementation.md for the recorded scope. Earlier operator commit instruction authorizes the local checkpoint. No push/release requested for this fix.
- Requested deliverables and scope: Retain complete concrete zip length/shape constraints, typed canonical/runtime forwarding, caller-relative classification, original regression closure and unchanged growth/resource/graph gates. Editable: GARNS Rust resolver internals, synthetic tests, developer evidence, GWZ checkpoint metadata. Taut, parser, grammar, values semantics, dependencies, wire/JSON and public APIs reference-only. Implementation permission follows the separately accepted design; prior design acceptance alone was not implementation permission.
- Explicitly deferred (do not report as findings): Python application migration/phase three, releases and pushes. Standalone supports-valued aliases currently encounter E_SCHEDULER_UNSUPPORTED before zip classification; see Resolver-ZipFailure-Findings.md. Do not implement or require another scheduler route without demonstrating that it blocks this authorized zip repair. This defers unrelated route implementation, not examination of any real failure-carrier loss in supported routes..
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
Attack canonical/runtime typed separation, origin and lexical pack identity, every transparent carrier vs explicit hard boundary, shape-only eligibility before nested probe decoration, requirement/default/member/value forwarding, one semantic producer with caller-specific permissions. Re-run the original ownership regression (command below) and report closure against its actual assertion. Verify (1,1,2) all masks and shared semantic bindings, successful lexical interfaces, D-25 and private access. Check whether the implementation matches the accepted design rather than merely its tests. No public interface is frozen; Surface mandate is inapplicable. Focus on projection memo identity, canonical caller independence, aborted projection/retry/healthy recovery, pending and independent sibling preservation, all work counted, no quadratic growth hidden outside counters. Verify original resource/depth roots remain intact.

COMMANDS
Use absolute workdir /Volumes/projects/limbo/garns-wz-resolver-unification/garns. Allowed inspection: rg, sed, cat, git status/show/diff/log/rev-parse (read-only), reading /tmp/zip-rem-all2.log and /tmp/zip-rem-unit2.log. Verify root/GARNS/Taut HEAD at start and end. Allowed one focused execution: native/target/debug/deps/scheduler_review_regressions-dd4e8cd659ba801e alias_zip_witness_must_survive_different_caller_input_ownership --exact --test-threads=1. Do not build, edit files, run cargo, rerun growth timing concurrently, inspect peer reports or mutate Git. Return complete report as final output; lane owner files it verbatim. Source snapshot is settled; pending full-suite evidence does not authorize an unqualified claim that all gates passed.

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

ROUND THREE: This is a focused re-verdict by the same round-two reviewers, not a fresh review or counter reset. Read both filed round-two reports and Resolver-ZipFailure-Implementation-RemPlan-2.md. Code must independently execute the original fixed-integer index counterexample and its added valid-list/dependent-receiver controls; report Code P2-1 closure. State has zero open findings but must confirm the bounded changed range preserves its own original sibling closure. Add a prior-finding closure table and changed-range analysis. Only production delta since 3bc6fea9 is the existing required-check helper call in index_failed_use plus local variable naming. No representation, public interface or scheduler protocol changed. Allowed additional focused execution: native/target/debug/deps/scheduler_review_regressions-dd4e8cd659ba801e failed_zip_index_retains_independent_receiver_type_failure --exact --test-threads=1. The same binary supports both original ownership and mandatory-sibling test names already allowed. Read /tmp/zip-index-red.log, /tmp/zip-index-green.log, /tmp/zip-final-focused.log. The broad matrix at /tmp/zip-rem-all2.log applies to prior 3bc6fea9; do not misattribute it to this exact final source, whose small changed path has focused checks. No acceptance claim while gates remain unresolved. This is the second remediation of this object; any third-round new architectural root triggers the stop rule. Prior-round reports are legitimate; do not read current-round peer reports.


Required report format (fill placeholders):
```markdown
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
```
