"""Standalone kernel gate at the corrected local pair. December 12, 2026."""
from gyld import Component, model, use
from execution_concepts import Source, Policy, Cites
from execution_baseline import Design, Quality
from mandate import Direction
from candidate import Steps, KernelChecks, Carry
from review import IndependentJudgments, Occurrences, KeyRepair, RegistrationEvidence
from followups import DeclarationLint, EngineBoundary

class FinalCandidate(Source):
    """Second correction after the rejected Steps.binding pair."""
    pair = '1091980d62e0d59ddd04bb4e1c43bb61082a9af9 9d3880b41b3210df25244187d24909ec23b9d055 481 61'
    change = 'MatchRecord::inputs() exposes an occurrence graph. Repeated structures refer back to the first walk and rebase child paths on demand. Keep each position, input facet and deferred expression site while sharing semantic work. On rejection retain only the decisive evidence.'
    controls = 'kernel/tests/replay.rs exercises two slots with repeated fixed sequences [5,5] and [5,7]. A depth 64 shared binary input took 130 matcher steps and 129 stored paths. Following the far right added 63 paths. A separate 4096 by 4096 pending example took 8193 steps, 8192 paths and one semantic check.'
    size = '13483 Rust lines in kernel, 7913 under src including inline tests and 5570 in integration tests. The 7000 estimate is exceeded by 92 percent. There are 517 lines left before twice the estimate. Decl 3231/3224. Engine 984/12000, cases 1439/800 and conformance 3124/2000 are unchanged.'
    kernel_lines = 13483

class SecondReview(Source):
    """Independent returns on FinalCandidate.pair after both corrections."""
    semantic = 'GO. Normalized shared and wrapped patterns agree including sequence keys. All four sites and typed Kind and Value survived. A separate probe checked 12288 occurrences in 4096 nested combinations. All 10240 binding schedules and a 513-node depth, eviction and retry probe passed.'
    safety = 'GO. The earlier alias probe now sees one candidate and a duplicate. Two roots sharing a depth 9 binary graph retained 2048 deferred occurrences and both facets with one semantic pair. Single-branch checks at depths 64 and 256 used 134 and 518 matcher steps. The depth 65536 limit, cache and component checks repeated successfully.'
    additional = 'Separate synthetic matrices on matching and binding sources included 4680 alias masks, 18720 deferred combinations with 144448 replay positions, 32 rejection controls and the earlier 48422 binder schedules. These are focused probes outside the permanent suite.'
    scope = 'Both reviewers independently passed the 209 active tests and twelve structure and freeze checks. The lead owns reference and production checks. Reviewers gave no product or cutover ruling.'

class GateChecks(Source):
    """Local evidence. Counts are separate runs with overlap."""
    standalone = 'On the KernelChecks platform, locked offline debug and release each passed 193 kernel, seven decl and nine engine tests. One inherited coarse timing test ignored per profile passed separately in debug at 0.1595 and 0.7460 seconds. The carry inventory and explicit exclusions in Carry still apply.'
    integrity = 'Kernel rustfmt and strict all-target Clippy without dependencies passed. Ten structure checks and two freeze tripwires passed. Syntax checks including disabled branches scanned 47 changed Rust files against 18 prior versions, with 39 checker controls. Only the 14 visibility widenings differ across 14 moved files. The pack store is byte-identical.'
    product = 'Workspace test build and doctests passed. Fresh locked offline tests for resolver, decl, values and syntax with two test threads passed 576 with one ignored. Frozen oracle passed 563 with one ignored. All 1273 JSON captures match Phase 1 by filename and bytes.'
    digest = '944e4242ec439162e4978cdee1fd7c195d1926a3c2d78f289250a6b2b97c7c6b'
    recipe = 'Hash the concatenated sorted filename bytes, NUL and raw SHA256 of each JSON file with SHA256. Use GARNS_CAPTURE_DIR pointing to a fresh directory for locked offline cargo test --manifest-path oracle/Cargo.toml --no-fail-fast -- --test-threads=2 in garns/native.'
    earlier = 'Earlier product and oracle runs hit timing assertions on diagnostic provenance or import chains. Focused repeats and the separate full runs above passed. An overlapping workspace run also reported a kernel doctest import error during extraction. Fresh builds passed. No thresholds were changed. These timings cannot establish comparative performance.'
    comparison = 'The required-oracle cases and conformance run passed 42 tests on the unchanged comparison inputs. The evidence scripts checked 986 captures and 166 authoritative cases including one oracle-based expectation. The 19 historical discrepancies persist. No new engine outcomes were compared.'

class Disposition(Policy):
    """Gate 2 only. No permission for Phase 3 is inferred."""
    ledger = 'Phase 2 GO at 1091980d / 9d3880b4. Standalone kernel and declarations pass both profiles and both independent reviews. Zero new engine runner cases claimed.'
    resolution = 'Accept the exclusions in Carry because they require retired test helpers or actual engine projections. Keep the surviving portions tested here and retain the deferred obligations in the named later steps. Keep the rejected review as evidence. Neither correction alters the frozen evaluator or adjudicates its historical behavior.'
    next = 'Recommend a separately authorised Phase 3 slice. Consume MatchRecord::inputs() for every required position. Deduction.checks counts distinct semantic work. The first walk alone misses repeats. Preserve sharing or prune on demand since flattening can be exponential. Monitor kernel size at every change. Keep registration discrepancies for 4.3.'
    boundary = 'Local resolver-redesign commits only. No switch of product evaluator, changes to the discrepancy ledger, external publication or Phase 3 work. No cross-platform or Python suite claim.'
    cites = Cites[Direction, Design, Quality, Steps, KernelChecks, IndependentJudgments, Occurrences, KeyRepair, FinalCandidate, SecondReview, GateChecks, DeclarationLint]

@model
class PhaseTwoOutcome(Component):
    authority = use(Direction)
    design = use(Design)
    quality = use(Quality)
    steps = use(Steps)
    checks = use(KernelChecks)
    inventory = use(Carry)
    first = use(IndependentJudgments)
    sharing = use(Occurrences)
    keys = use(KeyRepair)
    later = use(RegistrationEvidence)
    lint = use(DeclarationLint)
    boundary = use(EngineBoundary)
    revision = use(FinalCandidate)
    reviews = use(SecondReview)
    evidence = use(GateChecks)
    decision = use(Disposition)
