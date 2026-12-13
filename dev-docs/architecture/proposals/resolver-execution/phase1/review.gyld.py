"""Round one gate evidence. Preserve the NO-GO and its exact scope after remediation."""
from gyld import Component, model, use
from execution_baseline import Commission, Design, PhaseZero, Quality, Workspace, CapturedState
from execution_decisions import Staffing
from mandate import Direction, Boundary, Dispatch, PendingGuard
from candidates import CandidateOne
from measurements import Environment, FirstModel, CaseCoverage
from round1 import FirstReviews, NestedFailure, PendingEvidence, RepairScope
from followups import (ComparingEvidence, FaultTransport, UnsupportedRoutes, RegistrationLifetime,
                       MeasuringWork, RemainingCoverage)

@model
class FirstGate(Component):
    owner = use(Direction)
    commission = use(Commission)
    workspace = use(Workspace)
    design = use(Design)
    state = use(CapturedState)
    quality = use(Quality)
    history = use(PhaseZero)
    question = use(Staffing)
    staffing = use(Dispatch)
    boundary = use(Boundary)
    guards = use(PendingGuard)
    receipt = use(CandidateOne)
    environment = use(Environment)
    tests = use(FirstModel)
    coverage = use(CaseCoverage)
    verdict = use(FirstReviews)
    counterexample = use(NestedFailure)
    boolean = use(PendingEvidence)
    response = use(RepairScope)
    comparison = use(ComparingEvidence)
    diagnostics = use(FaultTransport)
    routes = use(UnsupportedRoutes)
    registration = use(RegistrationLifetime)
    costs = use(MeasuringWork)
    remaining = use(RemainingCoverage)
