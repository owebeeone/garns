# Resolver Scheduler Phase Two — STATE-AXIS REVIEW

**Review object:** GARNS diff `6d820a6..674441f6be519c1d1659651f10f5acff3aae4a0b`; controlling document `garns/dev-docs/Resolver-Scheduler-Phase2.md`, status “implementation and verification complete; independent review loop not run.”
**Baseline:** Workspace `/Volumes/projects/limbo/garns-wz-resolver-unification`: root `c68813c18a825580a1cc6f2fcd04933652a15f68`; GARNS `674441f6be519c1d1659651f10f5acff3aae4a0b`; Taut `5b5280ec472e891b34b10029647c6cb0fb90a40a`. Sources read directly from the unchanged tracked checkout and through `git diff`.
**Date:** 3 November 2026
**Axis:** Scheduler state, causal permissions, pending results, failure recovery, shared producers and publication. Independent, adversarial, read-only. The other axis runs in parallel; nothing here relies on it. Filed verbatim by the lane owner.

**Verdict: NO-GO** — two P2 findings block. I pre-commit to GO on a revision that resolves P2-1 and P2-2 as specified, provided the affected checks pass and no new blocking defect appears.

---

## 0. Evidence base

Verified all three HEADs at the beginning and end; all matched the exact tuple. Initial status was clean. Final GARNS status contained only the authorized untracked review package and generated prompts. No implementation writes, builds or tests were performed.

Read:

- Root `AGENTS.md`, `AGENTS_GWZ.md`, `garns/AGENTS.md`, and the review-loop skill.
- `Resolver-Scheduler-Phase2.md` in full.
- `RustResolver-CausalContract.md`, particularly principles, decision records, G6AU amendments and D-28.
- Relevant cells in `RustResolver-CausalContract-Cells.md`, including T-L008 and T-L016–T-L021.
- Qualified operator decisions D-16, D-17, D-20, D-24, D-25 and D-28 in `RustResolver-DecisionRequests.md`.
- Current migration status, authorized boundary and historical inventory in `RustResolver-MigrationBacklog.md`.
- Diff statistics and focused diffs for application binding and pending application binding.
- `retained_selection/source_alias.rs` in full; `source_task.rs`, including request identity, depth accounting, memo publication, symbol/member resolution and cycle adaptation.
- `retained_selection/source_uses.rs`, application, builtin, recovery, indexed, scalar and description paths.
- `retained_selection/tasks.rs`, including ordered formal/default work, replay joins, guards and candidate reduction.
- `retained_selection.rs`, particularly cache eligibility, runtime closure/retirement, ambient-state restoration and selection publication.
- `source_contract.rs`, `source_binding_task.rs`, source registration, `guard_projection.rs`, retained frames and relevant candidate/requirement code.
- `scheduler_aliases.rs` and `scheduler_pending.rs`.
- Recorded Rust results in `/tmp/garns-phase2-isolated-final.log`, and both Python verification logs. These record the supplied passing suite evidence; I did not rerun it.

The findings below are source-trace counterexamples, not executed reproductions.

## Problem, requirement provenance, and scope

The operator authorized moving Rust resolver operations onto the existing scheduler, repairing remaining contract violations, and retiring superseded evaluators and caches. The concrete problems include duplicate semantic work, caller-dependent evidence contaminating shared results, unresolved guards exposing definitive bodies, and dependent failures hiding independent errors.

The reviewed implementation remains within the stated editable components: GARNS native resolver and supporting tests/evidence. The diff does not change Taut, parser/grammar, dependency manifests or the Python application switch. Those components remain reference-only. No dependency or infrastructure change is presented as a prerequisite, so no supported-route feasibility exception is needed.

Reusing the existing scheduler is supported by the implementation and recorded test evidence. Local repairs to the two causal defects below are available within the authorized resolver boundary; neither requires widening scope or restoring the old evaluator.

Both findings concern existing contract requirements expressly included in phase two. They are not requests for phase-three integration, release work or optional optimization. Historical evaluator behavior does not excuse them: the accepted contract requires mandatory independent-sibling validation and decisive-input evidence.

## 1. Findings

### [P2-1] Expansion recovery skips mandatory sibling expansions

**Location:** `native/resolver/src/templates/retained_selection/source_uses/application.rs:814–823` and `:865–900`, especially the unconditional skip at `:881–882`.

**Violated invariant:** A dependent rejection must not hide an independent hard error in another mandatory argument. The causal contract §1, D-24 and cells T-L017/T-L019 explicitly include expansion siblings.

**Credible reproduction:**

```garns
module Empty {}
module Bag[...Items] {}
module Pair[module X, type Y] {}

module Select[...Items] {
    public alias Result=Text
}
specialize[...Items] module Select[Items...]
requires supports(
    Bag[Items.Missing..., Pair[Items, Empty.Missing]...]
) {
    public alias Result=Integer
}

module Test {
    public alias A=Select[Empty].Result
}
```

Source-trace sequence:

1. Both expansion patterns name `Items`; their shape-planning passes succeed.
2. Formation of `Items.Missing...` fails on the supplied `Empty` element. Its E_MEMBER depends on the candidate input and can reject softly.
3. `bind` invokes `check_expansion_siblings`.
4. That helper skips **every** `pack_expansion`, including `Pair[Items, Empty.Missing]...`.
5. Consequently, the independently written `Empty.Missing` is never formed. The original dependent failure escapes, allowing primary fallback to `Text`.

The required result is hard E_MEMBER from `Empty.Missing`. That expression has no dependence on the substituted element. Making the second expansion the first one exposes the hard error, demonstrating that the current schedule can change semantic classification.

**Impact:** An invalid program can produce a successful fallback result. Completed selection/query caching can preserve that incorrect result on warm queries.

**Required correction:** After a soft expansion failure, continue validating other independently formable expansion siblings through the scheduler, as well as ordinary arguments. Preserve the original dependent failure unless a mandatory hard failure is found. Reuse completed work rather than restarting successful expansion prefixes.

**Closure test:** Add the fixture above with both expansion orders and cold/warm repeats. Both must report the independent E_MEMBER. Include a control where all expansion failures are genuinely dependent and fallback remains valid, followed by a healthy query proving cleanup.

### [P2-2] Zip-length failures borrow permission from unrelated packs

**Location:** `native/resolver/src/templates/expansion_uses.rs:63–103`, especially joining all shape evidence at `:96` and assigning it to any mismatch at `:99–103`; paired with `resolve.rs:501–520`.

**Violated invariant:** Only decisive input properties may supply rejection permission. Two independently fixed unequal lengths must remain hard even beside a third candidate-dependent pack. This exact contrast is stated in causal-contract cells T-L018 and T-L020 and follows the accepted §1 principle.

**Credible reproduction:**

```garns
module Triple[value A:Integer, value B:Integer, value C:Integer] {}
module Bag[...Items] {}

module Outer[...As] {
    public module Inner[...Bs] {
        public module Pick[...Cs] {
            public alias Result=Text
        }
        specialize[...Cs] module Pick[Cs...]
        requires supports(Bag[Triple[As, Bs, Cs]...]) {
            public alias Result=Integer
        }
    }
}

module Test {
    public alias A=Outer[1].Inner[1,2].Pick[3].Result
}
```

Source-trace sequence:

1. In `Pick`’s candidate context, lexical `As` and `Bs` have immutable lengths one and two. Changing `Cs` cannot make them equal.
2. The corrected permission-owner machinery appropriately withholds `Pick`’s permission from those lexical bindings.
3. `Cs` is a candidate input, so its shape evidence carries the candidate token.
4. `expansion_bindings_partial_use` joins the shape evidence of **all three** packs before checking lengths.
5. `check_expansion_lengths` detects unequal lengths, but returns no decisive pair or corresponding evidence.
6. The caller attaches the aggregate evidence containing `Cs`’s token to E_PACK_LENGTH_MISMATCH. The guard can therefore reject softly and expose primary fallback.

The required outcome is hard E_PACK_LENGTH_MISMATCH: the incompatible `As` and `Bs` lengths establish failure regardless of `Cs`.

**Impact:** Adding an irrelevant candidate-dependent pack can turn an independent hard error into successful fallback. Caller permission isolation is undermined despite the new lexical-owner restriction.

**Required correction:** Preserve a decisive mismatch witness and its shape evidence. An established contradiction among inputs without the current candidate’s permission must not acquire permission from another pack. Retain aggregate shape evidence separately where a successful or pending expansion actually needs it.

**Closure test:** Add the three-pack fixture with different `Cs` lengths, reordered pack occurrences, and cold/warm query orders. All variants must remain hard. Retain a contrasting two-pack case whose mismatch genuinely depends on the candidate input and must reject softly. Exercise both ordinary expansion and indexed-expansion consumers of the shared planner.

## 2. Invariant analysis

The following attacks did not establish additional defects:

- **Alias fan-in and identity:** Alias requests canonicalize to declaration syntax and semantic environment. Caller tokens and sites remain in consumers, not alias producer identity. Existing tests distinguish equal and unequal bindings and assert body reuse.
- **Visibility isolation:** Member visibility is checked before requesting the symbol/alias producer. The implementation and both-order tests prevent a cached authorized result from granting outside access.
- **D-25 transparency:** Alias records retain structured results and input-relative proofs. Projection composes those proofs into the current caller, while candidate permission ownership separates lexical dependencies from that candidate’s own actuals.
- **Pending versus waiting:** Runtime waits remain unfinished work. Completed semantic pending results retain immutable environment identities; concrete bindings produce different keys. The application completion path explicitly prevents a pending selection from exposing primary members.
- **Cycle termination and cleanup:** Mixed source/selection SCCs receive typed failure outputs with an authored origin. Runtime closure retires work, and `run_graph` restores saved ambient planning state. Alias-cycle tests include a subsequent healthy query.
- **Resource publication:** Source memo publication excludes resource/internal errors; alias result records use the same exclusions. Completed source memo lookup precedes depth enforcement.
- **Lazy proof projection:** Marker tables are restored after abstraction results, and lazy alias environments defer captured-binding projection. Closed-result shortcuts preserve structural bindings rather than treating aggregate closed evidence as proof that every captured binding is closed.
- **Ordinary hard siblings:** Scalar lists/operators and the new builtin operand loop continue after permitted failures. The blocking gap is expansion recovery, where the same discipline is incomplete.

This resolver state is process-local. The reviewed diff adds no filesystem durability protocol or restart-persistent state; crash-between-writes analysis therefore does not identify an additional transition surface.

## 3. Risks and next action

The recorded 503-test Rust run and Python graph checks provide substantial regression evidence, but neither counterexample is represented by the inspected new tests. Source-only review cannot certify the exact parsed fixture diagnostics; that is the focused remediation gate.

The next action is one bounded resolver patch addressing P2-1 and P2-2, with the specified cold/warm, ordering and healthy-query controls, followed by State-axis re-review at a newly settled tuple.
