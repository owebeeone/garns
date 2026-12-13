"""December 12 disposition of the depth question in the execution proposal."""
from gyld import Component, model, use
from execution_concepts import Source, Cites
from execution_baseline import Design, PhaseZero, Quality
from execution_decisions import DepthCharge
from december import Decision, Resolves

class DepthDirection(Source):
    """Attributed owner voice review, 2026-12-12. No independent transcript."""
    intent = 'Choose a high safety limit that ordinary programs are unlikely to reach. Keep the accounting simple and revisit it if it causes a practical problem.'
    number = 'The numeric default comes from QualityR4. The owner supplied no replacement value.'

class DepthPolicy(Decision):
    """Retain the planned R4 limit and defer fine tuning of internal charges."""
    status = 'resolved for planning, detailed accounting remains an implementation choice'
    default_depth = 65536
    rationale = 'Bound runaway expansion while allowing normal recursion. No exact conversion from internal requests to source iterations is promised.'
    application = 'Use the existing cost behaviour as the simplest baseline. Completed cache hits remain free. Retain cycle detection, stack safeguards, the configurable R4 limit and positioned limit diagnostics.'
    evidence = 'At 1.3 and 1.5 cite the Phase 0 erratum and completed_outcome_is_free as historical evidence. At 4.18 check that runaway recursion stops safely. Keep low-limit examples and account for differences under the existing ledger rules.'
    revisit = 'Reopen if a valid workload hits the default, accounting creates a practical inconsistency, or the limit fails to protect resources.'
    scope = 'Planning only. No implementation or change to CLI behaviour is asserted.'
    resolves = Resolves[DepthCharge]
    cites = Cites[DepthDirection, Quality, Design, PhaseZero]

@model
class DepthReview(Component):
    direction = use(DepthDirection)
    quality = use(Quality)
    design = use(Design)
    baseline = use(PhaseZero)
    question = use(DepthCharge)
    disposition = use(DepthPolicy)
