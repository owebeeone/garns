"""Phase 3 owner report. December 13, 2026. Stop at the failed growth gate."""
from gyld import Component, model, use
from execution_concepts import Source, Policy, Cites
from execution_baseline import Workspace, Design, Quality, PhaseZero
from candidate import Direction, Steps, Inputs, EarlierReviews
from comparison import InPlace, Growth, Mechanism, Timing

class Checks(Source):
    """Final local pair 93aab6c9 / da8c30ea. macOS 26.6.2 arm64, Rust 1.96.0."""
    command = 'In garns/native run cargo run --release --locked --offline -p garns_conformance --bin resolver_slice -- corpus, then substitute orders and work in turn. Exit codes 0, 0 and 1 respectively. Pass redirected work stdout to phase3/check.py with --work to check the failed bounds independently.'
    replay = '140 of 140 inputs pass, covering all W1–W3 controls, all 84 authoritative files and all 56 captures. All 16 generated programs pass. Across six order and temperature combinations there were 4176 corpus and 4116 generator position checks with zero failed passes. Repeated observations include shared scripts.'
    tests = 'Locked offline cargo test -p garns_engine in debug and release passed 13 each. In garns_conformance the 11 structure_lint and two tripwires tests passed. Strict all-target Clippy with --no-deps passed for engine. Dependency warnings remain. The locked offline workspace test build passed with --no-run.'
    syntax = 'Scope checker covering disabled branches passed 39 controls and checked 20 changed Rust files with four prior versions. One new braced test module. No broad migration claimed. Comparison lint is lexical and cannot establish absence of indirect diagnostic comparisons.'
    supplementary = 'Earlier debug suite for decl, kernel, engine, cases and conformance required the frozen oracle. It passed 253 tests with one inherited coarse timing check ignored. It began before the review repairs. Superseded release suite and intermediate order run were stopped to prioritise the final runner. No full release suite, other platforms, product or Python acceptance claimed.'
    size = 'Engine 4287 lines, 787 above target and 2713 below the hard stop. Conformance 3742, leaving 258 before twice its estimate. No source moved out of a crate for size accounting.'

class FinalReviews(Source):
    """Two independent returns on Steps.mixed before final growth adjudication."""
    semantic = 'Approved the bounded repair. The reviewer independently exercised 19 synthetic sources cold and warm on the repaired debug build. Both mixed orders reported E_MEMBER at 5:27 directly and through the alias. Owned-only cases selected Text. The fixed index error remained at 3:70.'
    safety = 'Approved the focused repair. Exact root forwarding retains the original caller view without double substitution or a new shared answer cache. Checked scope and test evidence. Both earlier reviews remain recorded. The lead owns the final growth comparison.'
    later = 'Full registration validation remains outside the thin evaluator. The candidate index represents declarations and does not settle registration diagnostics. Preserve the Phase 2 follow-up for 4.3. General expressions, graph probes, unsupported exits and public diagnostic rendering still require their own evidence. None is the measured reason for this stop.'

class Disposition(Policy):
    """Decision requested from the owner. No implementation authority beyond Phase 3."""
    ledger = 'Phase 3 NO-GO at 93aab6c9 / da8c30ea. The new runner passes 140 files and 16 generated programs in six passes including 15 authoritative cases missed by the comparison. Six of eight growth pairs pass. Peel and x14_projected each fail six limits.'
    resolution = 'Hold both experimental lanes locally. Under Design §4 a single failed growth family returns the choice to the owner. Do not proceed to Phase 4 or promote the in-place probe. No discrepancy ledger changes. No kernel or query contract amendments.'
    recommendation = 'Seek a separate, narrow experiment on shared projection. First measure reuse of unchanged subtrees and delayed rebasing at the engine boundary. Hold width and fanout independently fixed, then increase both. Keep caller identity, exact element paths, facets and mandatory fault anchors. Bring any necessary kernel or key change back for review before implementing it.'
    evidence = 'Retain the mixed-pack and failed-receiver controls, independent width and fanout checks, the 140 files, all 16 programs and every original cost bound. Require the entire gate again. A deeper legacy repair remains a separate option requiring a reviewed plan.'
    cites = Cites[Direction, Workspace, Design, Quality, PhaseZero, Steps, Inputs, EarlierReviews, InPlace, Growth, Mechanism, Timing, Checks, FinalReviews]

@model
class PhaseThreeOutcome(Component):
    ruling = use(Disposition)
    authority = use(Direction)
    design = use(Design)
    workspace = use(Workspace)
    quality = use(Quality)
    baseline = use(PhaseZero)
    commits = use(Steps)
    inventory = use(Inputs)
    previous = use(EarlierReviews)
    legacy = use(InPlace)
    costs = use(Growth)
    investigation = use(Mechanism)
    elapsed = use(Timing)
    results = use(Checks)
    reviews = use(FinalReviews)
