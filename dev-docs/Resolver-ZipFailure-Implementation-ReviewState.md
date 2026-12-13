# Canonical zip-failure implementation — STATE-AXIS REVIEW

**Review object:** GARNS `367a4d9feb396d6dc265438c53aa938df3f20080..651d55baceafe39455a99c0c57a3891202ae17cf`; controlling DRAFT `dev-docs/Resolver-ZipFailure-Implementation.md`, status in progress.  
**Baseline:** Workspace `/Volumes/projects/limbo/garns-wz-resolver-unification` at `d615e699200b62af5b6a03743b55b05c94868a2e`; GARNS at `651d55baceafe39455a99c0c57a3891202ae17cf`; reference-only Taut at `5b5280ec472e891b34b10029647c6cb0fb90a40a`. Sources read from the tracked checkout and committed diff.  
**Date:** 3 November 2026  
**Axis:** State: canonical failure retention, caller permissions, publication, pending and sibling recovery, resource failure and reuse. Independent, adversarial, read-only. The other axis runs in parallel; nothing here relies on it. Filed verbatim by the lane owner.

**Verdict: NO-GO** — one P2 finding blocks. Complete constraints for one zip operation do not preserve a second mandatory zip failure discarded during canonical sibling recovery.

---

## 0. Evidence base

All three HEADs matched the required tuple at review start and end. Final root and Taut status were clean. GARNS contained only the two authorized untracked implementation prompt files. No files were written, no builds were run, and no Git state was changed. No current peer report was consulted.

Read:

- Applicable root/member instructions and `/Users/owebeeone/.claude/skills/review-loop/SKILL.md`.
- `Resolver-ZipFailure-Implementation.md`, accepted `Resolver-ZipFailure-Design.md` and its accepted verdict.
- `RustResolver-CausalContract.md`, including the principle, authoritative-cause rules and D-28 amendment; qualified D-17/D-24/D-25.
- Prior stopped implementation reports `Resolver-Scheduler-Phase2-ReviewCode-4.md` and `Resolver-Scheduler-Phase2-ReviewState-4.md`.
- `Resolver-ZipFailure-Findings.md`.
- The changed implementation and supporting source paths, principally:
  - `templates/zip_failures.rs:14–223` and its three unit tests.
  - `templates/expansion_uses.rs:51–121`.
  - `templates/guard_projection.rs:31–59,157–177`.
  - `templates/guard_proofs.rs:512–625`.
  - `templates/retained_selection/source_alias.rs:14–234,247–310`.
  - `templates/retained_selection/source_uses/application.rs:668–960`.
  - `templates/source_binding.rs:748–941,951–1054`.
  - Retained value, scalar, description, support, candidate and source-task adapters.
  - `scheduler_review_regressions.rs`, `scheduler_aliases.rs` and existing growth/resource controls.

Paths above are relative to `native/resolver/src/` unless identified as test files.

The sole authorized execution was:

```text
native/target/debug/deps/scheduler_review_regressions-dd4e8cd659ba801e \
  alias_zip_witness_must_survive_different_caller_input_ownership \
  --exact --test-threads=1
```

Result: **1 passed, 0 failed, 9 filtered out**. The test's actual hard-error assertion, repeated query and intervening healthy-query assertions all executed successfully.

`/tmp/zip-unit4.log` reports all three new zip unit tests passing. The current `/tmp/zip-all.log` remained incomplete at final inspection: completed suites through `g6au_nested_supports_growth` reported no failures, and `g6au_nested_supports_resources` had started. This is not evidence that the entire resolver, graph, scheduler or timing matrix passed.

## Problem, requirement provenance, and scope

The operator explicitly authorized implementing the reviewed fix. The requested outcome is correct caller-relative classification of canonical zip failures without losing concrete length contradictions, duplicating semantic producers, weakening resource/growth limits or changing public interfaces.

The original observed failure involved lengths `(1,1,2)`: retaining only one contradictory pair allowed a caller-dependent participant to conceal another fixed contradiction. The accepted causal contract independently requires fixed errors to remain hard and mandatory siblings to be validated. Qualified D-17 governs known failures alongside pending operands; D-24 retains independent-sibling validation; D-25 preserves transparent member-alias causes.

Authorized changes are GARNS resolver internals, synthetic tests, developer evidence and GWZ checkpoint metadata. Taut, parser, grammar, values semantics, dependencies, public APIs and graph JSON remain reference-only. The reviewed diff respects that component boundary. No dependency or infrastructure change is asserted as necessary.

The existing scheduler supports the original regression and the counterexample below through ordinary aliases and expansion arguments. The separate unsupported standalone supports-valued alias route is not involved. Its recorded limitation remains an outside-scope follow-up, not a prerequisite.

Retaining all facts for one failed operation is necessary and repairs the original case. However, a localized single-operation representation cannot recover another failed mandatory operation once sibling recovery has discarded it. Finding P2-1 concerns that supported carrier loss, within the authorized zip repair and unchanged sibling requirement.

## 1. Findings

### [P2-1] Canonical sibling recovery discards a zip failure that becomes hard for the caller

**Location:** `native/resolver/src/templates/retained_selection/source_uses/application.rs:774–792,898–960`, particularly the later-failure classification and discard at `955–959`. Supporting canonical context: `guard_projection.rs:157–177`; publication and consumption: `retained_selection/source_alias.rs:68–71,104–133,206–212`.

**Violated invariant:** Mandatory independent errors must remain hard after transparent canonical forwarding. A canonical producer cannot discard a failed mandatory check merely because its ownerless abstraction frame temporarily grants producer-token dependence to every input.

**Reproduction:**

```garns
module Pair[value A:Integer,value B:Integer] {}
module Bag[...Items] {}

module Outer[...As] {
    public module Inner[...Bs] {
        public alias Broken[...Cs] =
            Bag[Pair[As,Cs]..., Pair[As,Bs]...]
    }
}

module Pick[...Xs] {
    public alias Result=Text
}
specialize[...Xs] module Pick[Xs...]
requires supports(Outer[1].Inner[1,2].Broken[Xs...]) {
    public alias Result=Integer
}

module Test {
    public alias A=Pick[2,3].Result
    public alias Good=Text
}
```

Required result for `A`: hard `E_PACK_LENGTH_MISMATCH`. Changing `Xs` can repair the first expansion, but cannot reconcile the second expansion's fixed lengths `As=1` and `Bs=2`.

This new fixture was not executed because the review command allowlist permits only the original regression. The following source-level state sequence establishes the failure path:

1. `source_alias::produce` evaluates `Broken` in a fresh canonical frame with `permission_owner=None` and zip forwarding enabled.
2. `projected_facet` gives canonical input shapes their distinct markers and the producer token when `permission_owner` is absent. This includes `As`, `Bs` and `Cs`; it does not yet represent the eventual caller's ownership.
3. The initial expansion scan in `bind` finds the `As/Cs` mismatch. Its complete two-fact Zip cause is retained.
4. Before returning that error, `bind` calls `check_expansion_siblings`.
5. Sibling recovery inspects `Pair[As,Bs]...` and obtains a second Zip cause containing the fixed contradiction.
6. Both causes appear rejectable against the canonical producer token. At `application.rs:955–959`, the later cause is discarded because `scalar::soft` returns true. The helper returns `Ok(())`, and `bind` returns only the original `As/Cs` failure.
7. The canonical alias record therefore stores only the first operation's recipe.
8. At the actual caller, projection correctly identifies `As` as fixed and `Cs` as candidate-dependent. The new classifier correctly permits rejection for that retained operation.
9. The discarded `As/Bs` operation is unavailable for caller-relative classification. The enclosing probe can return false and expose `Pick`'s successful fallback despite the mandatory fixed contradiction.

Reversing the written expansions retains the fixed contradiction first and changes the disposition. The result therefore depends on which failed sibling is retained.

**Impact:** A supported alias can hide a fixed zip contradiction and resolve successfully. The new representation is sufficient for each individual zip operation but is lost across canonical mandatory-sibling recovery.

**Required correction:** Preserve caller-independent failed mandatory checks through canonical forwarding until the owning caller can classify them. Keep separate operation identities and causes; do not flatten their evidence into a union or permanently classify them in the ownerless canonical frame. Preserve one semantic producer, pending behavior, hard-boundary rules and existing resource/growth bounds. Audit the analogous binder recovery paths for the same discard rule.

This is a representation/publication root, not a missing token-normalization adjustment.

**Closure/regression test:** Add the synthetic case above and its reversed expansion order. Require hard `E_PACK_LENGTH_MISMATCH`, cold/warm repeats, both failing/healthy query orders and healthy recovery. Add a contrasting caller where both failed operations are genuinely eligible for rejection. Include partial-pending siblings and assert canonical producer reuse. Preserve the original ownership regression and existing independent-sibling, D-25, lexical-support, resource and growth controls.

## 2. Invariant analysis

| Invariant attacked | Result |
| --- | --- |
| Original `(1,1,2)` ownership regression | **Closed for its actual assertion.** Independently executed unchanged and passed, including repeat and healthy-query assertions. |
| Complete facts for one diagnosed zip | Held in inspection. `expansion_bindings_partial_use` records every inspected concrete pack length and its Shape evidence. |
| Runtime/canonical type separation | Held. `ZipUseId` and `ZipRecipeId` are distinct; alias cached causes cannot directly store a runtime Zip ID. |
| Caller-independent canonical identity | Held in the inspected path. Alias declaration and immutable semantic environment remain the producer key. Caller permissions enter projection views. |
| Caller-relative classification | Held for a retained operation. The classifier compares fixed lengths under the seed permission basis before restoring probe permission. All eight masks and reverse order are covered by the supplied passing unit log. |
| Projection cache identity | Held in inspection. Fact caches use runtime view ID plus fact index; rebased proof caches use recipe-view ID plus fact index. No global constraint-only disposition cache was found. |
| Aborted projection and retry | No new defect found. Successful immutable facts may remain cached; failed projection does not publish a completed classification. Marker maps are restored before propagating abstraction errors. The supplied unit log covers failure, retry and a healthy query. |
| Mandatory sibling preservation | **Fails under canonical forwarding: P2-1.** Checking siblings without retaining their caller-relative failure obligations is insufficient. |
| Pending/depth roots | Original mechanisms remain present. Known lengths are checked before pending binding; no unknown pack is fabricated as empty. Contextual source depth and resource retirement were not weakened by this diff. This is source verification, not a claim that the unfinished full suite passed. |
| D-25 and private access | Existing transparent alias and visibility controls remain present; explicit nominal/body closures remain explicit. No additional bypass was established. |
| Work accounting | New view creation, fact traversal and classification increment evidence work; existing proof services retain their counters. The supplied unit evidence covers 64/256 deferred depth under the unchanged 4.5x bound. It does not establish completion of every required growth/timing gate. |
| Persistence/crash surface | The changed state is session-local. No filesystem durability or process-restart protocol was introduced. |

## 3. Risks and next action

The original single-operation ownership defect is repaired, but that does not establish lossless transport of all mandatory failed operations. P2-1 must be resolved and independently rechecked before acceptance.

The full current-tree suite was still running. Its eventual growth, resource and graph results remain required evidence; neither this report nor the partial log establishes those gates as passed.

The next action is to file and remediate P2-1 within the authorized GARNS boundary, then return the corrected settled tuple and its regression evidence for review. No push, release, dependency change or additional scheduler route is authorized by this verdict.
