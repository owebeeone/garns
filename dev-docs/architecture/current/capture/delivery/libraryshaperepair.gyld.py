"""delivery/libraryshaperepair: scoped records; follow typed links for supporting context."""
from garns_state_types import WorkPackage
from garns_state_relations import Addresses, RequiresDecision, Serves
from garns_state_decisions_open import (
    WidenedLibraryShapes,
)
from garns_state_findings_review_f13 import (
    ReviewF13,
)
from garns_state_purpose_outcomes import (
    NativeCompletion,
)

from garns_state_relations import Produces
from garns_state_products_publication import PublishedSnapshotProduct
from garns_state_relations import RequiredCheck
from garns_state_checks_consumer import SnapshotIntegrityCheck

class LibraryShapeRepair(WorkPackage):
    """
    Classify newly accepted library shapes and update only justified expectations.
    """
    status = 'remaining/proposed work, not scheduled or implemented by capture'
    effort = 'unknown; review boundedness estimates are not measured completion estimates'
    addresses = Addresses[ReviewF13]
    serves = Serves[NativeCompletion]
    requiresdecision = RequiresDecision[WidenedLibraryShapes]

    produces = Produces[PublishedSnapshotProduct]
    requiredcheck = RequiredCheck[SnapshotIntegrityCheck]
