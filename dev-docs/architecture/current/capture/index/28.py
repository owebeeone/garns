"""Assembly only: additional revision-two subjects."""
from gyld import Component, use
from garns_state_checks_semantic import TypedViewContextCheck
from garns_state_findings_capture_review import CaptureUnlinkedFindingGap
from garns_state_findings_remaining_integration import TypedViewEnumContext
from garns_state_findings_remaining_integration import ReportedGetterIntegration

class StateIndex28(Component):
    """Flat root slots; no duplicated source facts."""
    typedviewcontextcheck = use(TypedViewContextCheck)
    captureunlinkedfindinggap = use(CaptureUnlinkedFindingGap)
    typedviewenumcontext = use(TypedViewEnumContext)
    reportedgetterintegration = use(ReportedGetterIntegration)
