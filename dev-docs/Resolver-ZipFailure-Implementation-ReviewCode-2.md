# Resolver-ZipFailure-Implementation — CODE-AXIS REVIEW

**Review object:** GARNS `367a4d9feb396d6dc265438c53aa938df3f20080..3bc6fea9456c26ae392d53c0987043a271b5f289`; controlling document `dev-docs/Resolver-ZipFailure-Implementation.md`, status in progress, with no implementation acceptance claimed.
**Baseline:** Workspace root `/Volumes/projects/limbo/garns-wz-resolver-unification` at `3103799138862d42daf1ca57effbd0cf5b76f05e`; GARNS at `3bc6fea9456c26ae392d53c0987043a271b5f289`; reference-only Taut at `5b5280ec472e891b34b10029647c6cb0fb90a40a`. Sources read from the tracked checkout and committed Git diffs.
**Date:** 3 November 2026
**Axis:** Code — architecture, interfaces, call graphs, ownership, compatibility and structured failure transport. Independent, adversarial, read-only. The other axis runs in parallel; nothing here relies on it. Filed verbatim by the lane owner.

**Verdict: NO-GO** — one P2 finding blocks. I pre-commit to GO on a revision that resolves Code P2-1 as specified, preserves the verified original regressions, and supplies the relevant passing gates.

---

## 0. Evidence base

Read the generated round-two Code prompt, applicable root/member instructions, and `/Users/owebeeone/.claude/skills/review-loop/SKILL.md`.

Read the controlling implementation and design documents, accepted design verdict, causal-contract principles and authoritative-cause requirements, qualified D-17/D-24/D-25, prior implementation Code report and remediation plan. Consulted the stopped phase-two Code/State round-four reports as historical closure evidence. No current-round peer report was consulted.

Principal inspected source evidence, relative to `garns/`:

- `native/resolver/src/templates/zip_failures.rs:1–294`: complete facts, typed runtime/canonical identities, projection views and classification.
- `zip_failures/required.rs:1–163`: required-check retention, abstraction, projection and diagnostic selection.
- `zip_failures/tests.rs:1–359`: ownership masks, pairwise comparison, deferred projection recovery and operation-storage growth.
- `expansion_uses.rs:50–126`; `resolve.rs:433–526`: concrete fact capture and lexical pack identity.
- `reference_uses.rs:15–30`: exhaustive failure transport.
- `retained_selection/source_alias.rs`: producer identity, canonical publication and caller projection.
- `guard_projection.rs:83–177`: input-relative facets and canonical seed permission.
- `retained_selection/source_uses.rs:394–434,624–695,720–815`: formal evidence, probe disposition and reference recovery.
- `retained_selection/source_uses/application.rs:79–145,770–960`: constant indexing and mandatory expansion recovery.
- `index_uses.rs:14–66`: failed-index recovery and the unretained receiver check.
- `retained_selection/source_uses/recovery.rs`; `source_uses/scalar.rs:470–550`; `source_uses/description.rs:44–90,279–366`: receiver, scalar and validity forwarding.
- `source_binding.rs:750–945,955–1063`: default/binder failure transport and independent-argument recovery.
- `retained_value_eval.rs:69–170,188–246,430–515`; `retained_selection/scalar_task.rs:61–89`: retained value and operand transport.
- `retained_candidate.rs:704–730`; `retained_support.rs:387–439`; `retained_projection.rs:15–151`: owning dispositions and retained selection observation.
- `native/resolver/tests/scheduler_review_regressions.rs:5–29,330–454`: original depth, ownership and mandatory-operation regressions.

Inspected the complete changed-file inventory and production remediation diff from `651d55baceafe39455a99c0c57a3891202ae17cf` to the reviewed HEAD.

Executed both permitted focused commands from the specified GARNS directory, using `/tmp/garns-zip-remediation-target/debug/deps/scheduler_review_regressions-dd4e8cd659ba801e`:

```text
alias_zip_witness_must_survive_different_caller_input_ownership --exact --test-threads=1
```

Result: **1 passed, 0 failed, 10 filtered out**, exit status 0.

```text
canonical_alias_retains_each_failed_mandatory_zip_operation --exact --test-threads=1
```

Result: **1 passed, 0 failed, 10 filtered out**, exit status 0.

Read `/tmp/zip-sibling-red.log`, `/tmp/zip-sibling-pending.log` and `/tmp/zip-rem-unit2.log`. The first records the original mandatory-operation counterexample returning `Ok(TermId(27))`; the corrected focused evidence passes. The unit log reports four zip tests passing.

The current full-run log `/tmp/zip-rem-all2.log` reports 70 unit tests passing, but also a failed `diagnostic_provenance_is_linear_in_files` timing assertion: approximately `0.0036s → 0.0223s`. The run continued into later targets. This is not a passing full-gate result. I did not rerun timing tests or independently attribute that failure.

The new finding below rests on a concrete source-level execution trace. Its additional fixture was not executed because the command allowlist permits only the two named regressions.

Verified the exact root/GARNS/Taut tuple at review start and end; it remained unchanged. GARNS status contained only the two authorized untracked round-two prompts. No files were written, builds initiated or Git mutations performed.

## Problem, requirement provenance, and scope

The original defect retained one contradictory pair from a canonical zip failure. For lengths `(1,1,2)`, caller ownership could make that pair rejectable while another fixed contradictory pair still required a hard error.

The requested remedy retains complete concrete constraints, projects them through transparent aliases and classifies them for the eventual caller. Causal-contract §1 requires independent errors to remain hard. Qualified D-17 prevents pending operands from hiding known failures; D-24 preserves mandatory sibling validation; D-25 makes aliases transparent without weakening non-alias body barriers.

The recorded operator instruction, “Okay, let’s proceed with the fix. Go”, supplies implementation authority independently of prior design acceptance. Authorized components are GARNS Rust resolver internals, synthetic tests, developer evidence and GWZ checkpoint metadata. Taut, grammar, parser, values semantics, dependencies, public APIs and graph JSON remain reference-only. The inspected changes respect that component boundary.

The existing scheduler route is feasible: both original regressions independently pass on this tuple. No dependency or infrastructure change is necessary or introduced. The required-check container is a localized way to preserve mandatory failures without merging unrelated zip facts or changing producer identity.

Code P2-1 identifies an incomplete integration of that remedy within the authorized resolver scope. It does not establish a need for another scheduler route or a broader proof representation. The separately documented supports-valued-alias limitation remains an outside-scope capability limitation; the finding’s fixture uses an ordinary indexing alias consumed by an existing `supports(...)` requirement.

## 1. Findings

### [P2-1] Failed-index recovery discards a caller-relevant receiver-type check

**Location:** `native/resolver/src/templates/index_uses.rs:14–66`, particularly the receiver check at lines 44–64 and unconditional return of the original failure at line 66. Invoked by `retained_selection/source_uses/application.rs:121–142`. Canonical input evidence is established by `guard_projection.rs:157–177` and `source_uses.rs:394–434`.

**Violated invariant:** A transparent canonical producer must retain every mandatory failed check whose classification can change with the consuming caller. A producer-relative soft result cannot erase a check before caller-relative disposition. This follows causal-contract §1, the accepted design’s typed-transport requirements and remediation 1’s mandatory-check rule.

**Concrete source fixture:**

```garns
module Pair[value A:Integer,value B:Integer] {}
module Bag[...Items] {}

module Outer[...As] {
    public alias Broken[...Cs]=Bag[Pair[As,Cs]...]
}

module Carrier[value R] {
    public alias Bad[...Cs]=R[Outer[1].Broken[Cs...]]
}

module Pick[...Xs] {public alias Result=Text}
specialize[...Xs] module Pick[Xs...]
requires supports(Carrier[1].Bad[Xs...]) {
    public alias Result=Integer
}

module Test {
    public alias A=Pick[2,3].Result
    public alias Good=Text
}
```

The required result for `A` is a hard error: the fixed receiver `1` cannot be indexed. Candidate-dependent failure of the index expression cannot hide that independent receiver-type failure.

**Source-level sequence:**

1. `supports(Carrier[1].Bad[Xs...])` follows the supported description/reference route. `description::run` requests `UseOp::Reference` for references; it does not require a standalone supports-valued alias.
2. `Bad` executes once in an ownerless canonical alias frame. Both unconstrained value formal `R` and pack formal `Cs` have input-relative canonical evidence.
3. Forming the index `Outer[1].Broken[Cs...]` fails because the fixed `As` length is one and `Cs` length is two. The zip failure is rejectable in the canonical context because `Cs` carries that context’s permission.
4. `application::apply` enters `uc.token` and calls `index_failed_use` with the formed receiver and failed index.
5. `index_failed_use` detects the second mandatory error: the receiver is a concrete Integer rather than a list. It creates `E_CONSTANT_OPERAND_TYPE` using `receiver.type_evidence`.
6. Because `R` is an unconstrained value input to the canonical producer, that evidence contains the canonical token. The second check is therefore provisionally soft there.
7. The function discards this second `UseFailure` and returns only the original zip error. Unlike the corrected expansion, binder and scalar seams, it never calls `retain_required_failure`.
8. At the actual caller, `Cs` comes from candidate `Xs`, so the retained zip failure permits rejection. `R` came from literal `1`, so its discarded type failure would be hard. The caller has no retained receiver check to project and instead reaches successful fallback.

This is a static execution proof, not a claim that the additional fixture was run during this restricted review.

**Impact:** A fixed invalid constant-index receiver can be hidden by a genuinely dependent zip failure in its index, yielding a successful specialization fallback. The new container preserves enough information, but this supported caller does not populate it.

**Required correction:** Preserve the canonical-soft receiver-type failure alongside the original structured index failure, using the existing required-check carrier. Keep the current immediate return for a receiver failure already hard in the current context. Select the appropriate hard diagnostic at the eventual owning boundary.

**Closure/regression test:** Execute the fixture and require hard `E_CONSTANT_OPERAND_TYPE` for `A`, with warm repeats and both `A`/`Good` query orders. Add a genuinely dependent receiver control and a valid-list receiver control so the correction does not harden every failed index. Preserve both independently passing original regressions and the unchanged relevant growth/resource gates.

**Root classification:** Bounded missing integration at an existing recovery seam. This is the same mandatory-obligation preservation responsibility addressed by remediation 1, not a new architectural representation root: `Required` already accepts both ordinary and zip checks, and no new evaluator or public interface is needed.

## 2. Invariant analysis

### Prior-finding closure table

I am the fresh replacement Code reviewer. The prior implementation Code report carried zero open findings; historical closure duties remain applicable.

| Prior issue | Independent evidence on this tuple | Conclusion |
| --- | --- | --- |
| Original Code P2-2: selected zip witness loses caller-relevant contradictions | Producer records all concrete lengths and Shape evidence; canonical/runtime forms remain distinct; classifier scans fixed lengths. Original test passed with its hard `E_PACK_LENGTH_MISMATCH` assertion unchanged. | Closed for the original counterexample; closure preserved. |
| Original contextual-depth defect | Original regression remains enabled. Source bridge and scheduling depth behavior were not replaced by this remediation. | Prior closure retained by inspection; not independently rerun here. |
| Prior implementation Code GO | Re-attacked corrected representation, forwarding and recovery call sites. | Superseded by this round’s Code P2-1. |
| Mandatory-operation remediation counterexample | Independently executed the named test; it passed all contained order, warm-reuse, eligible-control and pending permutations. | Original expansion-sibling counterexample corrected; broader integration remains incomplete under Code P2-1. |

### Changed-range analysis

Remediation adds separate required-check nodes to runtime and canonical storage, preserving diagnostics and operation identities. Abstraction and projection handle those nodes without merging fact arrays.

Expansion sibling recovery, binder recovery, receiver continuation recovery, scalar/description combinations and retained-value operands now retain additional failures. Candidate/probe/value boundaries select diagnostics through `failure_for_caller`.

These changes correctly address the supplied sibling counterexample. The unchanged recovery structure inside `index_failed_use`, despite its migration to the new classifier, remains an additional required-check seam. Passing the expansion fixture does not establish completeness of that call graph.

### Representation, classification and compatibility

The attacked single-operation invariants held:

- `ZipUseId` and `ZipRecipeId` distinguish runtime evidence from canonical recipes.
- Facts remain per operation; required nodes reference operations rather than concatenate their lengths.
- Lexical `SymbolId` deduplication preserves distinct packs with equal contents.
- Alias producer identity remains declaration plus semantic environment; caller permissions do not become producer keys.
- The classifier uses the originating seed permission basis before extra probe decoration.
- All eight `(1,1,2)` masks and both orders are covered by the inspected unit test and passing supplied unit log.
- Deferred views retain immutable source/context identity; projection caches do not store a global caller disposition.
- Error paths restore temporarily removed marker tables; failed projection propagates as a resource/internal failure.
- Explicit hard-probe and body closures remain distinct from transparent aliases.
- No public API, dependency, Taut schema, diagnostic-code or graph JSON change appears in the changed-file inventory.

I found no additional concrete visibility or D-25 regression. Existing successful lexical-interface and private-access controls remain relevant acceptance gates; I did not independently execute them under the restricted command list.

## 3. Risks and next action

The full gate has a recorded timing failure and is incomplete in the inspected log. That result must remain explicit; it cannot be described as an all-pass run. This review does not establish whether host conditions or a source defect caused the timing failure.

The next action is to file and merge this report, then execute Code P2-1’s exact fixture and repair the missing required-check retention within the existing resolver scope. Re-review must verify the original counterexample on the corrected tuple and retain the original ownership/sibling closures. No dependency work, phase-three migration, release or push follows from this review.
