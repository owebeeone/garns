# ZT-Magenta affected-remediation review 6

Date: 2 November 2026. Same single independent reviewer; one implementer. This is the focused correction review requested after `ZT-Magenta-ReviewCode-4.md`, building on that coherent-batch review and the intervening early invariant checks. It is not a fresh broad review or acceptance of unfinished outcomes. No production edits, staging, commit, push or stash application were performed by the reviewer.

## Verdict and reviewed object

**GO for the affected corrections as an incomplete, uncommitted checkpoint. P2-F3 and P2-F4 are closed. No new P0/P1/P2 finding was identified in this affected review.**

**NO-GO for outcome-one completion and for the overall one-evaluator/removal objective. X14, X15 and X17 remain OPEN.** Passing the new named report gate does not close those findings or the remaining semantic/consumer coverage. The older general resolver and production routes still exist.

Reviewed manifest: `ZT-Magenta-ReviewObject-6.json`, SHA-256 `2c452d9115887dbe68bc5352832f8353b49d4e9bd75418057d9d7bee9db1783b`. All 48 Rust file hashes and the same 20 fixture source/expected hashes matched at review start and at the final integrity check. Workspace/GARNS baseline heads remain `c7d5eabed00d56ec742dadc9158df97ed16e1a36` / `eb38b3fed1be357dd6d41d8b67e8fd8117d23f5e`. Preserved M4C-W1 reference stash remains `stash_unix_ms_1793532795602`; this review did not apply or otherwise alter it.

The affected scope is exact structural-projection accounting, physical AVL representation versus public content identity, exact set-DAG materialization, local pack admission/validity premises, removal of redundant Store/array copies, and their accounting/tests. Workspace/member instructions, the operator's single-reviewer/no-commit directions and the delivery policy continue to control. No grammar, parser, syntax/values dependency or Python change was introduced for this correction.

## Finding closure

### P2-F3 — structural projection accounting: CLOSED

The exact `Summary.roots` loop now increments `support_structural_atoms` when the projected atom has a structural path. The summarized-region and eager paths retain their accounting. This counts performed structural work after the S1 representation correction rather than weakening the old regression.

The originating unchanged `g6au_retained_packs::pack_callee_of_a_support_guard_is_composed_on_the_retained_route` now passes, as do all six tests in that target in `ZT-Magenta-Regression-5.txt`. Its former .4 failure remains recorded in `ZT-Magenta-Regression-Final.txt`; that historical log is not a current-tree failure or current-tree validation.

### P2-F4 — canonical content lookup invalidated AVL heights: CLOSED

Internal AVL joins and range recursion now intern only physical Leaf/Concat structure. A physical node's height cannot collapse to an unrelated equal-content leaf during recursion. `branch` asserts balanced children, lengths use checked addition, and public `pack`, `sub` and `concat` boundaries publish collision-checked content identities separately. Immutable physical nodes remain available for read-only folds; the inspected Store consumers do not expose those child IDs as independently constructed semantic packs. Semantic normalization folds them into canonical semantic pack identities.

The public leaf path checks content before allocating a redundant physical node, preserving the contiguous prototype's established layout behavior. There is no segment-cap flattening fallback. Existing content equality continues to check elements and skip only identical provenance; neither physical nor public interning treats a hash match as equality.

The new tests cover the originating balanced-64 plus preseeded-flat-suffix example, its prefix mirror and slice-seeded histories, inspect every stored Concat's height and length invariants, verify public equal-content identity, and measure construction/range work. The reviewer independently compiled the frozen `packs.rs` through `rustc --test` stdin into a scratch executable outside the workspace, replacing only the `crate::intern::{Map,map}` import with an equivalent standard `HashMap` alias/helper. **All eight storage primitives passed**, including seeded history invariants/work, forced dual-hash candidates, Thue-Morse controls, checked 2^32 indexing and logical-capacity rejection. No workspace code was edited for that check.

This correction removes the demonstrated height-collapse mechanism. It does not establish global linearity for every pack workload; physical join/range structure can have logarithmic overhead, explicitly bounded separately by its primitive gate.

## Exact mapper and negative boundaries

The report materializer now maps the persistent input-set DAG instead of repeatedly enumerating each growing suffix. Its global cache is restricted to direct `Element(Root(single pack formal), i)` subtrees. Applicability requires a pack formal and a concrete semantic `Term::Pack`; projected list origins are explicitly declined. Uncertified raw segments and unsupported origins decline the descriptor, retaining the whole eager fallback.

Root, Slice, nested and ambient atoms use the existing exact projector/abstraction path. Any ancestor containing one remains nonreusable, while supported descendants can still reuse their own cached images. This prevents a Root Validity result from one use context being borrowed through an otherwise identical element mapping in another context. No permission boolean or failure is cached. Cached supported images contain the complete normalized target provenance and abstract decoration.

Only the final segment's endpoint is omitted from the descriptor. Each cached image records its maximum required input length, propagated through unions and validated against the current pack length on every hit. Element arithmetic is checked. A shortened input that no longer contains a cached element fails rather than reusing the earlier result. New target atoms are unioned through canonical set operations; source trie prefixes are not incorrectly reused after changing atom keys. Mapping remains simultaneous, so newly produced atoms are not transformed again.

Descriptor hashing is now explicit and collision-safe: all candidate segment contents are compared after a hash match. The interner stores `Rc` descriptors without cloning their segment vectors. Descriptor hashing, comparisons, segment scans, mapper visits, hits, retained descriptors, retained segments and image entries are exposed to the growth collector. The linear segment lookup remains linear, but every examined segment is now charged; it is no longer a hidden scan. The measured descriptor population on the named report generator is three descriptors/four segments, not evidence for arbitrary segmentation costs.

The focused primitive compares mapped and unchanged eager exact sets with varying Root Validity contexts, demonstrates supported descendant cache hits without caching their mixed ancestor, and requires both routes to reject the shortened input. Eager composition remains the semantic permission owner and differential exact-set definition. The existing input/join/closed report schema is preserved; no reference-only report consumer was changed.

## Pack Kind and validity premises

Successful `Slot::Pack` admission no longer adds a Kind premise. This follows the existing `Store::admit` owner, which accepts that slot without reading an operand facet. The model has no scalar `Category::Pack`. Fixed-slot admission retains its Kind/constraint premises.

The local validity rule is now explicit rather than equating payload Value with formation Validity:

- Raw pack construction aggregates the selected completed children's Validity facets using the existing immutable range-proof machinery.
- Nonempty opaque projected views consume their supplied parent's formation-validity interface, including view decorations. This is an interface premise, not a claim that its proof equals the union of selected raw children.
- Empty views fold to closed before projected decorations; shape and earlier expansion/formation failures remain separate.
- Captured-rest construction retains Value, joins validity with shape, and gives its known non-scalar wrapper closed Kind. Slice projection preserves parent Kind/Validity as interface facets while retaining its separate Value/Shape and existing structural metadata.

The previously raised empty/decorated-empty counterexample is covered. Additional controls preserve token-bearing payload Value and element Kind/Member while keeping closed child validity closed; nonempty decorations still contribute validity. The excluded-child case is now tested explicitly: a raw tail excluding a validity-bearing child has a closed selected-child fold, while the opaque projected tail retains its original formation interface. The test checks the intended rejection-permission distinction and that an always-hard error remains hard. This deliberately documents different use provenance; it does not assert construction-independent equality of causal proofs.

The scheduler-only `failed_prefix_formation_precedes_tail_construction` regression additionally requires a soft dependent prefix failure to reject its candidate, a successful prefix to select it, and an independent invalid prefix to remain `E_CONSTANT_INVALID_VALUE` before tail wrapping, in the common both-orders/warm harness with empty root/nested legacy audits. This is more than eager/deferred parity after changing both implementations.

Closed-projector certification was not relaxed. Aggregate closed facets alone do not certify arbitrary structural descendants. Existing environment/link/certificate and regional exact-anchor safeguards remain the reviewed foundation.

## Copies, accounting and measured reporting bound

`Store::pack` forms its ID vector once and passes a borrowed view to semantic-array normalization before moving that vector into raw storage. Read-only eligibility/projection consumers use counted array element access instead of copying full backing arrays. Persistent-node flags and semantic identities still fold immutable nodes in dependency order. Physical structure, publication caches, internal joins/ranges, powers and array traversal are included in the relevant storage/work counters.

`ZT-Magenta-Growth-6.txt` records **7 active release tests passed, 0 failed, 0 ignored**, including report measurements at 64/128/256. Representative report counters are:

| Counter | 64 | 128 | 256 |
| --- | ---: | ---: | ---: |
| Materialized atoms processed | 508 | 1,020 | 2,044 |
| Emitted report DAG nodes | 6,830 | 13,932 | 28,394 |
| Mapper steps | 24,903 | 52,110 | 108,597 |
| Descriptor comparisons | 310 | 630 | 1,270 |
| Descriptor hashing | 190 | 382 | 766 |
| Retained image-cache entries | 752 | 1,647 | 3,566 |
| Image-cache hits | 555 | 1,258 | 2,793 |

The active gate retains 4.5x for the collected work/output/Store/set fields and explicitly uses 6x for new cache-entry storage and cache-hit counts. Hits are also charged in mapper work. **Cache entries are real retained storage**, not diagnostics-only storage to omit from the assessment. The bound is consequently not a uniform 4.5x claim over every storage field.

This is acceptable measured regression evidence on the named range. The middle point is informative; it does not prove an asymptotic `n log n` bound or exclude quadratic behavior for all future sizes/shapes. The original failed 4.5x/expanded-materialization evidence is preserved rather than relabelled as passed. X17 remains open. Exact report preparation/observation remains separate from scheduler semantic execution, and the shared Recipes serializer remains the observer. Repeated-output stability is the demonstrated history control here; this report makes no new universal observer-determinism claim.

## Validation provenance and remaining status

- Frozen .6 focused run, `ZT-Magenta-Affected-6.txt`: 66 library tests, 7 scheduler-growth tests and 25 scheduler-variadic tests; **98 passed, 0 failed, 0 ignored**.
- Frozen .6 release growth, `ZT-Magenta-Growth-6.txt`: **7 passed, 0 failed, 0 ignored**.
- Reviewer isolated frozen storage module: **8 passed, 0 failed**; targeted closure evidence, not a duplicate resolver-wide run.
- Implementer broader `--no-fail-fast` run, `ZT-Magenta-Regression-5.txt`: reported completed exit 0 with 47 result records, **432 passed, 0 failed, 5 ignored**. The implementer explicitly disclosed that queued targets compiled while final corrections/tests were settling. This is broader regression evidence, **not a claim that every target was run from frozen manifest .6**. The subsequent frozen .6 affected/release runs cover the interner/accounting/control changes; this affected review inspected that correction boundary instead of duplicating the broad suite.

The unchanged ten fixture pairs retain their 140 expected rows and strict scheduler entry, both caller orders, warm reads and root/nested routing assertions. No new old-evaluator acceptance test was required or added for these corrections. Manifest hashes tie the reviewed sources to that unchanged fixture population.

The broader incomplete-status dispositions from ReviewCode-4 remain in force: pending planning/index/candidate-key cases, family result constraints, omitted defaults in aliases used as specialization patterns, uncovered recursive formed-family forwarding costs, older consumers and broader production switchover/retirement are not accepted as complete. The original five ignored tests remain separately identified; the named report gate is now active. Grammar/parser and dependencies remain reference-only.

The code findings blocking the previous checkpoint have been corrected and their affected review is complete. Preserve this reviewed uncommitted checkpoint and evidence without treating it as completion of outcome one, X14/X15/X17 or the user's full evaluator objective. No commit or push is authorized by this verdict.

Final explanatory-artifact check: `ZT-Magenta-Outcome1-Draft-6.md` accurately distinguishes the 6x cache-storage exception, measured three-size evidence, unchanged five-test ignored inventory, broader settling-tree provenance, and frozen affected/release runs. Its open-outcome language agrees with this verdict. Final .6 manifest recheck found zero drift across all 68 code/fixture entries.
