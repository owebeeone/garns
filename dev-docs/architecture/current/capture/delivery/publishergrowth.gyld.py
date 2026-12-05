"""delivery/publishergrowth: scoped records; follow typed links for supporting context."""
from garns_state_types import WorkPackage
from garns_state_relations import Addresses, Serves
from garns_state_findings_review_f6 import (
    ReviewF6,
)
from garns_state_purpose_outcomes import (
    NativeCompletion,
)

from garns_state_relations import Produces
from garns_state_products_publication import BoundedPublicationProduct
from garns_state_relations import RequiredCheck
from garns_state_checks_semantic import PublicationGrowthCheck

class PublisherGrowth(WorkPackage):
    """
    Replace whole-arena repeated rescans with indexed/incremental work and add a publication-specific original-bound growth gate.
    """
    status = 'remaining/proposed work, not scheduled or implemented by capture'
    effort = 'unknown; review boundedness estimates are not measured completion estimates'
    addresses = Addresses[ReviewF6]
    serves = Serves[NativeCompletion]

    produces = Produces[BoundedPublicationProduct]
    requiredcheck = RequiredCheck[PublicationGrowthCheck]
