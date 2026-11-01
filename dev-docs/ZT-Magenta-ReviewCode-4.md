# ZT-Magenta coherent-batch review 4

Date: 2 November 2026. Reviewer: the same single independent reviewer used for the early checks. Implementer: lane owner. Review is of the uncommitted object, with no staging, commit, push, stash application or production-code edits by the reviewer.

## Verdict and object integrity

**NO-GO for the frozen checkpoint as a verified deliverable pending P2-F3 and P2-F4 below and corrected regression evidence. NO-GO for outcome-one completion independently of those corrections.** The implementation is useful vertical progress to preserve, but this review does not accept the user's requested work as finished.

Reviewed manifest: `ZT-Magenta-ReviewObject-4.json`, SHA-256 `ad4525b7ade7cb127e957a9863ba328f22636841693e186937b7956b091f78e0`. Its 47 Rust file hashes and 20 reference fixture hashes were checked with zero drift, including at the end of code inspection. Workspace head is `c7d5eabed00d56ec742dadc9158df97ed16e1a36`; GARNS head is `eb38b3fed1be357dd6d41d8b67e8fd8117d23f5e`. `gwz status` shows uncommitted implementation and review/evidence artifacts, with no staged changes. `gwz stash list` still lists `stash_unix_ms_1793532795602`; this review did not change it. The previously recorded member stash object is `2ec29ccf17701a60a1d959c9bd6862c63145416c`.

Controlling inputs were the operator's continuation directive, workspace/member agent instructions, the delivery policy in `RustResolver-MigrationBacklog.md`, the continuation log, the reviewed .3 foundation, Early-ReviewCode-4 through -7, and `ZT-Magenta-Outcome1-Draft.md`. The operator's single-reviewer, uncommitted review and no-commit directions control over the default review-loop workflow. The draft cannot reduce the requested outcome or turn unfinished requirements into accepted exclusions.

## Required findings

### P2-F3 — exact structural atoms perform uncounted projection work and break an existing regression

Location: `native/resolver/src/templates/retained_support_composition.rs:86`, compared with the structural-region loop at line 111 and the eager path's counting at line 439.

The regional correction intentionally retains structural-anchor facets in `Summary.roots`. The exact-atom loop projects those atoms with `guard_projected_input`, but only the following summarized-region loop increments `support_structural_atoms`. Consequently actual structural projection can disappear from the work evidence when represented exactly rather than as a summarized descendant.

This is reproduced by the implementer's frozen-object broader run, `ZT-Magenta-Regression-Final.txt`: `g6au_retained_packs::pack_callee_of_a_support_guard_is_composed_on_the_retained_route` fails at `g6au_retained_packs.rs:254`, where `(support_structural_atoms > 0) == pack` is false instead of true. The answer and routing assertions immediately above that assertion succeed. The test binary reports 5 passed and 1 failed, and Cargo stops there. This is an accounting regression, not evidence of a changed answer in that case, but it blocks the required broader regression and weakens the performance evidence.

Count structural-path work in the exact loop according to the actual path kind, preserving the existing non-pack controls. Do not relax the test or infer that no structural work occurred because an atom moved into `roots`. Closure requires the originating test, the affected growth counters, and the corrected broader regression to pass on the corrected object.

### P2-F4 — content interning can invalidate the persistent AVL invariant

Location: `native/resolver/src/packs.rs:267` (`balance`), line 302 (`branch`), and line 412 (`intern_node`).

`branch` interns by content and may receive an older equal-content representative with a different height, including a flat leaf. `balance` applies ordinary single/double AVL rotations as though the recursively joined subtree could change height only by the usual bounded amount. A canonical representative collapse can instead remove several levels at once. The rotation then stores an unbalanced internal branch.

Concrete reproduction, suitable inside the packs primitive test module:

```rust
fn balanced(p: &mut Packs, start: u32, len: u32) -> u32 {
    if len == 1 {
        return p.pack(vec![start]);
    }
    let left = balanced(p, start, len / 2);
    let right = balanced(p, start + len / 2, len - len / 2);
    p.concat(left, right)
}

let mut p = Packs::new();
let root = balanced(&mut p, 0, 64);
let _flat_suffix = p.pack((32..65).collect());
let tail = p.pack(vec![64]);
let result = p.concat(root, tail);
// Walk every reachable Concat and require abs_diff(child heights) <= 1.
```

The reviewer compiled the frozen production `packs.rs` through `rustc` stdin into a scratch executable outside the workspace. Only its `crate::intern::{Map, map}` import was replaced with an equivalent standard `HashMap` alias/helper to make that isolated module executable; its storage and join implementation was unchanged. The result is length 65 with a reachable length-49 Concat whose child lengths are 16 and 33 and whose child heights are **5 and 1**. The invariant assertion fails. This confirms the earlier exact algorithm-model reproduction with compiled production code.

The flat suffix wins content interning for the recursively produced 33-element right side. A later one-step rotation cannot repair the resulting height gap. The current directional primitive does not pre-seed this different representation and therefore misses the case.

No wrong element or identity answer was demonstrated by this probe, and this report does not claim a measured quadratic bound from this one example. The demonstrated defect is that the representation is not AVL under the supported construction-independent identity rule, so the stated invariant and the height-based traversal justification are unsound for valid construction histories. This shared performance prerequisite requires correction rather than reliance on the currently passing named growth shapes.

The invariant must hold for every stored/reachable Concat after content representative selection and intermediate rotations. A correction that re-joins an unexpectedly imbalanced branch must also establish termination and bounded work when representative selection changes heights. Preserve construction-independent identity and exact collision-safe equality. Closure should include the flat-suffix example, its prefix mirror, slice-seeded representatives, internal-node invariant checks, history/order variations, and measured traversal/join work. A root-height assertion alone is insufficient.

## Architecture, routing and reuse assessment

The source path is materially stronger than the earlier checkpoint. The authored RHS enters `resolve_scheduled`, and `Source`/causal operations, registration, signatures, defaults, candidate work, replay, selection, Boolean expressions and results are dependencies of the existing Runtime. The source request identity includes immutable semantic environment; causal demands also include the use environment and token. Syntax sites include pointer and scope. Borrows used to gather state are dropped before awaiting graph work in the inspected continuations.

The plain scalar and application files now adapt to the causal continuations rather than maintaining parallel scalar/application evaluation drivers. Immediate scalar operators reuse `combine_operator`, whose shallow operands cannot revisit authored operand syntax. The one-literal service is bounded. Static pattern formation and causal replay retain different result needs but reuse the binder, matcher, ranker, selection, projection and replay-stage reduction. Direct supports use the existing retained support composition rather than an explanation replay.

The central legacy entry diagnostic and pre-entry guards prevent strict source execution from entering the older recursive resolver. The restored legacy-only binder `None` adapter explicitly refuses source-active formation. The positive fixtures assert both root and nested legacy audits; negative cases exercise unsupported/failure boundaries. These are stronger than merely starting a scheduler task around old evaluation. This review found no additional demonstrated old-route escape in the accepted fixture paths.

Normal `Session::resolve` and older semantic routes remain. Thus this remains an additive migration entry and does not satisfy the user's full one-evaluator/removal objective. Scope accounting between backlog outcomes does not change that fact. This review does not approve permanent duplicate evaluators or treat the strict entry as a completed production switchover.

Cache reuse separates reusable semantic outcomes from contextual resource failures. Source results cache successful closed results, while causal results remain keyed by their owned contexts within the graph. Selection/concept records retain the existing reusable boundaries; cycle/resource cases can reuse the session for an independent valid demand. The earlier mixed source/retained SCC correction and typed signature failure handling remain part of the reviewed foundation. Candidate replay uses the shared isolated stage adapter so concurrent check work is reduced without overwriting unrelated stage state.

## Disposition of early findings

The following closures are limited to the stated defects, not blanket semantic acceptance:

| Early item | Current disposition and evidence |
| --- | --- |
| C1: constructed causal results lost supplied causes/constructor links | Closed for the counterexample. Application completion joins supplied evidence and records the constructor link; `constructed_replay_and_nested_family_forwarding_preserve_causes` covers replay and nested forwarding. |
| C2: an earlier soft comparison failure hid a later independent hard failure | Closed for the counterexample. Each comparison result is checked for hard failure before the chain reduction; the scheduler-only forward/reversed comparison regression requires `E_CONSTANT_INVALID_VALUE` in both orders. |
| C3: pending scalar combination discarded semantic environment | Closed. Deferred scalar construction uses the request environment; the same authored expression in distinct bindings remains distinct on warm reads. |
| C4: formed family forwarding bypassed contract binding/defaults | Closed for exercised forwarding. Formed inputs enter the resumable causal binder and shared forwarding path; formal versus supplied defaults are distinguished. This does not establish the separately recorded omitted-default specialization-pattern case. |
| C5: membership errors were converted into false | Closed. Membership returns and propagates `UseFailure`; its budget/reusable-session primitive is present. |
| Initial first-step-only region proposal | Rejected design remains rejected. Current summaries carry whole conservative provenance anchors and retain exact eager composition as the definition. |
| S1: closed slice-shape representative discarded projected element value | Closed for the counterexample. Anchor facets remain exact and only strict descendants are compacted; the verify-enabled `closed_slice_shape_cannot_discard_projected_element_value` primitive exercises the original failure. |
| S2: structurally changed copies inherited source ancestry/certification | Closed for the counterexample. `record_base` requires equal term, environment, pack and links; changed environment/link and decorated/raw-pack negative controls are present. |

Closed-projector certificates are tied to exact immutable fallback uses or inductively certified constructors/views. Six closed aggregate facets alone do not grant a certificate. Caller-local proof pruning does not overwrite the canonical recipe. Projected slices retain their full slice provenance with checked offset normalization; mixed/unknown regions fall back to exact eager composition. Coverage compaction drops contained anchors rather than merging adjacent/overlapping intervals. Differential verification checks exact materialized sets, permission, complete coverage, and representative/exact-atom membership. These changes address the earlier invariant counterexamples. F3 is the separate accounting consequence of moving structural-anchor atoms to the exact path.

## Storage, proof and reporting evidence

The replacement storage integrates producers and consumers: source/captured rest and argument composition produce persistent views; semantic normalization, dependence/replay flags, eligibility and raw-use evidence fold immutable nodes. The inspected index path checks `usize` bounds before selecting a raw `u32` element, preventing the reported 2^32 wraparound. The eight-segment flattening fallback is absent. Dual hashes only choose candidates; equality still compares content and skips spans only on identical provenance. The forced-candidate primitive is an appropriate collision-safety control. Prototype-only contiguous reporting remains limited to its leaf-producing path. These properties are useful, but the AVL defect above must be fixed.

The active release log `ZT-Magenta-Growth-Final.txt` reports 6 passed, 0 failed and 1 ignored. Named 64-to-256 generators cover peeling, forwarding, fan-out, recursive constructors, mixed SCC retirement, and X14/X15 success/shared failure. Work includes storage, hashing, comparisons, yielded elements, tree nodes, normalization, Core lookups, source stores/dependencies, use evidence/environment work, projection, summary/path work and output traversal. The tests require every collected counter to stay within 4.5x, not only elapsed time. X15's term storage/hashing 262 to 1,030, comparisons 63 to 255, traversal 970 to 3,850 and node visits 1,294 to 5,134 are substantial improvements on that named path. They do not establish all construction histories or unmeasured consumers, and F3 requires corrected counting.

Reporting now prepares exact deferred witnesses explicitly before immutable observation. `report_retained_proofs` and parity use the same `Recipes` serializer; the serializer itself does not resume semantic evaluation. Preparation failure is exposed separately in parity output. The active correctness/history check requires no deferred placeholders for its requested roots, stable repeated output, no additional materializations on the second report, and no scheduler/admission reevaluation. Existing observer checks compare semantic work after explicit preparation and account for reporting separately. This is a defensible correctness boundary; it does not solve report growth.

**Required OPEN X17 is a reproduced failure.** `ZT-Magenta-Reporting-Current.txt` deliberately runs the ignored expanded report gate and records its failure: materialized atoms grow 12,288 to 196,608 (16x) and observer DAG nodes 27,118 to 357,200 (about 13.17x). Other allocation/proof/projection work also exceeds the bound. Keeping this ignored test visibly OPEN is honest, but it remains required work for performance completion. X14 and X15 likewise remain open until their full end-to-end obligations, including consumers/reporting and corrected storage invariants, warrant closure.

## Validation limits and remaining required work

The source goldens exercise all ten original fixture pairs and 140 unchanged expected rows, in both caller orders and warm repeats, with root and nested route assertions. Their manifest hashes are unchanged. New acceptance tests use the strict scheduler or bounded supporting primitives; no new old-evaluator acceptance test is needed to close these findings. The reviewer inspected the causal and regional corrections and ran only the concrete compiled storage probe above; the implementer owns broader regression, avoiding an equivalent duplicate run.

The frozen object's final broader regression is **not green**: it stopped at F3. Earlier successful or partial runs cannot substitute for corrected final-object validation. After remediation, run the affected tests/growth gates and appropriate broader regression, recording final totals and manifest integrity.

Beyond F3/F4, outcome-one closure still lacks the required expanded-report growth bound and the draft's explicitly unclosed pending-planning/indexing/candidate-key cases. Family result constraints explicitly decline; omitted family defaults in aliases used as specialization patterns are not established. Some formed family forwarding enumerates completed use packs without a recursive forwarding growth claim. These are limitations, not accepted semantic substitutions. The four existing ignored semantic tests and the existing timing test remain separately identified; no original fixture group is ignored. The broader production switchover/retirement also remains unfinished against the user's overall evaluator objective.

Grammar/parser, syntax/values dependencies and Python remain reference-only in this object. The shared storage/proof/reporting work is supported by the demonstrated variadic dependencies and measured X14/X15/X17 prerequisites. No unrelated scope expansion was identified. No commit or push is authorized by this review.

Final disposition: preserve the checkpoint and evidence, remediate F3/F4, then review those affected corrections and obtain corrected broader validation. Do not close outcome one, X14, X15, X17 or the full one-evaluator objective on this report.
