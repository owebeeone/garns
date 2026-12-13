"""Decision register. Only the owner can resolve scope and language changes."""
from execution_concepts import Policy, Question, Cites, Raises
from execution_baseline import Commission, Workspace, Design, Quality, CapturedState, PhaseZero, ReviewEvidence

class Staffing(Question):
    """May agents implement separate packages, and how may their work be integrated?"""
    due = 'Before dispatch or lane creation. Phase 1 also needs its own start decision.'
    options = 'Keep §7 single implementer, or explicitly assign additional owners under §4 and approve the handoff method. The lead remains the sole integration writer.'
    recommendation = 'Begin with one lead and three bounded roles. Increase concurrent writers only after the slice passes. Without delegation, the lead executes the same packages serially.'
    cites = Cites[Commission, Design, PhaseZero, Workspace]

class DependenceUnit(Question):
    """DR-2. What fact about each input makes a failure depend on the candidate?"""
    due = '1.1 before the model is fixed'
    options = 'Reconfirm (InputPath, Facet) or specify how element ranges preserve distinct properties and caller projections.'
    recommendation = 'Use the pair. Show exactly which pack length, member or value was read. Test a fixed mismatch next to a candidate input and the reverse ordering.'
    cites = Cites[Design, CapturedState]

class Diagnostics(Question):
    """DR-8. Which differences may the engine comparison ignore?"""
    due = '1.1 before defining equivalence'
    options = 'R6 includes messages, positions and order. Revision four proposes code, file, line, column and related positions, with text excluded. Related positions extend the earlier wording.'
    recommendation = 'Ask the owner to specify engine comparison and public diagnostics separately, including related-note order. Preserve raw observations and R5 determinism. Do not normalise away an unresolved difference.'
    cites = Cites[Design, Quality, PhaseZero]

class DepthCharge(Question):
    """The root charge in §2.8 conflicts with the observed depth boundary."""
    due = 'Catalogue at 1.3, list the gap at 1.5, resolve before 4.18'
    options = 'At depth 64 after Shallow, Loop[107,true] succeeds and Loop[108,true] fails. Cold, 59 succeeds and 60 fails. Use completed_outcome_is_free as the recorded default or obtain a changed rule.'
    recommendation = 'Retain the erratum and its oracle-based label. Separate a free cached answer from the initial root charge. Do not infer a change to the R4 CLI contract.'
    cites = Cites[Design, PhaseZero, Quality]

class CostEvidence(Question):
    """Which work can the new engine measure and which performance claims remain open?"""
    due = 'Declaration counters by 1.3 or 3.1, pack metrics at the Phase 3 gate, broader evidence before claiming R1/R2'
    options = 'Expose declaration work via Db::metrics() or explicitly record the three uncovered tests. Decide what covers pack work beyond node_visits.'
    recommendation = 'Account for request-driven declaration work. Keep the six dropped growth tests visible. Reconcile §3.7 exceptions and absence of timing assertions with R2 timing, scale and coverage before any general performance verdict.'
    cites = Cites[Quality, PhaseZero, Design]

class Equivalence(Question):
    """When can a raw alias wrapper count as representation only?"""
    due = '1.5 before assigning comparison expectations'
    options = 'Keep raw differences, or show a documented normalisation preserving meaning, identity, dependence and diagnostics.'
    recommendation = 'Keep raw observations until independently reviewed. A change in result by query order or an internal error is a defect.'
    cites = Cites[PhaseZero, ReviewEvidence, Design]

class Reconciliation(Policy):
    """Apply scoped decisions without promoting a draft or importing an unrelated architecture."""
    settled = 'The owner accepted DR-10 token-text behaviour and DR-11 concept differences at c9255ad. Preserve their rule gaps. DR-12 excludes inherited bindings at candidate boundaries and keeps instance ownership. DR-13 confirms W1 and W2. DR-7 requires hard E_MEMBER for W3.'
    consistency = 'D-31 and §2 agree on one Rust scheduler. Use D3 concatenation, concrete zip mismatch and CausalPrinciple for mandatory independent errors. R7 applies while each area is built. No opt-in variadic path.'
    coverage = 'R3 includes promoted Python reports. R4 includes public limits. R6 covers APIs. R8 includes inheritance and crash behaviour. Retain these checks in the coverage map even where the scoped engine gates cannot prove them.'
    separation = 'The one-format decision still applies. The existing facade is a compatibility boundary for this scoped change. Passing it proves neither full pending graph coverage nor a completed Python transition.'
    cites = Cites[Design, PhaseZero, CapturedState, Quality]
    raises = Raises[Staffing, DependenceUnit, Diagnostics, DepthCharge, CostEvidence, Equivalence]

class SetupFinding(Policy):
    """Separate finding. Documented setup can mask semantic results."""
    evidence = 'Main, Python 3.13.12. Lark 1.3.1 alone gave E_INTERNAL for a simple Integer alias because yidl_dataclass was missing. Adding the pinned module-model dependency and its dependencies gave zero errors.'
    impact = 'Confirmed local reproduction. Blocks a clean CLI comparison in that environment. Independent of the native design and no blocker to drafting this plan.'
    follow_up = 'Record exact environments with evidence. Separately reconcile the documented install and actual import path. No installation or packaging change is assigned.'
    cites = Cites[ReviewEvidence]
