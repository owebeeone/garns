"""Exact position sets for resolver dependencies, 13 December 2026."""
from gyld import Component, model, use
from execution_concepts import Source, Policy, Cites
from execution_baseline import Design, Quality


class CompactBasis(Source):
    """Scoped extension of the earlier engine work."""
    previous = 'e83550daba292b019176f049b9e943c0821102f4 103ccfba199e54d9086c22cabb2e065bd5176fe5'
    prior = '5b7d3cbaa9ccb93ccb4cf07b7f4ca2e94f12bf80e9535f1da93cb30060346aa6'
    authority = 'The owner approved the kernel extension recommended in final/result.gyld.py and asked to resolve the four remaining performance issues. Apply rulings/performance.gyld.py with the existing work bounds and minute-scale limits. Preserve the Phase 6 reference decision.'
    scope = 'Kernel dependency representation and operations, engine proof construction, substitution and regression tests in the local resolver-redesign lane. Root Gyld records and evidence check here. Query keys, public compiler contracts, language, corpus, oracle, product facade, dependencies and limits unchanged.'
    cases = 'structural_paths/walk scheduler/causal_work:x15 scheduler/causal_work:x15_fixed probe_sources/shared_constructor'


class Representation(Source):
    """Preserve exact coordinates and share only demonstrated equal structure."""
    paths = 'A trie leaf can identify a root, facet and common path suffix with ordered spans of positions. Individual insertions and bulk construction use the same canonical form. For suffix validity, split even and odd starts so alternating advances can keep the precise end of each slice. Whole-pack validity never absorbs a distinct suffix. The R21 counterexample still passes.'
    projection = 'Use the existing complete site when it covers every coordinate. Share aligned subranges through the ordinary projection memo. Otherwise, project spans through a verified direct path or a written prefix and its forwarded tail. Keep the offset of a returned pack. Fall back to point lookup for unsupported images. Preserve conjunctions and zip witnesses. Sparse caller comparisons inspect only changes intersecting each span.'
    constructors = 'Require every element to have the same match prototype and its own successive position. Walk supported unary paths once and record every position. Keep ordinary descent for replay and unsupported paths. A nested image can be shared across materialized children only after checking exact equality. Intern unary application chains sharing the same dependency fields, retaining each symbol, term and leaf. Rebuild normally if forwarding attaches children.'
    review = 'Independent reviews covered merge order, the cursor, failure handling, projection and repeated match paths. They identified the non-root slice fallback, repeated path realization, eager traversal and arithmetic overflow. Guard the rebased coordinate, index already realized paths, iterate one interval at a time and check cardinalities. A one-condition test avoids forcing a deferred conjunction.'
    tests = 'engine/tests/position_runs.rs compares overlapping runs to concrete sets, crosses moving and constant ends, removes positions and checks rejection where only a later position matters. Engine unit tests compare compact projection against ordinary lookups, including nonuniform children, and check each link through substitution. Repeated callers initially lost reuse. Reinstating complete-site priority and splitting overlapping inputs restored it.'
    limits = 'Disjoint positions can still require many spans. A sequence retaining every sparse prefix may store the sum of their interval counts. This is an unmeasured scaling risk outside the four workloads. If seen in real inputs, measure persistent sparse updates separately before changing representation. No new work limit or dependency is implied.'


class Measurements(Source):
    """Evidence from the candidate source tree and original measurement driver."""
    pair = 'f6afe4757e5f1a0bc2fb9b92a342a6d8838f3d24 2e48f7e5da3bc5cbecd7928b7a90ec842a62c45c'
    release = 'c2022be2b8d07bdae78892e40016e744f93cb6f5668596262cc347d0745e4213'
    tested = '6d72166cf5c15fbbc9eb93235f12ad0976636c46604a6da2c3170c8335d5a95b'
    differential = '1d07e2fdf94eb24d1fbaab9e992b89529b275720e4e6912f46a0a66b3d2999ed'
    combined = '3f69da0b707a9b8935be7dd966698cdf226e49a5fa33d02901a6ead6dc8a5b85'
    orders_digest = '24bf4e194123a88151d1f73454ce36b24cc3f5f8e218144209cd76058d0779ca'
    timings = 'da2c0d8c9a25db86d36090c505f57c16c28ec7b167d8a4108567803f6b59c869'
    scope = 'Twelve Rust files, 1081 additions and 70 deletions. Kernel 13893 physical Rust lines below 14000. Engine 12820 above the 12000 target and below the 24000 ceiling. The source check inspected 12 current and eight prior files including disabled code. Two new test modules use enclosing compilation boundaries. No broader migration claimed.'
    comparison = 'All 315 kernel and engine tests plus 13 structure and tripwire checks passed, including wrapped_bindings_preserve_their_owner and index_operand_is_mandatory_after_failed_receiver. Clippy passed for both crates with dependency warnings. Phase 4 replay was byte-identical to the prior result. Of 1152 scripts, 1125 matched directly, 18 differences were reviewed and nine intended, leaving zero open. The 831 reviewed Phase 6 cases passed again.'
    product = 'All 442 resolver tests passed with both timing checks and an additional child-process result. The fresh Python 3.13 wheel passed 1036 unit tests. All 76 graph and import checks and two production graph probes passed.'
    growth = 'All 102 registered pairs passed all 60 metrics on Apple Silicon. The eight controls repeated on ZT-DABEEST agreed exactly, including all four cases above. Use phase4/measure.py and phase4/receipts.py with the original registry. Retain the six original source exclusions. Set iteration counts visits to represented spans and concrete cursor steps. Allocation counts the span records and trie nodes. No limit changed.'
    visits = 'Set iteration visits at 64 and 256 for walk were 269399 and 1096523, for x15 478526 and 1952290, for x15_fixed 573962 and 2338414. The highest ratio across all 60 metrics in these cases was 4.080. The previous large cases took 28485069, 75094539 and 75477494 visits respectively.'
    shared = 'At 256 and 1024 the shared constructor used 480704 and 1921472 iteration visits and allocated 225656 and 892278 set nodes including span storage. Previously at 1024 it needed 224111500 visits and 273731192 nodes. The registered pair completed on ZT-DABEEST in 0.758 seconds, previously 218.678 seconds. Single runs under different host loads. The separate final/compare.py exact check confirmed Integer for A and B on both passes at both sizes.'
    orders = 'All 1224 cold and warm checks passed at both sizes under Recorded, Reverse and OneSessionPerQuery. ZT-DABEEST ran the original driver on 100 complete pairs. As in the previous review, supports/positive and supports/work:consumers used whole scripts for the first two orders and contiguous blocks of at most 128 independent fresh sessions for the last. The final/orders.py checker verified coverage of all 513 and 2049 query positions in each. Each driver invocation had a five-minute guard.'
    elapsed = 'Use final/compare.py LANE time with phase3/timing.rs and da8c30ea resolver sources against the same shared declarations. Fresh sessions on this Mac, one warm-up round excluded. Median milliseconds over three rounds, at 64 then 256. scheduler/work:peel reference 4.006 and 14.994, candidate 27.084 and 133.008 (8.87 times reference at 256). scheduler/causal_work:x14_projected reference 10.084 and 41.793, candidate 39.323 and 180.443 (4.32 times reference at 256). Elapsed time remains a comparison, without a separate time threshold.'


class Gate(Policy):
    """Decision under the unchanged growth contract."""
    conclusion = 'Close the four outstanding growth findings under the approved criteria. The comparison still shows slower absolute performance on the two Phase 3 examples. Preserve the excluded oracle and the Phase 6 coverage gaps. No release, promotion or oracle removal follows from this decision.'
    cites = Cites[CompactBasis, Representation, Measurements, Design, Quality]


@model
class ResolverPerformance(Component):
    design = use(Design)
    quality = use(Quality)
    basis = use(CompactBasis)
    representation = use(Representation)
    evidence = use(Measurements)
    gate = use(Gate)
