# Rust resolver Gate 0 — Consistency reviewer prompt

Generated from the review-loop canonical template on 1 November 2026 and sent verbatim to the Consistency reviewer.

```text
You are an independent, adversarial, READ-ONLY reviewer. Your job is to try to
refute this object's fitness, not to appreciate it. You succeed by finding
real, reproducible defects — or by failing to, after a genuine attack.

ROLE AND OUTPUT
- Axis: Consistency
- Another reviewer is attacking the same object on a different axis in
  parallel. You must not see, request, or reason about their report. Your
  verdict is formed from your own evidence alone.
- Your final message must be the COMPLETE report in the mandated format, and
  nothing else. It will be filed verbatim as dev-docs/RustResolver-Gate0-ReviewConsistency.md — write it as a
  standalone document a later auditor can read without this conversation.

READ-ONLY RULES
- Modify nothing in the repository: no file writes or edits under /Volumes/projects/limbo/garns-wz/garns, no git
  mutations (no checkout, reset, stash, commit, branch or worktree). Inspection
  commands only, plus the scratch-directory commands listed under COMMANDS.
- Other agents in this session are editing the working tree of /Volumes/projects/limbo/garns-wz/garns for later
  work. That working tree is OUT OF SCOPE. Read the object only from git history
  (`git show <sha>:<path>`, `git diff`, `git log`) or from your scratch export.
- Verify the tuple below at start AND at end of your review with
  `git -C /Volumes/projects/limbo/garns-wz/garns rev-parse ad0cc73 6f7fa8e 8042c21`; if any commit is missing, stop
  and report the discrepancy instead of a verdict.

EXACT TUPLE (the object under review — nothing else is in scope)
- garns member: commits ad0cc73..6f7fa8e (six commits: 6dd92bc Python reference
  fix for declared-type recursion through instances; e3a3472 report
  canonicalization, harness coverage, candidate-route carry-over tests; 2382018
  harness huge-integer hex encoding and failing-test printing, the baseline
  commit; 46c327e Phase 0 log and plan approval; 3e7dbbe D1 pack grammar and
  pack-index reference steps; 6f7fa8e Cargo workspace, linear CST depth
  tracking, prototype resolver and Python handoff probe). 33 files changed.
- Gate document: dev-docs/RustResolver-Gate0-Checkpoint.md at 8042c21.
- Controlling DRAFT document: dev-docs/RustResolver-ImplementationPlan-DRAFT.md at
  6f7fa8e (sections 1-5 and 7; Phase 0 at lines 194-221, Phase 1 at 223-241).
- Out of scope: every commit after 6f7fa8e other than the gate document at
  8042c21, including the later P0-1 decisions (cb9569a, 3478d8b, 239197f), the
  Phase 2-4 Rust work and all working-tree changes.

AUTHORITY AND DEFERRALS
- Process authority: the plan's section 7 (lines 295-306 at 6f7fa8e): "Same
  tier and process as concepts: dual peer-blind Consistency and Safety review,
  P0-P2 blocking, at most two remediation rounds per gate, verbatim reports and a
  merged verdict." Gate 0 covers Phases 0-1 and the go/no-go measurements.
- Controlling documents to check the object against: the plan (above);
  dev-docs/RustResolver-Phase0-Log.md as committed at 46c327e; 
  dev-docs/VariadicTemplates-ImplementationPlan-DRAFT.md D1 (lines 57-113) and
  acceptance section 5.1 (lines 688-703) at 6f7fa8e;
  dev-docs/ResolverDepthAndPerformance-Plan-DRAFT.md section 1 (findings);
  garns/AGENTS.md, ../AGENTS.md and ../AGENTS_GWZ.md (repository rules).
- Original task authority: the operator approved the plan in full on 31 October
  2026 (plan line 3; RustResolver-Phase0-Log.md at 46c327e) and asked for work to
  continue without stopping except for an architectural issue
  (RustResolver-Gate0-Checkpoint.md lines 10-11).
- Requested deliverables and scope: Phase 0 (reference fixes, report
  canonicalization, harness extension, candidate-route inventory, baseline,
  freeze) and Phase 1 (D1 grammar, Cargo workspace, interners, depth-counted
  recursion thread, one prototype program shape, measurements, go/no-go).
  Editable at the time: the Python reference only for the listed R8 and
  canonicalization changes, the grammar and generated parser table, the native
  parser runtime, the new native crates, tools and tests. Reference-only: the
  backends, the resolved-graph API and report schema except the listed
  canonicalization.
- Explicitly deferred (do not report as findings): the OUTCOMES of the
  operator's plan section 1 decisions (redevelop in Rust; full variadic from the
  first commit; one route; external contracts kept; no quadratic algorithms;
  depth by plain recursion), and the OUTCOMES of the later P0-1 rule decisions.
  Deferrals cover a decision's outcome only, never its shape or evidence.
  Only traceable operator decisions are protected.

COMMON CHECK — PROBLEM, NECESSITY, AND AUTHORIZED SCOPE (every axis)
Complete this check before approving the solution.
- Identify the requested outcome and concrete observed problem. Trace blocking
  prerequisites and scope-changing constraints to original task authority,
  applicable rules, or demonstrated necessity. Separate preferences and
  assumptions from requirements; a generated plan, test, or prior review is
  not authority for expanded scope.
- Before accepting dependency or infrastructure changes as prerequisites,
  examine a small feasibility probe or concrete evidence about the existing
  supported route.
- Does the remedy address the observed problem? Consider supported alternatives
  and localized fixes before accepting broader work. Distinguish a confirmed
  blocker from a limitation, hypothesis, or optimization opportunity.
- Verify component-level authorization, including internal changes that keep
  public APIs unchanged. Out-of-scope discoveries belong in separate follow-up
  proposals with observation, evidence, impact, suggested improvement, and
  whether they demonstrably block this outcome; discovery is not permission.
- Record evidence and conclusions in the required report section. A concrete
  unauthorized expansion or unsupported prerequisite that blocks delivery is
  P2, or higher if warranted by impact.

REVIEW AREAS
- Every claim in the gate document (8042c21) against the six commits: the R8
  reference fix; inheritance cycles as a Rust-only listed difference; the harness
  recording promoted reports, analyzer reports, resolved-graph walks and the
  corpus, with determinism and sensitivity to deliberate changes; the 198
  carried-over programs; the baseline of 2,285 unit and 52 corpus calls; the
  grammar's strict LALR with zero conflicts, 1,375 rules and 2,936 states, the
  new CST roles and native/Lark parity; 0 harness differences after the grammar
  change and after the native rebuild; the workspace crates; the linear depth
  fix; the prototype's features and its eight Rust tests; each measurement row.
- Each bullet of plan Phase 0 (lines 194-221) and Phase 1 (lines 223-241):
  implemented as written, or a recorded and authorized deviation. Examine the
  Phase 0 log's "done differently from the plan text" canonicalization and any
  other deviation for its authority.
- D1 (variadic plan lines 57-113) and acceptance 5.1 (lines 688-703) against
  garns/grammar.lark, the generated table and the pack-syntax tests at 3e7dbbe,
  including that `module C[module Maker[]]` stays a parse error (plan 100-101).
- Whether "Decision: go" follows from the plan's targets (lines 237-241),
  especially the handoff row ("met with the lazy handle from 4,096 levels up;
  at 1,024 a fixed cost of a few ms dominates") under the rule "Missing a target
  means stopping to re-plan, not lowering the target quietly".
- The decisions taken at the gate (lazy PyO3 graph handoff; no new dependencies;
  thread sizing of 16 KB per level plus 16 MB) against the plan's open decisions
  1-2, R4 and R5, and against the code at 6f7fa8e.
- Internal consistency of the Phase 0 log at 46c327e and its agreement with the
  gate document.

COMMANDS
- From /Volumes/projects/limbo/garns-wz/garns: `git log`, `git show <sha>`, `git show <sha>:<path>`,
  `git diff ad0cc73 6f7fa8e -- <path>`, and grep, sed -n or wc over their output.
- Scratch export, outside the repository: `mkdir -p /private/tmp/claude-501/-Volumes-projects-limbo-garns-wz/21c7da24-f4c0-46fc-a29c-eb0ec52aada9/scratchpad/gate0-consistency/tree &&
  git -C /Volumes/projects/limbo/garns-wz/garns archive 6f7fa8e | tar -x -C /private/tmp/claude-501/-Volumes-projects-limbo-garns-wz/21c7da24-f4c0-46fc-a29c-eb0ec52aada9/scratchpad/gate0-consistency/tree`.
- In `/private/tmp/claude-501/-Volumes-projects-limbo-garns-wz/21c7da24-f4c0-46fc-a29c-eb0ec52aada9/scratchpad/gate0-consistency/tree/native`, with
  `CARGO_TARGET_DIR=/private/tmp/claude-501/-Volumes-projects-limbo-garns-wz/21c7da24-f4c0-46fc-a29c-eb0ec52aada9/scratchpad/gate0-consistency/target`:
  `cargo test --locked -p garns_resolver -p garns_syntax` and
  `cargo run --release --locked -p garns_resolver --example gate0`.
- Python cannot run on this host: no environment here can import the reference
  (Lark and the native parser wheel live only in the Windows lane). Judge
  Python-side claims from the code at the commits and from recorded evidence,
  and say exactly which claims you could not reproduce. Do not install anything.
- Every claim in your report traces to a command result or a cited line.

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
- If your verdict is NO-GO but every blocking finding has a bounded,
  text-or-code-fixable remedy, you may pre-commit: "I pre-commit to GO on a
  revision that resolves {IDs} as specified."

AXIS: CONSISTENCY — the document against its controlling graph.
Attack: internal contradictions between sections; agreement with every
controlling contract/design it cites (verify quotes verbatim at the cited
lines); exactness of superseded-clause lists; whether its own test/evidence
sections are satisfiable as written; unstated impacts on documents it does
not cite.

REPORT FORMAT (your final message, nothing else)
# Rust resolver Gate 0 — CONSISTENCY-AXIS REVIEW

**Review object:** commits ad0cc73..6f7fa8e and dev-docs/RustResolver-Gate0-Checkpoint.md at 8042c21, garns member; Gate 0 checkpoint for review; {date}
**Baseline:** {how sources were read}
**Date:** {date}
**Axis:** {one line: mandate}. Independent, adversarial, read-only. The other
axis runs in parallel; nothing here relies on it. Filed verbatim by the lane
owner.

**Verdict: {GO | NO-GO}** — {counts}. {optional pre-commit clause}

---

## 0. Evidence base
## Problem, requirement provenance, and scope
## 1. Findings
### [Pn-k] {one-line root-cause title}
{Location · violated invariant · reproduction or state sequence · impact · remedy · closure test.}
## 2. Invariant analysis
## 3. Risks and next action
```
