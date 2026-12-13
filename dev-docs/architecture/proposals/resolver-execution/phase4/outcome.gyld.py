"""Phase 4 exit under the owner's final timing amendment."""
from gyld import Component, model, use
from execution_concepts import Source, Policy, Cites
from execution_baseline import Design, Quality
from performance import PerformanceDirection, FinalPerformance
from approval import OwnerApproval, AdditionalPerformance
from measurement import GrowthRuns
from steps import StepHistory, StepEvidence
from timing import TimingInstruction, TimeBudget, InterruptedGrowth

class LastPairDecision(Source):
    """Voice direction on December 13, after the incomplete benchmark report."""
    ruling = 'The owner accepted moving the unfinished 1024-argument shared-constructor check to the end and proceeding with Phase 5. This changes the earlier timing requirement only for that single unfinished measurement.'
    basis = 'PhaseFourTiming at 8f90ede69a9bdb54ace8a1649fe7cd0d177e4c15ce954984ed1f491067335eaa. The 256 answer was correct in a separate bounded check. The 1024 answer remains unknown.'

class EngineExit(Policy):
    """Session evidence is complete. The final task must still prove full-size correctness."""
    ledger = 'Phase 4 GO under amended schedule at c16ac264 / bda5dfe3. From 597 initial direct passes to 1125 direct plus 18 reviewed and nine intended. All 140 rows and 26 probes pass. No unresolved session case. Two independent reviews and size checks complete.'
    carry = 'Keep 32 verified excesses, the previously deferred projected control that now passes, and the incomplete shared_constructor pair visible. After Phase 6 resolve performance and run all 102 original pairs, requiring correct answers at both sizes and the original bounds. Retain short driver timeouts. No pass is inferred for an interrupted job.'
    next = 'Phase 5 facade in the engine and resolver with Cargo wiring, then one reversible product transition with the specified tests and examples. Preserve the kernel and query contract, parser, Python sources, existing evidence and external dependencies. Verify all 5.4 checks before committing the switch.'
    cites = Cites[LastPairDecision, OwnerApproval, Design, StepHistory, StepEvidence, InterruptedGrowth]

@model
class PhaseFourExit(Component):
    direction = use(LastPairDecision)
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
    final = use(FinalPerformance)
    decision = use(EngineExit)
