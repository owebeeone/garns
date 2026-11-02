# Resolver Scheduler Phase Two — STATE-AXIS REVIEW

**Review object:** GARNS aggregate diff `6d820a6..426088e95a7b5f794337e834dbdcbfddf1d90fff`, including correction `5fe2d0a..426088e`. Controlling document: `garns/dev-docs/Resolver-Scheduler-Phase2.md`, status independent closure and combined verification pending.  
**Baseline:** Workspace `/Volumes/projects/limbo/garns-wz-resolver-unification`: root `355b4c86cdbe548f6870a277b9d3dc6dce9e76db`; GARNS `426088e95a7b5f794337e834dbdcbfddf1d90fff`; Taut `5b5280ec472e891b34b10029647c6cb0fb90a40a`. Sources read from the tracked checkout and committed Git diffs.  
**Date:** 3 November 2026  
**Axis:** Scheduler state, caller permissions, pending binding, shared producers, failure recovery and publication. Independent, adversarial, read-only. The other axis runs in parallel; nothing here relies on it. Filed verbatim by the lane owner.

**Verdict: NO-GO** — one P2 remains open: State P2-2 is incompletely repaired across canonical alias production and caller projection.

---

## Prior-finding closure table

| ID | Disposition claimed | Verified on corrected tree | Status |
|---|---|---|---|
| State P2-1 | Validate independently formable mandatory siblings after soft failures, including pending application binding; retain completed expansions. | The common boundary at `application.rs:798–832` receives every error returned by pending binding. Prefix, driver, finish and suffix failures all cross it. Recovery checks concrete expansions and ordinary arguments, skips unknown expansions and completed successes, and preserves hard-over-soft precedence. Original and pending regression tests pass in the inspected focused log. | **Closed** |
| State P2-2 | Preserve decisive unequal-length evidence while restoring legitimate lexical support decoration. | The original inlined ordinary/indexed three-pack fixtures and dependent controls pass. Successful aggregate shape remains unchanged. However, canonical aliases evaluate without a candidate permission owner and project their mismatch evidence through the restored decorated environment, bypassing the new normalization. Counterexample below. | **Reopened: incomplete closure** |

This replacement reviewer independently retraced the inherited counterexamples. No tests or builds were run during this review; closure verification combines source inspection with the supplied executed logs.

## Changed-range analysis

The executable correction in `5fe2d0a..426088e` changes six source files and one synthetic regression file:

- Pending binding now shares its completed-expansion map with its caller and returns all failures through the common sibling-recovery boundary.
- Successful prefix expansions remain recorded after reuse; suffix expansion successes are recorded too.
- General probe-environment decoration is restored in both argument preparation and direct source probing.
- Zip planning normalizes each pack’s failure evidence separately, removes only the nested probe token, and restores that permission when the witness contains the enclosing candidate token.
- Pairwise mismatch selection remains separate from successful aggregate shape.
- The new pending regression covers all six argument permutations, expansion and ordinary hard siblings, dependent-only controls, bound/unbound outer packs, warm repeats and healthy-query recovery.

Other changed files are review and implementation records. No unrelated implementation expansion was found.

The finding below is a newly exposed path of inherited State P2-2: candidate-independent zip failure evidence can still acquire rejection permission. It is **incomplete remediation of that root**, rather than an identified NEW ARCHITECTURAL root. This report does not authorize further architectural iteration beyond the review-loop cap.

## 0. Evidence base

All three HEADs matched the required tuple at the beginning and end. Root status was clean; GARNS status showed only the authorized untracked round-three prompts. No files were written.

Read applicable root/member instructions, the review-loop skill, the controlling phase-two document, both State reports, both remediation plans, relevant causal-contract principles and cells T-L008/T-L009/T-L016–T-L021, D-17/D-24/D-25, and migration scope records. No current other-axis report was read.

Principal source inspection:

- `retained_selection/source_uses/application.rs:667–960,963–1206`: expansion planning, pending wrapper, mandatory sibling recovery, driver and finish.
- `retained_selection/source_uses/application/pending.rs:8–129`: every pending-binding exit and completed-expansion reuse.
- `expansion_uses.rs:21–206`: token normalization, pairwise contradiction selection and successful shape preservation.
- `guard_projection.rs:31–176`: projection seeds, lexical bindings and candidate permission ownership.
- `retained_selection/argument_task.rs:25–147` and `source_uses.rs:616–657`: restored probe decoration and failure classification.
- `retained_selection/source_alias.rs:19–258`: canonical producer identity, failure storage and caller-relative proof projection.
- `retained_value_frames.rs:21–49`, `guard_proofs.rs:512–598`, and `retained_support_composition.rs:15–19,57–130,356–399`: canonical alias frames and proof composition.
- `retained_selection/source_task.rs:84–310`, `retained_support.rs:387–435`, and runtime retirement/restoration in `retained_selection.rs:415–630`.
- `scheduler_review_regressions.rs:1–257`, `scheduler_pending.rs`, `scheduler_aliases.rs`, and relevant unchanged lexical-support controls.

Executed evidence inspected:

- `/tmp/garns-phase2-review-pending-baseline.log`: the pending fixture fails at `5fe2d0a` because it receives successful fallback.
- `/tmp/garns-phase2-review-round2-focused.log`: five support-edge, ten structural-path and six review-regression tests pass. The nested subprocess result is not counted twice.
- `/tmp/garns-phase2-review-all-final.log`: the first-correction combined run failed three existing tests across two targets.
- `/tmp/garns-phase2-review-depth-counterfactual.log`: the depth regression fails when the source-depth reset is restored.
- `/tmp/garns-phase2-review-round2-frozen.json`: inspected the supplied frozen-source record.
- `/tmp/garns-phase2-review-round2-all.log`: still incomplete when inspected; completed targets had passed. No completed full-matrix or exit-zero claim is made.

Earlier rebuilt-wheel evidence belongs to the original checkpoint, not this correction.

## Problem, requirement provenance, and scope

The operator authorized moving Rust resolver operations onto the existing scheduler, repairing remaining causal-contract violations, and removing superseded evaluators and duplicate caches. Shared semantic producers must preserve caller-relative permissions; independent failures must remain hard; pending work must not hide independently formable mandatory errors.

The reviewed changes stay within GARNS native resolver/scheduler work, synthetic tests and migration evidence. Taut, parser, grammar, dependencies, release and the phase-three Python application switch remain reference-only. No dependency or infrastructure change is introduced as a prerequisite.

The existing scheduler is a supported implementation route, evidenced by the source and passing focused gates. Pending recovery is repaired locally. The remaining problem concerns permission classification across the already-authorized canonical alias boundary; it does not establish a need for dependency changes, restored legacy evaluation or broader scope. No optional external shortcoming is treated as a blocker.

## 1. Findings

### [P2-2] Canonical alias failures bypass zip-witness permission normalization

**Location:** `native/resolver/src/templates/expansion_uses.rs:31–37`; `retained_selection/source_alias.rs:55–73,174–184,225–254`; `retained_value_frames.rs:28–37`. Related restored decoration: `retained_selection/source_uses.rs:624–632`.

**Violated invariant:** A contradiction between two independently fixed lexical pack lengths must remain hard. Naming the same expression with a transparent alias must not grant permission absent from the decisive inputs. This follows causal-contract §1, cells T-L018/T-L020 and D-25’s requirement that a permitted failure genuinely depend on the enclosing candidate’s input.

**Source-trace counterexample:**

```garns
module Pair[value A:Integer, value B:Integer] {}
module Bag[...Items] {}

module Outer[...As] {
    public module Inner[...Bs] {
        public alias Broken=Bag[Pair[As, Bs]...]

        public module Pick[...Cs] {
            public alias Result=Text
        }
        specialize[...Cs] module Pick[Cs...]
        requires supports(Broken) {
            public alias Result=Integer
        }
    }
}

module Test {
    public alias A=Outer[1].Inner[1,2].Pick[3].Result
    public alias Good=Text
}
```

`As` and `Bs` have fixed unequal lengths. Changing `Pick`’s `Cs` cannot repair them. The required outcome is hard `E_PACK_LENGTH_MISMATCH`.

The corrected-tree sequence is:

1. `supports(Broken)` opens a nested probe and decorates the candidate’s inherited use environment (`source_uses.rs:624–632`).
2. `Broken` joins its canonical alias producer. That producer creates a fresh `retained_evaluation_frame` (`source_alias.rs:55–73`).
3. Such a frame uses `ProjectionSeed::new`, whose `permission_owner` is `None` (`retained_value_frames.rs:28–37`; `guard_projection.rs:50–59`).
4. The zip planner detects the unequal `As`/`Bs` lengths, but `expansion_failure_shape` returns unchanged evidence for a seed without a permission owner (`expansion_uses.rs:31–37`). Its stored failure retains input-relative shape recipes for those lexical packs.
5. Alias consumption projects that failure through the caller’s decorated environment (`source_alias.rs:174–184,225–240`). The shape inputs therefore carry the nested probe token. Composition reports dependence; the projection also attaches the parent seed token to a nonclosed rebased recipe (`:242–254`).
6. No zip-witness normalization occurs after this projection. The permitted mismatch code now contains the probe token, so `scalar::soft` accepts it and `supports` becomes false (`scalar.rs:21–30`; `source_uses.rs:649–657`).
7. The specialization can reject and expose primary `Text`, concealing the independent contradiction.

Inlining `Bag[Pair[As, Bs]...]` directly in the requirement reaches the new candidate-owned normalization and stays hard. Introducing the transparent alias changes classification.

**Impact:** An invalid program can resolve successfully, and completed selection/alias reuse can retain the incorrect fallback. The passing inlined ordinary/indexed fixtures do not cover this producer/projection boundary.

**Required correction:** Preserve the distinction between decisive zip dependence and probe decoration through canonical alias storage and caller projection. Evaluate rejection permission from the decisive inputs under the enclosing candidate’s ownership after projection, without broadly suppressing legitimate supplied lexical support inputs or D-25-dependent alias failures.

**Closure test:** Add the fixture above with direct/inlined and aliased forms, unequal lexical lengths in both orders, several `Cs` lengths, ordinary/indexed expansion variants, cold/warm query orders and healthy-query recovery. Require hard `E_PACK_LENGTH_MISMATCH`. Retain an alias control where a decisive length genuinely comes from the current candidate and fallback is valid, plus the existing lexical-support and D-25 controls.

**Classification:** Inherited State P2-2 remains incompletely repaired across aliases. This is a source-trace counterexample, not an executed reproduction.

## 2. Invariant analysis

- **Pending recovery:** Prefix expansion, driver, finish and suffix failures all return to `application.rs:817–830`. Hard original failures remain unchanged. Soft failures trigger mandatory sibling formation; later hard errors supersede them. Unknown expansions remain symbolic. Completed successful expansions are retained and skipped during recovery.
- **Direct zip failures:** Pairwise evidence prevents an irrelevant third candidate pack from softening a fixed contradiction. Token normalization preserves recipe markers and other tokens. Successful aggregate shape and forwarded pack uses retain their original evidence.
- **Lexical support compatibility:** Restoring general decoration repairs the three recorded first-correction regressions; their unchanged focused targets pass. The defect is that zip-specific classification does not survive an alias boundary.
- **Shared producers and visibility:** Alias identity remains declaration plus meaningful immutable bindings. Visibility checks precede producer use; existing both-order tests exercise authorized and denied callers.
- **Resource recovery:** Resource/internal alias failures are excluded from publication. Source memo lookup precedes depth enforcement. Support failures mark contextual work incomplete, and runtime closure restores ambient planning state.
- **Pending identity and cycles:** Pending results retain immutable environments; concrete bindings obtain separate keys. Closed runtime retirement produces typed failures and leaves healthy queries usable.

The reviewed state is process-local. No filesystem durability or restart-persistent protocol is introduced.

## 3. Risks and next action

The final combined gate remains incomplete in the inspected evidence, and no corrected-wheel verification is claimed. Those limitations do not establish another source defect.

The next action is to record the incomplete State P2-2 disposition and reproduce the alias counterexample before proposing its bounded correction. Acceptance remains blocked by that finding and still requires the owner’s completed exit-zero combined gate.
