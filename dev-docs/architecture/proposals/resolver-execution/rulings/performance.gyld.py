"""Owner amendment to the sequence after the Phase 3 report. December 13, 2026."""
from gyld import Component, model, use
from execution_concepts import Source, Policy, Cites
from execution_baseline import Design, Quality

class PerformanceDirection(Source):
    """Owner voice instruction following the benchmark explanation."""
    request = 'Move resolution of the Phase 3 performance issue to the end of the project.'
    evidence = 'phase3/outcome.gyld.py and phase3/comparison.gyld.py at 93aab6c9 / da8c30ea. All required answers passed. For fourfold input, dependency iteration visits grew 16.27 and 15.23 times against the 4.5 limit.'
    outcome = 'ddfc62eaeae20ec0a70af5894a5c5505d25022937050aa156244a47df408973f'
    work = '21b63b285f290623d9486a4bffc368a7ed982167f7be2ce6cbbc26312523118a'

class Deferral(Policy):
    """This owner ruling supersedes the stop for the two measured regressions only."""
    scope = 'scheduler/work:peel scheduler/causal_work:x14_projected'
    next = 'Phase 4 is next. The Phase 3 NO-GO remains the original measurement. The owner has deferred its performance blocker to the final task after Phase 6.'
    gates = 'For SliceGate, EngineGate and ProductGate, keep measuring and reporting these two failures separately. Carry the known excess work through the intervening gates. Keep all correctness checks, other growth limits, size and review requirements. Record new regressions separately.'
    continuity = 'Preserve the pinned baseline pair, generators, probes, timing recipe and work measurements through cutover and oracle review. The old comparison can run from the isolated historical revision if the oracle is retired.'
    authority = 'Scheduling only. Implementation, product switch and oracle removal retain their existing authorisation requirements.'
    cites = Cites[PerformanceDirection, Design, Quality]

class FinalPerformance(Policy):
    """Last task after the Phase 6 retirement decision, including a decision to retain the oracle."""
    after = 'Retirement'
    owner = 'Resolver lead'
    output = 'Resolve the excess work in recursive pack peeling and repeated dependency projection. Investigate repeated path traversal without assuming a specific fix.'
    accept = 'Rerun all growth generators at both sizes under their original limits. Require all outcomes and bounds to pass, including both deferred families. Repeat the mixed-pack and mandatory-operand controls, full correctness comparison and cold and warm order checks. Compare elapsed resolution times with the pinned baseline. Report any remaining gap before closing the project.'
    cites = Cites[PerformanceDirection, Design, Quality]

@model
class PerformanceSchedule(Component):
    source = use(PerformanceDirection)
    design = use(Design)
    quality = use(Quality)
    sequencing = use(Deferral)
    last = use(FinalPerformance)
