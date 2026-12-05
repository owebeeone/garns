"""Assembly only: no duplicated domain information."""
from gyld import Component, use
from garns_state_delivery_admissionrepair import (
    AdmissionRepair,
)
from garns_state_delivery_libraryshaperepair import (
    LibraryShapeRepair,
)
from garns_state_delivery_lookuprepair import (
    LookupRepair,
)
from garns_state_delivery_occurrenceproducer import (
    OccurrenceProducer,
)
from garns_state_delivery_pendingpublication import (
    PendingPublication,
)
from garns_state_delivery_provenancerepair import (
    ProvenanceRepair,
)
from garns_state_delivery_surfacerepair import (
    SurfaceRepair,
)
from garns_state_evidence_acceptance_limits import (
    PythonAcceptanceUnverified,
    PhaseTwoEvidence,
)
from garns_state_evidence_review_tests import (
    ReviewTest1,
    ReviewTest2,
    ReviewTest3,
    ReviewTest4,
    ReviewTest5,
    ReviewTest6,
    ReviewTest7,
)
from garns_state_evidence_review_tests_2 import (
    ReviewTest8,
    ReviewTest9,
)

class StateIndex22(Component):
    """Flat root slots; record ownership is not code/deployment ownership."""
    reviewtest1 = use(ReviewTest1)
    reviewtest2 = use(ReviewTest2)
    reviewtest3 = use(ReviewTest3)
    reviewtest4 = use(ReviewTest4)
    reviewtest5 = use(ReviewTest5)
    reviewtest6 = use(ReviewTest6)
    reviewtest7 = use(ReviewTest7)
    reviewtest8 = use(ReviewTest8)
    reviewtest9 = use(ReviewTest9)
    pythonacceptanceunverified = use(PythonAcceptanceUnverified)
    phasetwoevidence = use(PhaseTwoEvidence)
    occurrenceproducer = use(OccurrenceProducer)
    provenancerepair = use(ProvenanceRepair)
    lookuprepair = use(LookupRepair)
    surfacerepair = use(SurfaceRepair)
    admissionrepair = use(AdmissionRepair)
    pendingpublication = use(PendingPublication)
    libraryshaperepair = use(LibraryShapeRepair)
