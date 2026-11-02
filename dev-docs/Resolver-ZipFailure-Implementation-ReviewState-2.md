# Canonical zip-failure implementation — STATE-AXIS REVIEW

**Review object:** GARNS `367a4d9feb396d6dc265438c53aa938df3f20080..3bc6fea9456c26ae392d53c0987043a271b5f289`; controlling DRAFT `dev-docs/Resolver-ZipFailure-Implementation.md`, status in progress.

**Baseline:** Workspace `/Volumes/projects/limbo/garns-wz-resolver-unification` at `3103799138862d42daf1ca57effbd0cf5b76f05e`; GARNS at `3bc6fea9456c26ae392d53c0987043a271b5f289`; reference-only Taut at `5b5280ec472e891b34b10029647c6cb0fb90a40a`. Sources read from the tracked checkout and committed diffs.

**Date:** 3 November 2026

**Axis:** State: failure retention, canonical publication, caller-relative disposition, pending and independent siblings, projection recovery and resource accounting. Independent, adversarial, read-only. The other axis runs in parallel; nothing here relies on it. Filed verbatim by the lane owner.

**Verdict: GO** — zero open P0–P3 findings on this axis. Inherited State P2-1 closes through independent source retracing and execution of its regression. This verdict does **not** establish completion of the required full gate: the observed run contains a failed timing assertion and remains incomplete.

---

## 0. Evidence base

All three HEADs matched the exact required tuple at review start and end. Root and Taut status were clean; GARNS contained only the two authorized untracked round-two prompt documents. No files were written, builds run or Git state mutated. No current-round peer report was consulted.

Read:

- Root `AGENTS.md`, `AGENTS_GWZ.md`, member `AGENTS.md`, and `/Users/owebeeone/.claude/skills/review-loop/SKILL.md`.
- The complete generated State round-two prompt.
- `Resolver-ZipFailure-Implementation.md`, prior `Resolver-ZipFailure-Implementation-ReviewState.md`, and `Resolver-ZipFailure-Implementation-RemPlan-1.md`.
- Accepted `Resolver-ZipFailure-Design.md` and its accepted ReviewVerdict.
- Causal-contract principle, authoritative-cause rules and D-28 amendment; original and qualified D-17/D-24/D-25.
- Prior stopped implementation reports `Resolver-Scheduler-Phase2-ReviewState-4.md` and `Resolver-Scheduler-Phase2-ReviewCode-4.md`.
- `Resolver-ZipFailure-Findings.md`.

Principal source inspected, relative to `native/resolver/src/templates/`:

- `zip_failures.rs:1–294` and `zip_failures/required.rs:1–163`.
- `zip_failures/tests.rs:1–359`.
- `expansion_uses.rs:1–125`.
- `guard_projection.rs:28–68,145–182`.
- `retained_selection/source_alias.rs:1–270`.
- `retained_selection/source_uses/application.rs:668–1000`, especially initial expansion checking and sibling recovery.
- `source_binding.rs:748–1080`, including recovery scheduling, retained graph failures and independent-argument reduction.
- Changed scalar, description, receiver-recovery and retained-value reducers.
- Owning-boundary changes in `retained_support.rs`, `retained_candidate.rs`, `retained_value_eval.rs` and `retained_selection/source_uses.rs`.
- Indexed transport and retained projection changes.
- `retained_selection/source_task.rs:150–212,880–1005` and `value_task.rs:1–75` for depth and visibility controls.
- `native/resolver/tests/scheduler_review_regressions.rs:330–448`.
- `native/resolver/tests/declarations.rs:1–100` to identify the observed full-run failure.

Executed independently, from the absolute GARNS workdir:

```text
/tmp/garns-zip-remediation-target/debug/deps/scheduler_review_regressions-dd4e8cd659ba801e alias_zip_witness_must_survive_different_caller_input_ownership --exact --test-threads=1
```

Result: **1 passed, 0 failed, 10 filtered out**.

```text
/tmp/garns-zip-remediation-target/debug/deps/scheduler_review_regressions-dd4e8cd659ba801e canonical_alias_retains_each_failed_mandatory_zip_operation --exact --test-threads=1
```

Result: **1 passed, 0 failed, 10 filtered out**.

Read supplied evidence:

- `/tmp/zip-sibling-red.log`: the sibling regression fails because `unwrap_err()` receives successful `TermId(27)`.
- `/tmp/zip-sibling-pending.log`: the expanded sibling regression passes.
- `/tmp/zip-rem-unit2.log`: all four zip unit tests pass.
- `/tmp/zip-rem-all2.log`: 70 unit tests and five containment tests pass; the declarations target reports seven passes and one failed timing assertion. The run subsequently entered environments tests and had not completed at final inspection.

The failed assertion is `diagnostic_provenance_is_linear_in_files`, at `declarations.rs:76`: reported best times grow from `0.0036s` to `0.0223s`, exceeding the unchanged 6x bound. The log does not establish why this happened. It cannot be dismissed as noise or represented as a passing gate.

## Problem, requirement provenance, and scope

The operator separately authorized implementing the reviewed zip repair: “Okay, let’s proceed with the fix. Go.” Design acceptance alone was not implementation authority. The requested result is complete caller-independent zip constraints, typed transport through transparent carriers, and caller-relative classification without duplicating semantic producers or weakening pending, sibling, resource, growth or graph requirements.

The original defect retained only one contradiction from lengths `(1,1,2)`. A caller could own a participant in that selected pair while another fixed contradiction remained, incorrectly permitting fallback. The new implementation retains every inspected concrete length and its Shape proof.

The prior State review then established a separate supported-route loss: canonical sibling recovery examined two failed mandatory zip operations but discarded the later operation after producer-relative soft classification. Qualified D-24 and the causal principle require mandatory sibling validation; D-17 prevents pending operands from concealing known errors; D-25 requires transparent alias transport.

The remedy remains within authorized GARNS resolver internals, synthetic tests and developer evidence. Taut, parser, grammar, values semantics, dependencies, public interfaces and graph JSON remain reference-only. No dependency or infrastructure change is asserted as a prerequisite.

A localized retained-obligation container addresses the demonstrated loss. It preserves distinct operation constraints and uses conjunction at the owning caller; it does not merge unrelated length arrays, add caller permission to producer identity or rerun alias bodies. These alternatives would either retain insufficient information or violate sharing.

The separately documented standalone supports-valued alias limitation precedes zip classification. The supported requirement/source route exercises both original defects. That limitation remains a follow-up and does not justify requiring another scheduler route for this repair.

No unauthorized component expansion or unsupported prerequisite was established.

## Prior-finding closure table

I am the fresh replacement State reviewer. Closure below is my independent verification, not adoption of the drafter’s disposition.

| Prior finding | Independent verification | Status |
| --- | --- | --- |
| State P2-1: canonical sibling recovery discards another mandatory zip operation | Retraced the original `Outer[1].Inner[1,2].Broken[Xs...]` counterexample through corrected expansion recovery, canonical abstraction, caller projection and final disposition. Independently executed the added regression with reversed expansions, both query orders, warm repeats, eligible contrasts and intervening pending siblings. | **Closed** |
| Stopped-object State P2-2: a selected pair loses another fixed contradiction | Independently executed the unchanged original ownership regression and checked its actual hard-error, repeat and healthy-query assertions. Inspected complete-fact classification and the all-mask tests. | **Closure preserved** |

### Original State P2-1 counterexample retrace

The original source contains:

```garns
public alias Broken[...Cs] =
    Bag[Pair[As,Cs]..., Pair[As,Bs]...]
```

Its caller fixes `As` to length one and `Bs` to length two, while `Cs` comes from candidate `Xs`. The required result remains hard `E_PACK_LENGTH_MISMATCH`.

The corrected production sequence is:

1. `source_alias::produce` creates the ownerless canonical frame and enables zip forwarding, as before.
2. The first expansion produces an `As/Cs` Zip cause.
3. `check_expansion_siblings` examines the `As/Bs` failure. After the existing producer-relative soft check, `application.rs:959` now calls `retain_required_failure`.
4. `required.rs:6–26` stores both failures in a shared Required node. Neither operation’s length facts are merged with the other’s.
5. Canonical publication recursively abstracts both checks, retaining their diagnostics and distinguishing ordinary recipes from Zip recipes.
6. Alias consumption projects a runtime view of that canonical node.
7. At the owning caller, `failure_evidence_at` requires **each** check to permit rejection. The projected `As/Bs` check has two unequal fixed lengths, returns closed evidence and prevents fallback.
8. `failure_for_caller` traverses retained checks in order and selects the hard check’s diagnostic before the explicit observation boundary.

The executed test introduces an enclosing `Open[...Pending]` module to support its pending variants. It is not a literal execution of the original unwrapped fixture. I therefore also retraced the original unwrapped source above: its concrete `As/Bs/Cs` path reaches the same corrected retention and classification seams, without depending on the wrapper.

### Changed-range analysis

The remediation range `651d55ba..3bc6fea9` changes thirteen native files:

- The shared runtime/canonical representation adds separate mandatory-check nodes and lazy projected/rebased views.
- Expansion, binder and receiver recovery retain later structured obligations.
- Scalar, description and retained-value reduction preserve mandatory failed operands when a structured zip failure participates.
- Owning support, candidate, source-probe and retained-value boundaries select the caller’s hard diagnostic before disposition.
- Tests extend sibling, pending, reuse, projection and storage-growth coverage.

This is the planned correction to the inherited representation/publication root. I established no genuinely new architectural root.

## 2. Invariant analysis

| Invariant attacked | Evidence and result |
| --- | --- |
| Complete constraints for one operation | The expansion adapter collects every inspected concrete length and Shape proof before reporting mismatch. The classifier scans fixed lengths rather than selecting a contradictory pair. |
| Mandatory operations remain distinct | Required nodes reference separate failures. Conjunction requires every retained check to be rejectable; joined evidence is produced only after those individual checks succeed. |
| Runtime/canonical separation | Runtime nodes use `EvidenceId`/`ZipUseId`; canonical checks use `RecipeId`/`ZipRecipeId`. Canonical publication explicitly abstracts ordinary and Zip causes. |
| Caller-independent producer identity | Alias keys remain declaration plus immutable semantic environment. Permission masks do not enter the producer key. |
| All `(1,1,2)` masks | Inspected the eight-mask, both-order, warm-repeat test and its passing unit log. The original production regression also passed independently. |
| Projection cache identity | Fact caches use runtime view plus fact index; rebased proof caches use recipe view plus fact index. Required-node caches use their immutable view IDs. No global constraint-only disposition cache was found. |
| Aborted projection and retry | Marker maps are restored before abstraction errors propagate. Required caches publish only after successful construction. Resource/internal alias failures are excluded from completed alias publication. The supplied unit evidence covers failure, retry and healthy recovery. |
| Pending and independent siblings | Known mismatches precede pending binding. Unknown expansions remain symbolic. The independently executed sibling test includes pending siblings, reversed expansions and healthy-query recovery. |
| Transparent carriers and hard boundaries | Structured transport remains through aliases and recovery adapters. Canonical source probes defer zip disposition; owning boundaries classify before explicitly closing hard failures. No new D-25 or nominal/body bypass was established. |
| Private access | `member_identity` still checks public-surface and lexical visibility before returning identity. Caller-specific visibility was not added to shared alias failure facts. |
| Depth/resource roots | The expression/source bridge retains contextual depth; nested source/alias work is charged. The remediation does not remove those controls or make resource failures rejectable. |
| Work and storage | New node construction, projection, traversal and classification increment evidence work. Required nodes share children rather than copy growing fact arrays. Supplied 64/256 unit evidence satisfies the unchanged 4.5x counters for deferred projection and mandatory-operation storage/projection. |
| Durability and restart | All changed state is session-local. No filesystem write ordering, durable journal or restart protocol is introduced. |

No source defect was established from these attacks. The evidence is bounded by the permitted executions and inspected paths; it is not a full-matrix pass claim.

## 3. Risks and next action

The remaining acceptance risk is verification, not an identified new zip root: the full current-snapshot run is incomplete and already contains a timing-gate failure. Declaration code and its timing assertion are outside the changed native range, but that alone does not invalidate the observed failure or satisfy the unchanged gate.

The next action is to file this report, complete the current gate, and resolve or independently verify the failed timing check under the existing thresholds before claiming implementation acceptance. No threshold relaxation, source change, push or release is authorized by this verdict.
