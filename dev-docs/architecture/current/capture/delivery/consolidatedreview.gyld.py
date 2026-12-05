"""delivery/consolidatedreview: scoped records; follow typed links for supporting context."""
from garns_state_types import WorkPackage
from garns_state_relations import Addresses, DependsOn, Serves
from garns_state_delivery_consumerswitch import (
    ConsumerSwitch,
)
from garns_state_delivery_goldenmigration import (
    GoldenMigration,
)
from garns_state_delivery_publishergrowth import (
    PublisherGrowth,
)
from garns_state_purpose_outcomes import (
    NativeCompletion,
)
from garns_state_sources_PhaseThree import (
    PhaseThree,
)

from garns_state_relations import Produces
from garns_state_products_review import ConsolidatedReviewRecord

class ConsolidatedReview(WorkPackage):
    """
    Perform the later consolidated implementation review, respecting the owner instruction against per-piece reviewer dispatch. Capture does not launch it.
    """
    status = 'remaining/proposed work, not scheduled or implemented by capture'
    effort = 'unknown; review boundedness estimates are not measured completion estimates'
    addresses = Addresses[PhaseThree]
    serves = Serves[NativeCompletion]
    dependson = DependsOn[ConsumerSwitch, GoldenMigration, PublisherGrowth]

    produces = Produces[ConsolidatedReviewRecord]
