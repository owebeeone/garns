"""delivery/livevalidation: scoped records; follow typed links for supporting context."""
from garns_state_types import WorkPackage
from garns_state_relations import Addresses, Serves
from garns_state_findings_review_f12 import (
    ReviewF12,
)
from garns_state_purpose_outcomes import (
    NativeCompletion,
)

from garns_state_relations import Produces
from garns_state_products_publication import PublishedSnapshotProduct
from garns_state_relations import RequiredCheck
from garns_state_checks_consumer import SnapshotIntegrityCheck

class LiveValidation(WorkPackage):
    """
    Apply the full required structural validation before exposing live graphs, not only when writing/importing.
    """
    status = 'remaining/proposed work, not scheduled or implemented by capture'
    effort = 'unknown; review boundedness estimates are not measured completion estimates'
    addresses = Addresses[ReviewF12]
    serves = Serves[NativeCompletion]

    produces = Produces[PublishedSnapshotProduct]
    requiredcheck = RequiredCheck[SnapshotIntegrityCheck]
