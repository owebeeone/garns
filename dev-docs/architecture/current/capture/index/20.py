"""Assembly only: no duplicated domain information."""
from gyld import Component, use
from garns_state_decisions_open import (
    ReceiptResults,
    BoundaryOutcomes,
    SurfaceStatus,
    AdmissionBySyntax,
    PendingRoots,
    WidenedLibraryShapes,
)
from garns_state_findings_review_f1 import (
    ReviewF1,
)
from garns_state_findings_review_f10 import (
    ReviewF10,
)
from garns_state_findings_review_f11 import (
    ReviewF11,
)
from garns_state_findings_review_f12 import (
    ReviewF12,
)
from garns_state_findings_review_f2 import (
    ReviewF2,
)
from garns_state_findings_review_f3 import (
    ReviewF3,
)
from garns_state_findings_review_f4 import (
    ReviewF4,
)
from garns_state_findings_review_f5 import (
    ReviewF5,
)
from garns_state_findings_review_f6 import (
    ReviewF6,
)
from garns_state_findings_review_f7 import (
    ReviewF7,
)
from garns_state_findings_review_f8 import (
    ReviewF8,
)
from garns_state_findings_review_f9 import (
    ReviewF9,
)

class StateIndex20(Component):
    """Flat root slots; record ownership is not code/deployment ownership."""
    receiptresults = use(ReceiptResults)
    boundaryoutcomes = use(BoundaryOutcomes)
    surfacestatus = use(SurfaceStatus)
    admissionbysyntax = use(AdmissionBySyntax)
    pendingroots = use(PendingRoots)
    widenedlibraryshapes = use(WidenedLibraryShapes)
    reviewf1 = use(ReviewF1)
    reviewf2 = use(ReviewF2)
    reviewf3 = use(ReviewF3)
    reviewf4 = use(ReviewF4)
    reviewf5 = use(ReviewF5)
    reviewf6 = use(ReviewF6)
    reviewf7 = use(ReviewF7)
    reviewf8 = use(ReviewF8)
    reviewf9 = use(ReviewF9)
    reviewf10 = use(ReviewF10)
    reviewf11 = use(ReviewF11)
    reviewf12 = use(ReviewF12)
