# Resolver Scheduler Phase Two — STATE-AXIS REVIEW

**Review object:** GARNS aggregate diff `6d820a6..62b0f8271bfe62f756fa0bb1b61c5bc1ad8f1c35`, including correction `426088e..62b0f82`. Controlling document: `garns/dev-docs/Resolver-Scheduler-Phase2.md`, status NO-GO with a preserved failing ownership regression.  
**Baseline:** Workspace `/Volumes/projects/limbo/garns-wz-resolver-unification`: root `167754b832ad153a63157f6fa3f43decd9fb13da`; GARNS `62b0f8271bfe62f756fa0bb1b61c5bc1ad8f1c35`; Taut `5b5280ec472e891b34b10029647c6cb0fb90a40a`. Sources read from the tracked checkout and committed Git diffs.  
**Date:** 3 November 2026  
**Axis:** Scheduler state, shared failures, caller permissions, pending recovery and publication. Independent, adversarial, read-only. The other axis runs in parallel; nothing here relies on it. Filed verbatim by the lane owner.

**Verdict: NO-GO** — one P2 remains open: inherited State P2-2. **ARCHITECTURAL ROOT established:** canonical zip failures discard alternative contradiction evidence before caller ownership is known. The third-correction architectural stop rule applies.

---

## Prior-finding closure table

| Finding | Independent retrace and evidence | Status |
|---|---|---|
| State P2-1: expansion failures hide independent mandatory siblings | Concrete expansion errors enter `check_expansion_siblings`; every pending-binding error crosses the same boundary at `application.rs:817–830`. Recovery checks concrete expansions and ordinary arguments, preserves hard-over-soft precedence, and skips completed successes. Original and pending permutations pass in the supplied focused log. | **Closed; retained** |
| State P2-2: unrelated packs soften fixed zip contradictions | Original direct ordinary/indexed fixtures retain their independent contradictory pair. The former two-pack alias counterexample now passes, including nested wrappers. However, the three-pack canonical alias loses the fixed contradictory pair when its selected witness becomes caller-dependent. The preserved ownership regression fails. | **Open; architectural representation deficiency established** |

This fresh reviewer inherited and independently retraced all prior State findings. No tests or builds were run.

## Changed-range and root analysis

The executable correction `426088e..62b0f82` changes two implementation files and synthetic regressions:

- `expansion_failure_shape` becomes accessible to alias consumption.
- Alias failure consumption normalizes projected `E_PACK_LENGTH_MISMATCH` evidence.
- Alias proof composition grants the parent token only when composition actually depends on that token.
- Tests add direct, named and nested aliases, genuine dependent controls, and the deliberately failing caller-ownership case.

These changes repair the previous alias-decoration counterexample without suppressing legitimate lexical support. They do not repair information already discarded during canonical production.

The distinction is material: normalization can remove an incorrectly added token from a retained witness. It cannot recover a different contradiction whose input is absent from that witness. Correctness therefore requires a richer canonical failure representation, or equivalent retained constraints and a caller-relative classification operation. This need does **not** establish that shared alias producers or the scheduler must be abandoned.

## 0. Evidence base

All three HEADs matched the required tuple at the beginning and end. Final root and Taut status were clean; GARNS contained only the authorized untracked round-four prompts. No files were written.

Read applicable root/member instructions, the review-loop skill, the controlling phase-two document, all three prior State reports, remediation records 1–3, causal-contract principles and zip cells, qualified decisions D-17/D-24/D-25, and migration scope records. No current other-axis report was consulted.

Principal source evidence, with paths relative to `garns/`:

- `native/resolver/src/templates/expansion_uses.rs:21–75,105–206`: normalization, mismatch selection and discarded alternatives.
- `retained_selection/source_alias.rs:13–17,40–102,105–197,212–275`: canonical storage and caller projection.
- `reference_uses.rs:15–19`: failure payload.
- `retained_value_frames.rs:21–49`; `guard_projection.rs:31–59,83–114,157–176`: canonical seeds, input markers and permission ownership.
- `guard_proofs.rs:46–68`; `uses.rs:106–111,894–929`; `retained_support_composition.rs:50–130`: recipe/evidence representation and token-membership composition.
- `retained_selection/source_uses/application.rs:770–960` and `application/pending.rs`: pending/concrete recovery and completed-expansion reuse.
- `retained_selection/source_uses.rs:624–657`; `source_uses/scalar.rs:11–30`: probe decoration and rejection.
- `retained_selection/source_task.rs:84–153,258–301`; `retained_selection.rs:415–460,565–630`; `retained_support.rs:387–435`: resource entry, retirement and restoration.
- `native/resolver/tests/scheduler_review_regressions.rs:32–139,206–351`; `scheduler_aliases.rs:5–182`: inherited cases, ownership regression, sharing, visibility and D-25 controls.

Executed evidence inspected:

- `/tmp/garns-phase2-review-alias-baseline.log`: former alias fixture fails at `426088e`.
- `/tmp/garns-phase2-review-round3-focused.log`: 49 tests pass, including both inherited State controls, alias variants, D-25, lexical support and growth checks; nested subprocess output is not counted twice.
- `/tmp/garns-phase2-review-alias-ownership.log`: current ownership regression fails because `unwrap_err()` receives `Ok(TermId(24))`.
- `/tmp/garns-phase2-review-round2-all.log`: prior revision’s passing combined results; these do not verify the current correction or newly added ownership test.
- Original isolated Rust and Python 3.11/3.14 verification logs: historical baseline evidence only.

The known red regression was supplied to both reviewers. Its recognition is not evidence of blind convergence; the root classification below follows independent source analysis.

## Problem, requirement provenance, and scope

The operator authorized moving Rust resolver operations onto the existing scheduler, correcting remaining language-contract violations, and removing superseded evaluation paths and caches. Meaningful-binding alias sharing, caller-relative permissions, avoidance of unnecessary copying and preservation of growth limits are requirements.

The relevant accepted semantic requirement is explicit:

- Causal-contract §1 permits rejection only for actual-argument-dependent failure.
- Cells T-L018/T-L020 require two fixed unequal packs to remain hard beside an unrelated dependent pack.
- Qualified D-25 preserves transparent alias evidence but permits rejection only when failure genuinely depends on the enclosing candidate’s input.
- Qualified D-17 requires decisive evidence and boundary classification; certainty alone does not make every mismatch always hard.

Thus the failing test’s hard result is grounded in accepted requirements, independently of its assertion or the remediation plan.

Authorized editable components remain GARNS native resolver/scheduler/graph, necessary native integration, synthetic tests and migration evidence. Taut, parser, grammar, dependencies, phase-three Python application work and release remain reference-only. No dependency or infrastructure change is presented as necessary.

The existing scheduler is demonstrably usable through the inspected code and passing controls. Local token normalization was a reasonable supported remedy for the previous case and now works there. Its failure here establishes a limitation of canonical failure storage, not inability to meet the requirement through the scheduler. No external shortcoming is made a prerequisite, and this review authorizes no implementation expansion.

## 1. Findings

### [P2-2] Canonical zip failure stores one witness before caller ownership is known

**Location:** `native/resolver/src/templates/expansion_uses.rs:122–125,172–197`; `retained_selection/source_alias.rs:13–17,55–73,93–99,174–191`; `reference_uses.rs:15–19`.

**Violated invariant:** A fixed contradictory pair must remain hard regardless of another pack’s ownership, alias naming, caller order or producer reuse. A transparent alias must preserve enough information to make that classification for each caller.

**Reproduction:** The committed regression at `scheduler_review_regressions.rs:330–350` contains:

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
module Test {
    public alias A=Pick[1].Result
    public alias Good=Text
}
```

`As` derives from candidate input `Xs`; `Bs` and `Cs` have fixed lengths one and two. No change to `Xs` can reconcile `Bs` and `Cs`. Required result: hard `E_PACK_LENGTH_MISMATCH`.

**State sequence:**

1. `Broken` produces a canonical result without caller permission ownership (`source_alias.rs:55–73`; `retained_value_frames.rs:28–37`).
2. Its projected input facets carry canonical markers and the producer token (`guard_projection.rs:157–173`). `expansion_failure_shape` leaves this ownerless context unchanged.
3. The planner retains the first mismatch, here `As/Cs`. Its independent-witness preference is evaluated against the producer token, not the eventual candidate’s ownership (`expansion_uses.rs:165–197`).
4. The returned failure contains only the chosen evidence. The `Bs/Cs` contradiction is not retained as an alternative.
5. Alias consumption projects `As/Cs` through the caller. `As` genuinely derives from `Xs`, so the selected witness gains the candidate permission.
6. Post-projection normalization correctly preserves that genuine dependence. It has no retained `Bs/Cs` witness to override it.
7. `scalar::soft` accepts token membership; `supports` becomes false and selection exposes fallback instead of reporting the fixed contradiction.

The supplied execution log confirms successful resolution where the test requires an error. It aborts at the first assertion; warm and healthy-recovery assertions in this particular regression are therefore **not executed evidence**.

**Impact:** An invalid expansion can produce a successful fallback. Shared failure and selection reuse can preserve that misclassification. This is a concrete P2 semantic defect, not a coverage-only issue.

**ARCHITECTURAL ROOT:** The canonical payload is insufficient for caller-relative contradiction selection. With lengths `(1,1,2)`, there are distinct witnesses `As/Cs` and `Bs/Cs`. A caller owning only `As` still has fixed `Bs/Cs`; a caller owning only `Bs` still has fixed `As/Cs`; a caller supplying `Cs` can genuinely repair both. No single permanently chosen pair supports all those classifications.

Joining every witness also fails: evidence membership is disjunctive (`uses.rs:923–925`), so an unrelated candidate-dependent pair would again soften a fixed contradiction. For these two witnesses, permission must account for **both** pair dependencies, rather than flattening them into one union. Existing `Recipe::Join`/set composition preserves unions of causes; it does not retain the alternative-contradiction relationship and lengths required here.

The record’s input-root list cannot reconstruct that relationship safely: it identifies roots, not which roots participated in which failed zip operation. Changing pair order or adding another token filter cannot recover discarded structure.

**Required correction:** Redesign the canonical zip-failure representation to retain sufficient caller-independent contradiction structure, then classify rejection after projection. Preserve shared producer identity, genuine D-25 dependence, successful aggregate shape and existing growth limits. Equivalent compact constraints are acceptable; this finding does not require enumerating every pair or replacing the entire proof system.

**Closure test:** Preserve the red fixture and add callers sharing the same semantic alias binding while supplying different input positions. Cover hard fixed contradictions and genuinely repairable dependent mismatches, direct/nested aliases, ordinary/indexed consumers, pack ordering, cold/warm query orders, shared-body counters and healthy-query recovery. Existing sibling, lexical-support, D-25 and growth controls must remain unchanged.

**Disposition:** Inherited State P2-2 remains open. The third correction has exposed an architectural deficiency in canonical failure representation; it is not another bounded decoration omission.

## 2. Invariant analysis

- **Mandatory sibling recovery holds for inherited cases.** Pending prefix, driver, finish and suffix failures return through the common recovery boundary. Concrete siblings are formed; unknown expansions remain symbolic; completed successful expansions are reused. Supplied regressions pass.
- **Direct fixed-pair classification holds.** Where candidate ownership is already available, the planner selects an independent contradiction instead of aggregate shape. Ordinary/indexed and genuine dependent controls pass.
- **Former alias-decoration failure is repaired.** Two fixed unequal lexical packs remain hard through direct and wrapped aliases. Parent-token dependence is checked rather than inferred from any nonclosed recipe.
- **Genuine dependence remains permitted.** The alias control forwarding candidate `Cs` into a decisive pack remains soft. D-25 and lexical-support controls pass. Making all canonical mismatch failures hard would violate these requirements.
- **Sharing and visibility controls remain intact.** Alias body identity stays declaration plus immutable meaningful bindings; caller tokens remain projections. Both-order visibility and shared-failure controls pass.
- **Resource/cycle recovery shows no new defect in the inspected paths.** Completed source lookup precedes budget enforcement; contextual support failures remain incomplete; alias publication excludes resource/internal failures; runtime retirement restores saved ambient state. Cycle and growth controls pass in the supplied focused evidence.

The resolver state is process-local. This correction introduces no persistent filesystem protocol or restart-durable transition surface.

## 3. Risks and next action

There is no current full-matrix or rebuilt-wheel acceptance evidence for this correction. Earlier successful runs cannot close the preserved failing ownership case. Further failure operations may merit assessment during redesign, but no additional defect is asserted without a counterexample.

The next action is to **stop implementation in this lane and report the architectural finding for the operator’s redesign-or-accept decision**. The review-loop skill, Step 5.6, states: “A third round confined to non-architectural corrections is permitted; any architectural root cause found in it triggers the cap.” Another guard or representation patch is not authorized by this review.
