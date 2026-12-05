"""Assembly only: no duplicated domain information."""
from gyld import Component, use
from garns_state_decisions_alternatives import (
    KeepOccurrenceDeclarations,
    AdoptUseRecords,
    ReturnReceipts,
    RetainReceiptHooks,
    SurfaceMatchesUnderlying,
    SurfaceEligiblePending,
    PublishPendingRecords,
    RequestPendingScopeChange,
)
from garns_state_risks_assumptions import (
    RepairEstimate,
    SchemaAdequacy,
)
from garns_state_risks_limits import (
    FreshEvidenceQuestion,
)

class StateIndex24(Component):
    """Flat root slots; record ownership is not code/deployment ownership."""
    freshevidencequestion = use(FreshEvidenceQuestion)
    repairestimate = use(RepairEstimate)
    schemaadequacy = use(SchemaAdequacy)
    keepoccurrencedeclarations = use(KeepOccurrenceDeclarations)
    adoptuserecords = use(AdoptUseRecords)
    returnreceipts = use(ReturnReceipts)
    retainreceipthooks = use(RetainReceiptHooks)
    surfacematchesunderlying = use(SurfaceMatchesUnderlying)
    surfaceeligiblepending = use(SurfaceEligiblePending)
    publishpendingrecords = use(PublishPendingRecords)
    requestpendingscopechange = use(RequestPendingScopeChange)
