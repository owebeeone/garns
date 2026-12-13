# Resolver-Scheduler-Phase2 — CODE-AXIS REVIEW

**Review object:** GARNS aggregate diff `6d820a6..62b0f8271bfe62f756fa0bb1b61c5bc1ad8f1c35`; third correction `426088e..62b0f82`; controlling DRAFT `garns/dev-docs/Resolver-Scheduler-Phase2.md`, status NO-GO.  
**Baseline:** Workspace root `167754b832ad153a63157f6fa3f43decd9fb13da`; GARNS `62b0f8271bfe62f756fa0bb1b61c5bc1ad8f1c35`; Taut `5b5280ec472e891b34b10029647c6cb0fb90a40a`. Sources read from checkout and committed diffs. All three HEADs verified unchanged at review start and end.  
**Date:** 3 November 2026  
**Axis:** Code: architecture, interfaces, call graphs, ownership, visibility and compatibility. Independent, adversarial, read-only. The other axis runs in parallel; nothing here relies on it. Filed verbatim by the lane owner.

**Verdict: NO-GO** — one P2 finding blocks. **ARCHITECTURAL ROOT established:** canonical zip-failure storage discards caller-relevant contradiction alternatives. The architectural stop rule applies to this third correction.

---

## Prior-finding closure table

| Finding | Independent verification on this revision | Status |
|---|---|---|
| Original Code P2-1: contextual expansion depth reset | Retraced `value_task.rs:20–55`, `source_task.rs:157–202,258–284`, and `source_binding_task.rs:37–98`. The expression bridge retains `job.plan.depth`; new selection work advances depth; completed source reuse precedes budget enforcement. Inspected strict finite and bounded increasing-binding regressions at `scheduler_review_regressions.rs:5–29,141–204`, counterfactual failure evidence and supplied passing recovery/focused logs. These paths are unchanged by this correction. | **Closed; retained** |
| Prior Code conclusion that zip witnesses remain decisive through canonical sharing | Re-examined producer formation, stored failure, recipe abstraction and caller projection against the newly supplied ownership counterexample. A producer-selected pair is insufficient for other ownership assignments. | **Superseded by Code P2-2 below** |

I am the fresh replacement Code reviewer. I inherited all prior Code closure duties and inspected every prior Code report and all three remediation records. I ran no tests.

## Changed-range and root analysis

Every production hunk in `426088e..62b0f82` was inspected:

- `expansion_uses.rs:26` makes the existing failure-normalization helper accessible to alias consumers.
- `source_alias.rs:174–192` projects the stored failure, then normalizes zip evidence at the caller boundary.
- `source_alias.rs:247–271` stops treating every nonclosed canonical recipe as permission for the parent candidate. It tests composition against the parent token instead.
- `scheduler_review_regressions.rs:257–351` adds direct/nested alias controls, genuine-dependent controls and the deliberately failing ownership regression.

The changes repair excessive permission propagation for the supplied two-pack alias cases. They cannot recover a contradictory pair already discarded by the canonical producer.

**ARCHITECTURAL ROOT:** The shared failure interface retains one diagnostic and one union-style evidence graph. Correct classification here requires retaining alternative contradiction structure until caller ownership is available. This changes the producer/consumer proof contract, even if implemented locally within zip failures. It does not establish a need to replace the scheduler, change dependencies or abandon canonical sharing.

The issue continues the mismatch-causality problem recorded in the remediation plans. Its newly established architectural implication is enough to trigger the skill’s rule for an architectural root found in the third correction; three separately numbered defects are not required.

## 0. Evidence base

Inspection only: no writes, builds, test executions or Git mutations.

Read:

- Root `AGENTS.md`, `AGENTS_GWZ.md`, `garns/AGENTS.md` and `/Users/owebeeone/.claude/skills/review-loop/SKILL.md`.
- `Resolver-Scheduler-Phase2.md`; all prior Code reports; `Resolver-Scheduler-Phase2-RemPlan-1.md`, `-2.md` and `-3.md`.
- Causal contract principle, vocabulary, decision-record requirements and D-28 amendment; Cells T-L077, approved amendments and T-S21; decision records D-16, D-17, D-25 and D-28; migration backlog’s current phase and graph-first boundaries.
- Complete current production correction and its synthetic tests.
- `expansion_uses.rs:21–207`: normalization and selection of a single mismatch witness.
- `source_alias.rs:13–17,20–197,212–275`: canonical identity, producer storage and caller projection.
- `retained_value_frames.rs:21–49` and `guard_projection.rs:31–59,83–176`: canonical seeds and per-input markers.
- `reference_uses.rs:15–19`, `uses.rs:106–111,894–929`, and `guard_proofs.rs:46–54,512–597`: failure payload, union evidence, abstraction and instantiation.
- `retained_support_composition.rs:50–145`: recipe composition and permission dependence.
- Depth paths cited in the closure table; visibility checks at `source_task.rs:879–1003`; pending recovery at `source_uses/application.rs:798–832,896–960`; rejection classification at `source_uses/scalar.rs:11–32`.
- `scheduler_aliases.rs:145–182`, preserving D-25 and distinct candidate permissions.

Supplied execution evidence inspected:

- `/tmp/garns-phase2-review-alias-baseline.log`: original alias normalization fixture fails at the preceding revision.
- `/tmp/garns-phase2-review-round3-focused.log`: 49 focused tests pass, excluding duplicate subprocess accounting. Includes direct/nested aliases, genuine-dependent aliases, D-25, lexical support, growth and depth controls.
- `/tmp/garns-phase2-review-alias-ownership.log`: the current ownership test fails because `unwrap_err()` receives successful `TermId(24)`.
- `/tmp/garns-phase2-review-depth-counterfactual.log` and `/tmp/garns-phase2-review-final-recovery.log`: corroborating prior depth closure evidence.
- `/tmp/garns-phase2-review-round2-all.log`: completed prior-revision matrix; it excludes the new ownership regression and cannot establish current-tree acceptance.

Root status was clean. GARNS had only the two round-four prompt documents untracked. All three HEADs matched the required tuple at the end.

The known failing fixture was supplied to both axes. Its confirmation here is not evidence of blind discovery.

## Problem, requirement provenance, and scope

The operator authorized moving Rust resolver operations onto the existing scheduler, removing superseded evaluators/caches, repairing remaining contract violations, sharing aliases by meaningful binding, preserving caller-specific visibility and retaining original resource limits.

The concrete original problem was recursive resolver execution and duplicate caches surrounding the scheduler. The aggregate remedy addresses that execution structure. The remaining defect concerns the accepted causal requirement: independent errors stay hard, while only genuine dependence in an allowed immediate context may reject a candidate. D-25 makes member aliases transparent to those causes; it does not grant arbitrary alias failures rejection permission.

Authorized components are GARNS native resolver/scheduler/graph code, necessary native integration, synthetic tests and migration evidence. Taut, parser, grammar and dependencies remain reference-only. Phase-three application/CLI migration and release remain deferred.

No dependency or infrastructure change is a demonstrated prerequisite. The existing scheduler successfully handles the focused controls; a failure-proof redesign can remain within GARNS. Local permission normalization was a reasonable bounded attempt, but its success on two-pack fixtures does not prove the adequacy of the retained failure representation.

No unauthorized implementation expansion was found. The necessary next decision is governed by the review-loop cap, not by an inferred mandate to implement another correction. No optional external shortcoming is promoted into a blocker.

## 1. Findings

### [P2-2] Canonical zip failures discard alternative contradictions needed by caller ownership

**Location:** `native/resolver/src/templates/expansion_uses.rs:122–125,172–197`; canonical storage and consumption in `retained_selection/source_alias.rs:13–17,93–99,174–192`. Supporting representation: `reference_uses.rs:15–19`, `uses.rs:106–111`, `guard_proofs.rs:46–54`.

**Violated invariant:** An independent contradiction must remain hard. Canonical alias sharing must preserve enough causes for each caller to apply its own rejection permission correctly. Causal contract §1 and §10, authoritative-cause rules and D-25 govern this requirement.

**Reproduction:** The committed test `alias_zip_witness_must_survive_different_caller_input_ownership` at `scheduler_review_regressions.rs:330–351` defines:

```garns
module Triple[value A:Integer,value B:Integer,value C:Integer] {}
module Bag[...Items] {}
module Outer[...As] {
    public module Inner[...Bs] {
        public alias Broken[...Cs]=Bag[Triple[As, Bs, Cs]...]
    }
}
module Pick[...Xs] {public alias Result=Text}
specialize[...Xs] module Pick[Xs...]
requires supports(Outer[Xs...].Inner[1].Broken[1,2]) {
    public alias Result=Integer
}
module Test {public alias A=Pick[1].Result}
```

Here `As` depends on candidate `Xs`; `Bs` has fixed length one and `Cs` fixed length two. No substitution for `Xs` can repair the `Bs/Cs` contradiction. Resolution must report hard `E_PACK_LENGTH_MISMATCH`.

The source sequence is:

1. `source_alias::produce` evaluates the alias once in a canonical frame whose seed has no candidate permission owner (`retained_value_frames.rs:28–37`; `ProjectionSeed::new`).
2. Projected pack facets therefore carry canonical permission plus distinct input markers (`guard_projection.rs:157–175`).
3. The zip scan selects the first unequal pair, here `As/Cs`. In this canonical context the inputs are not classified into the eventual caller’s fixed versus candidate-owned groups. The `Bs/Cs` alternative is not retained.
4. `UseFailure` stores only that selected evidence. The alias record retains it.
5. Caller projection correctly discovers candidate dependence in `As`, but can project only the retained `As/Cs` proof. The new normalization removes extra probe permission; it cannot reconstruct the omitted `Bs/Cs` witness.
6. The failure is treated as a permitted rejection, allowing successful fallback.

The supplied ownership log confirms successful resolution where the test requires an error. The reviewer independently traced why that result violates the contract.

**Impact:** A malformed expansion becomes a successful specialization fallback. Classification depends on which contradictory pair the canonical producer retained rather than all mandatory fixed contradictions. This is a concrete correctness defect, rated P2.

**ARCHITECTURAL ROOT — representation adequacy:** For the same meaningful lengths `As=1`, `Bs=1`, `Cs=2`, consider caller ownership:

| Candidate-dependent lengths | Required classification |
|---|---|
| `As` only | Hard: fixed `Bs/Cs` contradict |
| `Bs` only | Hard: fixed `As/Cs` contradict |
| `Cs` only | Soft: changing `Cs` can repair both contradictions |
| `As` and `Bs` | Soft: changing both can repair the expansion |

Writing dependency booleans as `a`, `b`, `c`, these cases require `(a OR c) AND (b OR c)`. A fixed selected pair supplies only one disjunction. Joining all pair evidence supplies `a OR b OR c`, which also incorrectly softens the first two rows. Existing evidence joins and recipe sets union causes; they do not retain the alternative-witness structure needed by this classification.

Consequently, choosing another pair, joining more tokens or adjusting permission normalization cannot generally repair the current canonical payload. Adding caller permission to producer identity or rerunning its body would violate the sharing/authoritative-execution requirements.

**Required correction:** After the operator’s redesign-or-accept decision, retain caller-independent contradiction structure, or an equivalent sufficient constraint representation, until caller projection can identify a hard fixed contradiction or establish permitted dependence. Preserve shared producers, D-25, genuine-dependent rejection and existing growth bounds. This need not enumerate every pair or redesign the scheduler, but it does change the shared failure-proof contract.

**Closure/regression tests:** Preserve the current failing test and add the ownership table above with identical semantic alias bindings, both caller orders and warm repeats. Include all pack permutations, direct/named/nested aliases, ordinary/indexed expansions, genuine-dependent controls, healthy recovery and existing sharing/growth gates. Require one canonical body producer across callers. Review must assess the revised representation before this finding closes.

## 2. Invariant analysis

- **Depth closure holds:** Contextual depth crosses the expression/source bridge; new applications advance it; completed reuse precedes charging. Strict regressions and supplied evidence retain original Code closure.
- **Canonical identity holds:** Alias declaration and meaningful environment define the producer. Current caller permissions remain outside its identity.
- **Canonical failure sufficiency fails:** Sharing a producer is correct only if its retained failure supports every permitted caller interpretation. P2-2 demonstrates insufficient retained information.
- **Two-pack normalization works within its coverage:** Current projection no longer equates every nonclosed recipe with parent permission. Supplied direct/nested alias controls pass. They do not exercise alternative contradiction ownership.
- **Genuine-dependent behavior remains necessary:** The passing `transparent_aliases_retain_genuine_candidate_zip_permission` control rules out making every aliased mismatch hard.
- **D-25 remains necessary:** The enclosing-binding regression preserves transparent member-alias causes while denying unrelated inner-formal permission. Removing these causes would regress accepted behavior.
- **Visibility remains separate:** `member_identity` checks private/public-surface access before returning member identity. No current correction bypasses that check.
- **Sibling recovery remains intact in inspected paths:** Pending binder failures return through common recovery; completed expansions are retained; subsequent mandatory hard failures override a soft one.
- **Source boundaries:** Current changed control-flow bodies are braced; no conditional attribute on an individual unbraced declaration was introduced. No lint was executed by this reviewer.

## 3. Risks and next action

No current full passing matrix is claimed, and the preserved ownership regression is red. Prior passing matrices do not supersede that evidence.

The single next action is to **stop the remediation lane and present redesign-or-accept to the operator**. The [review-loop skill](/Users/owebeeone/.claude/skills/review-loop/SKILL.md), Step 5.6, states: “A third round confined to non-architectural corrections is permitted; any architectural root cause found in it triggers the cap.” P2-2 establishes that condition. Another implementation patch is not authorized by this review, and this object remains NO-GO.
