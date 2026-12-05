"""delivery/scalaractualrepair: scoped records; follow typed links for supporting context."""
from garns_state_types import WorkPackage
from garns_state_relations import Addresses, Serves
from garns_state_findings_review_f2 import (
    ReviewF2,
)
from garns_state_purpose_outcomes import (
    NativeCompletion,
)

from garns_state_relations import Produces
from garns_state_products_publication import PublishedSnapshotProduct
from garns_state_relations import RequiredCheck
from garns_state_checks_consumer import SnapshotIntegrityCheck

class ScalarActualRepair(WorkPackage):
    """
    Publish actual scalar declaration views rather than bare values at argument/binding boundaries.
    """
    status = 'remaining/proposed work, not scheduled or implemented by capture'
    effort = 'unknown; review boundedness estimates are not measured completion estimates'
    addresses = Addresses[ReviewF2]
    serves = Serves[NativeCompletion]

    produces = Produces[PublishedSnapshotProduct]
    requiredcheck = RequiredCheck[SnapshotIntegrityCheck]
