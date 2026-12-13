"""Scope of the four owner approvals following the first EngineGate review."""
from gyld import Component, model, use
from execution_concepts import Source, Policy, Cites
from execution_baseline import Design, Workspace, Quality
from performance import PerformanceDirection, Deferral
from mandate import Continuation, RemainingWork, EntryReplay
from measurement import GrowthRuns
from review import IntegrationDraft, Replay, DiagnosticDifferences, UnionIdentity, GrowthDecision, Hold

class OwnerApproval(Source):
    """Owner voice conversation on December 13, 2026."""
    instruction = 'The owner approved all four recommendations and asked the team to continue. They concerned cycle locations, simpler depth accounting, a small extension for union types and deferral of additional performance issues to the end.'
    reviewed = 'd8bf9695e58ce0cbc87a43dd184c282f093f749bc351baa9b11d3048c5371f43'
    baseline = 'The first PhaseFourReview remains a record of the earlier draft and its failed gate. This decision answers the questions raised there. Independent implementation evidence is still required.'

class AcceptedResults(Policy):
    """Owner decisions for the nine intended changes under design section 3.5."""
    cycles = 'Accept the four re-entry positions in DiagnosticDifferences. Preserve the distinction between the two query entry points even when one previously supplied the diagnostic for both.'
    depth = 'Accept the successful wide application and the four precise limit-position changes in DiagnosticDifferences. Preserve the default of 65536, cycle protection, free completed answers and the configured depth limit.'
    proof = 'The owner closes the intended changes only at the recorded positions and passes. Require exact supplemental comparisons on the original inputs. Preserve the original frozen expectations, all unaffected observations and the DR-8 diagnostic contract elsewhere.'
    cites = Cites[OwnerApproval, Replay, Design]

class UnionScope(Policy):
    """Exception to the declaration move restrictions in design sections 0 and 2.2."""
    permit = 'Allow a private union constructor identity in native/decl for T-L114, with formation, comparison, lookup, substitution, rendering and tests in native/engine. No user-spellable declaration. Check both differing alternatives and repeated equivalent types.'
    boundaries = 'The engine and conformance scope continues. Leave the kernel, query contract, grammar, parser, Python frontend, existing case inventory and external dependencies unchanged. The normal product transition still follows EngineGate.'
    cites = Cites[OwnerApproval, Design, IntegrationDraft]

class AdditionalPerformance(Policy):
    """Extend the performance schedule without waiving evidence of correct answers."""
    now = 'Move the 22 additional measured growth-only failures in GrowthRuns to the same final task after Phase 6. The previous two named families remain tracked even where a newer sample passes.'
    pending = 'Keep the ten interrupted pairs open for verification. For these pairs the owner direction to defer additional performance issues applies only after correct answers at both original sizes and a verified purely quantitative excess. Report any such result separately. A missing outcome, incorrect answer, crash or resource failure remains blocking.'
    end = 'Rerun the whole registry under its original thresholds. The schedule changes when excess work must be fixed. It does not relax a bound or change what counts as a successful measurement.'
    cites = Cites[OwnerApproval, PerformanceDirection, GrowthRuns, Quality]

@model
class ApprovedContinuation(Component):
    owner = use(OwnerApproval)
    earlier = use(Continuation)
    scope = use(RemainingWork)
    design = use(Design)
    workspace = use(Workspace)
    quality = use(Quality)
    entry = use(EntryReplay)
    draft = use(IntegrationDraft)
    replay = use(Replay)
    measured = use(GrowthRuns)
    schedule = use(PerformanceDirection)
    previous = use(Deferral)
    diagnostics = use(DiagnosticDifferences)
    union = use(UnionIdentity)
    question = use(GrowthDecision)
    verdict_at_review = use(Hold)
    intended = use(AcceptedResults)
    declarations = use(UnionScope)
    performance = use(AdditionalPerformance)
