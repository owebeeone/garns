# Resolver-ZipFailure-Implementation — CODE-AXIS REVIEW

**Review object:** GARNS `367a4d9feb396d6dc265438c53aa938df3f20080..651d55baceafe39455a99c0c57a3891202ae17cf`; controlling document `dev-docs/Resolver-ZipFailure-Implementation.md`, status in progress, with no implementation acceptance claimed.
**Baseline:** Workspace root `/Volumes/projects/limbo/garns-wz-resolver-unification` at `d615e699200b62af5b6a03743b55b05c94868a2e`; GARNS at `651d55baceafe39455a99c0c57a3891202ae17cf`; reference-only Taut at `5b5280ec472e891b34b10029647c6cb0fb90a40a`. Sources read from the tracked checkout and committed Git diff.
**Date:** 3 November 2026
**Axis:** Code — architecture, interfaces, call graphs, ownership, compatibility and failure transport. Independent, adversarial, read-only. The other axis runs in parallel; nothing here relies on it. Filed verbatim by the lane owner.

**Verdict: GO** — zero P0–P3 findings established. This is the Code-axis verdict on the settled implementation; it does not certify completion of the running full-suite, growth, timing or graph gates.

---

## 0. Evidence base

Read the workspace and member instructions, `/Users/owebeeone/.claude/skills/review-loop/SKILL.md`, the generated Code prompt, and these controlling documents:

- `Resolver-ZipFailure-Implementation.md`.
- `Resolver-ZipFailure-Design.md` and its accepted `Resolver-ZipFailure-Design-ReviewVerdict.md`.
- `RustResolver-CausalContract.md`, particularly the causal principle, vocabulary and zip/pending requirements.
- Qualified D-17, D-24 and D-25 in `RustResolver-DecisionRequests.md`.
- Prior stopped-object reports `Resolver-Scheduler-Phase2-ReviewCode-4.md` and `Resolver-Scheduler-Phase2-ReviewState-4.md`.
- `Resolver-ZipFailure-Findings.md`.

Inspected the production and test diff for the complete object. Principal source evidence, relative to `garns/`:

- `native/resolver/src/templates/zip_failures.rs:1–230`: distinct runtime/canonical IDs, immutable facts, deferred rebasing, projection caches and caller-relative classification.
- `expansion_uses.rs:50–126`; `resolve.rs:433–526`: complete concrete-fact capture, lexical-symbol deduplication and unchanged partial-planner mismatch timing.
- `reference_uses.rs:15–30`: exhaustive structured cause.
- `retained_selection/source_alias.rs:14–300`: canonical publication, caller projection, semantic producer identity and ordinary-proof compatibility.
- `guard_projection.rs:31–59,83–177`; `guard_proofs.rs:512–629`: seed ownership, input-relative Shape markers, abstraction and instantiation.
- `retained_selection/source_uses.rs:624–695`: probe decoration, canonical forwarding and explicit hard-probe closure.
- `retained_selection/source_uses/scalar.rs`, particularly `soft`, `combine` and `combine_known`; `source_uses/description.rs:279–366`: caller certificates and recovery of original structured operand failures.
- `source_binding.rs:754–774,800–839,884–945,955–1053`: typed binder failure transport, shape reduction and independent-argument recovery.
- `retained_value_eval.rs:69–161,188–246,430–478`; `retained_values.rs`; `retained_selection/scalar_task.rs:61–89`: retained-value transport and operand-cause forwarding.
- `retained_candidate.rs:704–725`; `retained_support.rs:387–435`; `retained_value_frames.rs:120–215`; `retained_projection.rs:15–145`: owning semantic dispositions and subsequent observation.
- Ordinary/indexed expansion, pending recovery, nominal-body closure and private-member call sites in the remaining changed files.
- `zip_failures/tests.rs:1–258`; `scheduler_review_regressions.rs:5–390`; `scheduler_aliases.rs:78–182`.

Executed the single permitted focused command from the GARNS root:

```text
native/target/debug/deps/scheduler_review_regressions-dd4e8cd659ba801e alias_zip_witness_must_survive_different_caller_input_ownership --exact --test-threads=1
```

Result: **1 passed, 0 failed, 9 filtered out**, exit status 0.

Read `/tmp/zip-unit4.log`: the three new ZIP unit tests passed. Read the progressing `/tmp/zip-all.log`: the current run reported all 69 resolver unit tests passing and subsequent integration suites progressing. At the final inspection it had reached `g6au_decisions`; it had not supplied a complete normal-gate result.

Verified the exact root/GARNS/Taut HEAD tuple at both start and end. It remained unchanged. GARNS status contained only the two authorized untracked review prompts. No files were written, no builds were initiated, no Git mutations occurred, and no current peer report was consulted.

## Problem, requirement provenance, and scope

The observed defect was a canonical alias retaining only one selected contradictory pack pair. For lengths `(1,1,2)`, making that pair caller-dependent could hide another pair whose lengths remained fixed and contradictory. The required hard mismatch consequently became a successful specialization fallback.

The accepted causal contract requires independent errors to remain hard and permits rejection only for genuine argument dependence in an allowed context. D-17 preserves known contradictions despite pending operands; D-24 requires independent-sibling validation; D-25 makes member aliases transparent without weakening non-alias body barriers.

The prompt records explicit operator authority to implement the reviewed fix: “Okay, let’s proceed with the fix. Go”. The implementation document records the resulting boundary. Authorized components are GARNS Rust resolver internals, synthetic tests, developer evidence and GWZ checkpoint metadata. Taut, grammar, parser, values semantics, dependencies, public APIs and graph JSON remain reference-only. The inspected diff stays within that boundary.

The remedy is localized to the deficient failure representation and its internal carriers. It preserves the existing scheduler and semantic alias identity. Choosing another witness, joining all witnesses, hardening every alias failure or adding caller permissions to producer identity would not satisfy the stated combination of causality and sharing requirements.

No dependency or infrastructure change is presented as necessary or introduced. The focused regression demonstrates that the existing supported scheduler route can deliver the requested repair. The separately recorded supports-valued-alias limitation does not establish a blocker for this route and has not been promoted into a prerequisite.

No unauthorized scope expansion or unsupported blocking prerequisite was found.

## 2. Invariant analysis

### Original finding closure

| Prior issue | Independent evidence on this object | Conclusion |
| --- | --- | --- |
| Code P2-2: selected canonical witness loses caller-relevant contradictions | The producer now retains every concrete participant’s length and Shape evidence; canonical storage abstracts each fact; consumption projects the whole constraint view. The original regression passed without changing its hard `E_PACK_LENGTH_MISMATCH` assertion. | Closed for the original counterexample. |
| Earlier contextual-depth closure | The expression/source bridge continues to pass `job.plan.depth`; this object does not restore the previous reset or change the original depth regression. | Prior closure retained by source inspection; not rerun independently here. |
| Independent mandatory siblings | Typed failures continue through existing concrete/pending recovery. A ZIP cause is protected from the binder’s ordinary shape-evidence overwrite. | No new loss found; original recovery tests remain enabled. |

### Representation and canonical identity

`ZipUseId` and `ZipRecipeId` are distinct types. Canonical facts store recipes rather than runtime evidence IDs. Deferred rebasing records the immutable source recipe and projection context; it does not copy the fact array at each transparent boundary.

Alias production remains keyed by declaration and semantic environment. Caller permissions, query order and eligibility masks do not enter that identity. Consumption creates a projection view rather than executing the body again.

The planner deduplicates packs by lexical `SymbolId`, preserving distinct lexical packs even when their contents coincide. Fact collection completes before the existing length check. Unknown packs remain in the existing pending mechanism; this change neither fabricates zero lengths nor forces their elements.

### Caller-relative classification

The classifier checks all retained lengths and detects disagreement among noneligible participants. This implements the accepted pairwise condition without selecting or unioning one authoritative contradiction.

For `(1,1,2)`, owning only either length-one participant leaves a fixed contradiction; owning the length-two participant permits rejection. The unit test exercises all eight masks against one canonical recipe in both orders with repeated classification. The source regression adds shared semantic alias bindings consumed under distinct candidate permissions and reverse query order.

Nested probe classification uses the originating seed token as its basis before granting the extra probe token. Canonical forwarding is explicitly distinguished with `zip_forwarding`; an ownerless canonical source frame is not automatically treated as a completed caller decision.

### Carrier completeness and hard boundaries

The exhaustive `FailureCause` replaces the former evidence-only transport in source answers and binder state. ZIP causes survive alias publication/projection, defaults and argument recovery, retained values, and scalar/description adapters.

The scalar and description adapters identify the selected failing operand and return its original `UseFailure`; a garns-values diagnostic or proof field does not become the sole transport for that operand’s ZIP cause. Retained scalar metadata also preserves the canonical ZIP recipe.

The remaining inspected reductions occur at owned semantic dispositions or explicit existing hard boundaries: candidate/support decisions, hard probes, nominal selected bodies, concept bodies and final requirement observation. Transparent member aliases retain the typed cause. No concrete supported source program demonstrating an unintended diagnostic-only reduction was established.

### Compatibility, visibility and resource behavior

No public API, dependency, Taut field, grammar, diagnostic code or graph JSON file changes. Ordinary failures retain their existing evidence behavior through the `Ordinary` variant.

Private-member checks remain before returning member identity; alias sharing does not cache access permission. The existing private-access and D-25 controls remain enabled.

Projection caches are indexed by immutable view identity and fact index. Successful fact projections can be reused, but an incomplete caller disposition is not published as success. Projection errors propagate through existing hard resource paths. Marker tables taken during abstraction are restored on error as well as success. The supplied resource test checks failure, retry, healthy resolution and the unchanged 4.5x depth-growth bound.

New view, fact and classification work is charged through evidence steps and existing proof traversal counters. I found no uncounted competing semantic evaluator or caller-decision cache.

## 3. Risks and next action

The principal remaining uncertainty is gate completion, not an established code defect. This review independently executed only the original ownership regression. The new unit tests and partial normal-suite results are supplied execution evidence; the complete current normal suite, existing timing/growth checks and unchanged graph-golden results must still be recorded before implementation acceptance is claimed.

The next action is for the lane owner to merge the two independent verdicts and completed gate evidence for this exact source tuple. This GO accepts no phase-three migration, dependency work, release or push.
