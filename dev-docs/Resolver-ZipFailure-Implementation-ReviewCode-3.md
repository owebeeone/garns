# Resolver-ZipFailure-Implementation — CODE-AXIS REVIEW

**Review object:** GARNS `367a4d9feb396d6dc265438c53aa938df3f20080..23c5bc19c33dc6d8a9c515c9c6c5a07fe153a802`; controlling document `dev-docs/Resolver-ZipFailure-Implementation.md`, status in progress, with no implementation acceptance claimed.
**Baseline:** Workspace root `/Volumes/projects/limbo/garns-wz-resolver-unification` at `3bef33aba5ca238d5c43220861be24d5c770879a`; GARNS at `23c5bc19c33dc6d8a9c515c9c6c5a07fe153a802`; reference-only Taut at `5b5280ec472e891b34b10029647c6cb0fb90a40a`. Sources read from the tracked checkout and committed Git diff.
**Date:** 3 November 2026
**Axis:** Code — architecture, interfaces, call graphs, ownership, compatibility and structured failure transport. Independent, adversarial, read-only. The other axis runs in parallel; nothing here relies on it. Filed verbatim by the lane owner.

**Verdict: GO** — zero open P0–P3 findings established. Code P2-1 closes through independent execution of its original counterexample and contrasting controls. This Code-axis verdict does **not** establish aggregate implementation acceptance: required gate evidence remains incomplete, and the prior-source broad run contains an unresolved timing failure.

---

## 0. Evidence base

This is the focused re-verdict by the same round-two Code reviewer, with context retained. It is the second remediation of this implementation object, without a review-counter reset.

Read the complete generated round-three prompt, filed round-two Code and State reports, `Resolver-ZipFailure-Implementation-RemPlan-2.md`, and the updated controlling implementation document. Retained the prior review’s applicable repository instructions, review-loop authority, accepted design, causal contract and qualified D-17/D-24/D-25.

Inspected the complete native delta from `3bc6fea9456c26ae392d53c0987043a271b5f289` to the reviewed HEAD:

- `native/resolver/src/templates/index_uses.rs:14–70`: the only production change, retaining the receiver failure alongside the structured index failure.
- `native/resolver/tests/scheduler_review_regressions.rs:449–489`: the original fixed-integer counterexample, valid-list and dependent-receiver controls, query orders, warm repeats and producer-count assertions.

Re-read `zip_failures/required.rs:1–163` to verify the newly invoked helper’s storage, canonical abstraction, projection and caller diagnostic selection. Retraced the existing invocation through `retained_selection/source_uses/application.rs:121–142` against the prior review’s call-graph evidence.

Independently executed these commands from `/Volumes/projects/limbo/garns-wz-resolver-unification/garns`, using the current-source binary `native/target/debug/deps/scheduler_review_regressions-dd4e8cd659ba801e`:

| Test name, with `--exact --test-threads=1` | Result |
| --- | --- |
| `failed_zip_index_retains_independent_receiver_type_failure` | 1 passed, 0 failed, 11 filtered out |
| `alias_zip_witness_must_survive_different_caller_input_ownership` | 1 passed, 0 failed, 11 filtered out |
| `canonical_alias_retains_each_failed_mandatory_zip_operation` | 1 passed, 0 failed, 11 filtered out |

All three commands exited successfully.

Read supplied evidence:

- `/tmp/zip-index-red.log`: the original fixed-integer counterexample fails before correction because `unwrap_err()` receives `Ok(TermId(27))`.
- `/tmp/zip-index-green.log`: the corrected regression passes.
- `/tmp/zip-final-focused.log`: current-source nested-resource tests report 8 passes and probe-source tests report 20 passes; retained-pack-expression execution had begun at inspection. This was not yet a completed focused matrix.
- `/tmp/zip-rem-all2.log`: broad execution belongs to prior GARNS `3bc6fea9`, not this final source. It records the declaration timing failure and subsequent passing targets, with further execution still underway.

Verified the required root/GARNS/Taut HEAD tuple at start and end; it remained unchanged. GARNS status contained only the two authorized untracked round-three prompts. No files were written, builds initiated or Git mutations performed. No current-round peer report was consulted.

## Problem, requirement provenance, and scope

The operator explicitly authorized implementation of the reviewed zip repair: “Okay, let’s proceed with the fix. Go”. That authority is separate from design acceptance.

The original problem was insufficient canonical zip evidence: a selected contradictory pair could become caller-dependent while another fixed contradiction remained. The authorized outcome requires complete constraints, typed forwarding and caller-relative classification while preserving semantic producer sharing, mandatory checks and existing resource/growth gates.

Round two established another concrete loss within that scope: failed-index recovery discarded a canonical-soft receiver-type check. When the eventual caller supplied a fixed Integer receiver, the discarded check should have prevented fallback.

The correction uses the existing required-check carrier at that exact seam. It changes GARNS resolver internals, synthetic tests and developer evidence only. Taut, parser, grammar, values semantics, dependencies, public interfaces and graph JSON remain reference-only.

No dependency or infrastructure prerequisite was introduced. The existing supported route demonstrably handles the original counterexample and its controls after this localized correction. The separately documented standalone supports-valued-alias limitation is not required by these fixtures and remains outside the deliverable.

No unauthorized expansion or unsupported prerequisite was established.

## 2. Invariant analysis

### Prior-finding closure table

| Prior issue | Independent verification on this tuple | Status |
| --- | --- | --- |
| Code P2-1: failed-index recovery discards a caller-relevant receiver-type check | Executed the original fixed-integer fixture through the added regression. It now requires and obtains hard `E_CONSTANT_OPERAND_TYPE`. Valid-list and genuinely candidate-dependent receiver controls retain successful fallback. Both query orders, warm repeats and unchanged producer counts pass. | **Closed** |
| Original Code P2-2: selected zip witness loses another fixed contradiction | Independently executed the original ownership regression; its hard `E_PACK_LENGTH_MISMATCH` assertion remains unchanged and passes. | **Closure preserved** |
| Mandatory-operation sibling counterexample | Independently executed the existing regression, including its eligible contrasts, pending permutations, reversed expansions and warm reuse. | **Closure preserved** |
| Original contextual-depth defect | Production delta does not touch the depth bridge or scheduling protocol. Supplied current-source nested-resource tests pass, including contextual-depth recovery. | **Prior closure retained; original depth test not independently rerun here** |

### Original Code P2-1 closure

The corrected regression includes the original source relationship:

```garns
module Carrier[value R] {
    public alias Bad[...Cs]=R[Outer[1].Broken[Cs...]]
}
```

The fixed case consumes it through:

```garns
requires supports(Carrier[1].Bad[Xs...])
```

with two candidate-supplied `Xs` elements against the inner fixed length-one pack.

Previously, canonical evaluation saw both the failed zip and receiver-type check as input-relative, then returned only the zip. The caller could reject for the zip despite its independently fixed invalid receiver.

The corrected function retains `receiver_error` with the original failure after the existing canonical-soft test. Canonical publication therefore preserves both obligations. At the eventual caller, the fixed Integer receiver supplies no rejection permission; the required-check conjunction prevents rejection and `failure_for_caller` selects `E_CONSTANT_OPERAND_TYPE`.

The valid-list control creates no receiver-type error. The dependent-receiver control permits rejection for both failures. Their passing assertions demonstrate that the correction does not simply harden every failed index.

### Changed-range and root classification

The sole production delta makes the original error mutable, names the receiver error separately and calls:

```rust
self.retain_required_failure(&mut error, &receiver_error);
```

An already-hard receiver error still returns immediately. Ordinary-only failure reduction remains governed by the existing helper.

No representation, public interface, scheduler protocol, producer key or projection-cache identity changes. The helper already supports ordinary and zip checks and counts node construction through existing evidence work.

This resolves the previously classified bounded missing integration. No new architectural root was established, and nothing in this changed range triggers the third-round architectural stop rule.

### Preserved invariants

The narrow correction leaves the previously inspected complete-fact capture, lexical pack identity, runtime/canonical type separation, seed-relative Shape classification, transparent alias projection and explicit hard boundaries intact.

It adds a shared required-check node rather than copying pack facts or rerunning a producer. The regression’s warm producer-count assertions pass. No public API, dependency, diagnostic-code or graph-format change appears in the delta.

I established no additional defect from the focused attack.

## 3. Risks and next action

Verification remains incomplete. The broad run at `/tmp/zip-rem-all2.log` applies to prior source `3bc6fea9` and records `diagnostic_provenance_is_linear_in_files` exceeding its unchanged 6x timing bound, approximately `0.0036s → 0.0223s`. This review neither attributes that failure nor closes it as noise. The current-source affected matrix was also incomplete at inspection.

The next action is to merge this re-verdict with the independent State verdict and completed, correctly attributed gate evidence. Code P2-1 is closed, but aggregate acceptance must wait for the unresolved gates. This verdict authorizes no broader implementation, release or push.
