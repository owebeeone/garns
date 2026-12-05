"""delivery/pendingpublication: scoped records; follow typed links for supporting context."""
from garns_state_types import WorkPackage
from garns_state_relations import Addresses, RequiresDecision, Serves
from garns_state_decisions_open import (
    PendingRoots,
)
from garns_state_findings_review_f11 import (
    ReviewF11,
)
from garns_state_purpose_outcomes import (
    NativeCompletion,
)

from garns_state_relations import Produces
from garns_state_products_publication import PublishedSnapshotProduct
from garns_state_relations import RequiredCheck
from garns_state_checks_semantic import PendingTransportCheck

class PendingPublication(WorkPackage):
    """
    Publish required pending roots and generic dependencies, or obtain an explicit owner amendment before narrowing D-32.
    """
    status = 'remaining/proposed work, not scheduled or implemented by capture'
    effort = 'unknown; review boundedness estimates are not measured completion estimates'
    addresses = Addresses[ReviewF11]
    serves = Serves[NativeCompletion]
    requiresdecision = RequiresDecision[PendingRoots]

    produces = Produces[PublishedSnapshotProduct]
    requiredcheck = RequiredCheck[PendingTransportCheck]
