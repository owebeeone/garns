# Resolver Scheduler Phase Two — STATE-AXIS REVIEW

**Review object:** GARNS aggregate diff `6d820a6..5fe2d0af111238d28f14f844ab528ad5727824ff`, including correction `674441f..5fe2d0a`. Controlling document: `garns/dev-docs/Resolver-Scheduler-Phase2.md`, status remediation under verification.
**Baseline:** Workspace root `c295c79fe9def2068a4d61f34c5e808c3d643144`; GARNS `5fe2d0af111238d28f14f844ab528ad5727824ff`; Taut `5b5280ec472e891b34b10029647c6cb0fb90a40a`. Sources read from the tracked checkout and committed Git diffs.
**Date:** 3 November 2026
**Axis:** Scheduler state, causal permissions, pending results, shared producers and recovery. Independent, adversarial, read-only. The other axis runs in parallel; nothing here relies on it. Filed verbatim by the lane owner.

**Verdict: NO-GO** — one P2 remains open. I pre-commit to GO on a revision completing State P2-1 as specified below, provided focused gates pass and no new blocking defect appears.

---

## Prior-finding closure table

| ID | Disposition claimed | Verified on corrected tree | Status |
|---|---|---|---|
| State P2-1 | Validate concrete sibling expansions after a dependent expansion failure; retain completed work. | Original concrete fixture and both orders are repaired by `application.rs:879–943`; regression and recovery logs pass. The pending application route still bypasses that recovery, as detailed below. | **Open: incomplete closure** |
| State P2-2 | Preserve decisive unequal-length evidence; prevent unrelated lexical inputs borrowing candidate permission. | `expansion_uses.rs:100–135` separates successful aggregate shape from a mismatch witness and prefers a contradiction independent of the active token. `guard_projection.rs:67–102` limits nested-probe decoration. Tests cover original fixture, reordered packs, three candidate lengths, ordinary/indexed consumers, warm queries and a genuinely dependent control. | **Closed** |

This replacement reviewer independently retraced both original counterexamples and inspected the executed focused evidence; no tests were run during this review.

## Changed-range analysis

The correction changes thirteen Rust source/test files, plus review and implementation records. Its implementation changes are within the remediation dispositions:

- Expansion recovery now requests concrete sibling expansions through the scheduler and skips the failed expansion and completed successes.
- Zip planning retains pairwise mismatch evidence separately from aggregate shape.
- Nested probes decorate candidate/captured formal bindings instead of the entire lexical environment when a permission owner exists.
- Selection/source adapters preserve contextual depth.
- Resource/internal failures become incomplete, nonreusable records through support preparation, scalar conversion and candidate failure storage; source-budget failures update the contextual-limit counter.
- Synthetic regressions exercise these repairs and recovery.

The uncovered pending-route bypass is **the original State P2-1 root incompletely repaired**, not a new architectural root. No NEW ARCHITECTURAL root cause is established by this review.

## 0. Evidence base

Verified all three HEADs at start and end; they remained equal to the exact tuple. Final status contained only authorized untracked round-two prompts. No files were changed; no builds or tests were run.

Read applicable root/member instructions and the review-loop skill; the controlling phase-two record; prior State report and merged remediation plan; relevant causal-contract principles, cells T-L008/T-L009/T-L016–T-L021, decisions D-17/D-24/D-25, and migration scope records.

Principal source inspection:

- `retained_selection/source_uses/application.rs:667–943`: expansion formation, pending routing and corrected recovery.
- `retained_selection/source_uses/application/pending.rs:1–163`: prefix formation, suffix formation and failure exits.
- `expansion_uses.rs:20–143`: pending planning and decisive mismatch evidence.
- `guard_projection.rs:31–217`: permission owners, probe decoration and projected facets.
- `retained_selection/argument_task.rs:25–150`: probe preparation and failure propagation.
- `retained_support.rs:387–435`: hard/rejected disposition and contextual completion.
- `retained_selection/source_task.rs:84–153,157–310`: source entry, request depth, budget and typed failure output.
- `retained_selection/source_alias.rs:19–320`: canonical producer identity, publication exclusions, caller projection and marker restoration.
- `retained_selection.rs:253–412,415–683`: selection retirement, runtime closure, ambient-state restoration and publication.
- Correction diffs for candidate failure storage, value conversion and task adapters.
- `scheduler_review_regressions.rs:1–204` and `scheduler_pending.rs`, including the established `Holder.Result` pattern for unbound outer packs.

Executed evidence inspected:

- `/tmp/garns-phase2-review-baseline.log`: both original State regressions failed by receiving successful results where hard errors were expected.
- `/tmp/garns-phase2-review-final-focused.log`: five regression tests passed.
- `/tmp/garns-phase2-review-final-recovery.log`: eight nested-support resource tests and five regression tests passed.
- `/tmp/garns-phase2-review-focused2.log`: thirteen concept-resource tests, six formal-member tests and five regression tests passed.
- `/tmp/garns-phase2-review-depth-counterfactual.log`: the final depth regression failed with the expression/source depth reset.
- `/tmp/garns-phase2-review-all-final.log`: inspected while still being produced; observed completed targets passed, with the existing ignored timing test. This is **not evidence of a completed combined matrix**.

The earlier wheel evidence belongs to the original checkpoint; no corrected wheel verification is claimed.

## Problem, requirement provenance, and scope

The operator authorized moving Rust resolver operations onto the existing scheduler, correcting remaining causal-contract violations, and removing superseded evaluation paths and duplicate caches. Mandatory sibling validation and decisive-input evidence are existing requirements, rather than requirements invented by remediation.

The aggregate implementation and correction remain within GARNS native resolver/scheduler work, necessary integration, synthetic tests and migration evidence. Taut, grammar/parser, dependencies and the phase-three Python application switch remain reference-only. No dependency or infrastructure change is introduced as a prerequisite.

The existing scheduler is demonstrably usable through the inspected implementation and passing focused evidence. The remaining defect admits a localized correction to pending application recovery; it does not justify broader implementation scope. No optional external shortcoming is treated as a delivery blocker.

## 1. Findings

### [P2-1] Pending application binding still skips hard expansion siblings after a soft prefix failure

**Location:** `native/resolver/src/templates/retained_selection/source_uses/application.rs:798–814`; `native/resolver/src/templates/retained_selection/source_uses/application/pending.rs:30–35`. Related unguarded suffix exits remain at `pending.rs:122–145`.

**Violated invariant:** A dependent argument failure must not hide an independently formable mandatory hard sibling. An unrelated pending pack does not suspend that requirement. This follows the causal-contract principle, D-17 and mandatory sibling validation under D-24.

**Source-trace reproduction:**

```garns
module Empty {}
module Bag[...Items] {}
module Pair[module X, type Y] {}

module Holder[...Ys] {
    public module Select[...Items] {
        public alias Result=Text
    }
    specialize[...Items] module Select[Items...]
    requires supports(
        Bag[Items.Missing..., Ys..., Pair[Items, Empty.Missing]...]
    ) {
        public alias Result=Integer
    }
    public alias Result=Select[Empty].Result
}

module Test {
    public alias A=Holder.Result
}
```

`Holder.Result` is the established supported form for retaining an unbound outer pack, as exercised in `scheduler_pending.rs`.

The corrected-tree sequence is:

1. Application shape planning sees concrete `Items`, pending `Ys`, and concrete `Items` in the final expansion. No shape mismatch occurs.
2. Because `Ys...` is pending, `application.rs:798–814` selects `pending::bind`.
3. The first pending expansion is `Ys...`. The prefix loop therefore attempts `Items.Missing...`.
4. At `pending.rs:34`, `expand(...).await?` immediately propagates the dependent missing-member failure.
5. Neither the corrected `check_expansion_siblings` helper nor the pending path’s later recovery loop runs.
6. `Pair[Items, Empty.Missing]...` is independently formable from concrete `Items`, but its closed `Empty.Missing` is never examined.
7. Probe preparation may classify the first failure as rejection and expose the primary `Text` result.

The required result is hard `E_MEMBER` from `Empty.Missing`. The pending lexical pack is irrelevant to that failure. The existing regression uses only concrete expansions and therefore does not enter this bypass.

**Impact:** An invalid program can resolve successfully; warm selection/alias reuse can preserve the incorrect fallback.

**Required correction:** Apply mandatory sibling recovery to soft formation failures throughout pending application binding, including concrete prefix expansion formation and concrete suffix formation. Preserve the original soft failure unless a hard sibling is found. Retain completed work and leave genuinely unknown expansions symbolic.

**Closure test:** Add the fixture above and permutations placing `Ys...` before and after the failing concrete expansion. Exercise both hard/dependent expansion orders, cold/warm queries, healthy-query recovery, a dependent-only control and concrete outer bindings. Require hard `E_MEMBER` whenever the closed sibling is formable.

**Classification:** Incomplete remediation of the existing sibling-recovery root; **not a new architectural root cause**. This is a source-trace counterexample, not an executed reproduction.

## 2. Invariant analysis

The original fully concrete sibling counterexample is repaired: the common recovery helper now visits other concrete expansions, keeps hard-over-soft precedence, and reuses the completed-expansion map. The defect is the alternate pending route that never reaches it.

The original three-pack contradiction is repaired. A linear scan retains both an arbitrary mismatch witness and a token-independent witness, preferring the latter. Successful/pending shape evidence remains separate. Nested-probe decoration no longer automatically lends the current candidate’s permission to unrelated lexical packs. The ordinary/indexed dependent controls passed.

Resource-retirement inspection found consistent nonreuse treatment across the changed support, candidate and scalar-value boundaries. Source and alias publication exclude resource/internal errors; completed source memo lookup precedes budget enforcement. Focused recovery evidence includes a deep failure followed by a shallow suffix and repeated contextual failures.

Canonical alias identity remains separate from consumer permissions. Structured result projection and marker restoration preserve caller-relative evidence without requiring another body producer. Runtime closure produces typed failed outputs and restores ambient planning state after retirement.

The resolver state reviewed here is process-local. This correction introduces no persistent filesystem protocol or restart-durable state.

## 3. Risks and next action

The combined resolver run was incomplete when inspected, and the correction has no rebuilt-wheel evidence. Neither limitation establishes another source defect, but neither should be represented as completed acceptance evidence.

The next action is a bounded completion of State P2-1 across pending application formation, with the specified regressions, followed by focused State closure and the owner’s completed combined gate.
