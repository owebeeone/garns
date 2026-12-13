"""Time policy and measured work at the clean Phase 4 implementation."""
from gyld import Component, model, use
from execution_concepts import Source, Policy, Cites
from execution_baseline import Design, Quality
from performance import PerformanceDirection
from approval import OwnerApproval, AdditionalPerformance
from measurement import GrowthRuns
from steps import StepHistory, StepEvidence

class TimingInstruction(Source):
    """Owner feedback on December 13 after a long shared constructor run."""
    request = 'Keep a timeout on the order of minutes unless there is a good reason to run longer.'
    context = 'The lead chose the 90-minute limit. The runner stopped the first full-size attempt at that limit. A second attempt with a memory guard alone was stopped manually after approximately 74 minutes of CPU time. Neither produced a complete measurement. This was a benchmark harness decision independent of the configured resolver depth limit.'
    bounded = '6caf3c9533538ac24ff29021dcdae012c18fe6a3edefae9c8a18496d81a2fa77'

class TimeBudget(Policy):
    """Operating choice for individual resolver benchmarks."""
    default = 'Use python3 -B bounded.py LANE work NAME. Give each driver five minutes by default. The lead chose this duration to implement the owner direction. Keep memory safeguards appropriate to the host. A longer allowance requires a concrete reason and a finite budget before starting. Avoid automatic retries.'
    implementation = 'The wrapper uses the pinned measurement build and driver. The time budget starts after compilation. A timeout exits 124 with no result. Reject zero seconds and unexplained extensions. The correct and deliberately wrong work controls, order control, registry digest and timeout path were checked.'
    scope = 'This is a scheduling safeguard. It does not change the six-pass correctness comparison, the work limits or any language behaviour.'
    cites = Cites[TimingInstruction, Design]

class InterruptedGrowth(Source):
    """Post-approval results at StepHistory.step19, separate from the historical draft."""
    combined = '441581f5b3de34138d413144f99dd1ab1365e98810879eb33bc152a3a9c0a1ab'
    receipt = 'Use check.py LANE --interrupted PLAN MEASURED CONTROLS on this partial run. The receipt requires the original plan and exactly 101 rows. It cannot pass --pairs, which continues to require 102. Eight Apple Silicon controls matched Windows across both answers and all 60 counters. Concurrent elapsed times do not supply a speed comparison.'
    status = 'The integrated release on ZT-DABEEST returned the expected answers at both sizes in 101 of 102 pairs. Of these, 69 were within limits and 32 exceeded at least one. All 32 exceeded work.node_visits. The six original generator omissions remain unchanged.'
    scheduled = 'Of the original two, scheduler/work:peel exceeds the limit and scheduler/causal_work:x14_projected passes. All 22 additional excesses from GrowthRuns.additional recur. The other nine are structural_paths/walk and nested_tail, both member_values/chain cases, pack_expressions/guarded_tail, packs/count, probe_sources/selected_peeling and scheduler/causal_work:x15 and x15_fixed. These nine are newly measured, with correct outcomes.'
    pending = 'Only probe_sources/shared_constructor remains incomplete. The registered pair uses 256 and 1024. The largest case repeats the same deeply nested alias pattern in 1024 positions. No conclusion about the unobserved result follows from the timeout.'
    sample = 'An exploratory driver varied only the generator size in scratch space. Both answers were correct at 48 and 192. Set iteration visits grew from 18629557 to 1013785413, over 54 times for fourfold input. This evidence identifies severe excess work. It cannot establish the full-size answer.'

    diagnostic = 'A five-minute bounded diagnostic on the same Windows release varied only the starting size to 64. The 64 and 256 pair completed together in 116.52 seconds. Both results met the registry expectations. At 64 all 60 metrics agreed with the earlier local sample. From 64 to 256 set iteration visits grew from 41932037 to 2368381549. The 256 result is observed separately. The 1024 result is unknown and the registered pair remains incomplete.'
    diagnostic_sha256 = 'f4114c56ae8d3629ee8ff8898f57d035d66794b90e83cc146600559f71fccde6'

@model
class PhaseFourTiming(Component):
    instruction = use(TimingInstruction)
    budget = use(TimeBudget)
    design = use(Design)
    quality = use(Quality)
    owner = use(OwnerApproval)
    previous = use(PerformanceDirection)
    review = use(GrowthRuns)
    policy = use(AdditionalPerformance)
    build = use(StepHistory)
    evidence = use(StepEvidence)
    timing = use(InterruptedGrowth)
