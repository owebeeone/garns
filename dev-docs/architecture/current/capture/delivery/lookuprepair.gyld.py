"""delivery/lookuprepair: scoped records; follow typed links for supporting context."""
from garns_state_types import WorkPackage
from garns_state_relations import Addresses, RequiresDecision, Serves
from garns_state_decisions_open import (
    BoundaryOutcomes,
)
from garns_state_findings_review_f5 import (
    ReviewF5,
)
from garns_state_purpose_outcomes import (
    NativeCompletion,
)

from garns_state_relations import Produces
from garns_state_products_semantic import LookupOutcomeProduct
from garns_state_relations import RequiredCheck
from garns_state_checks_semantic import SemanticBoundaryCheck

class LookupRepair(WorkPackage):
    """
    Preserve typed semantic lookup outcomes across publication, including actual pending dependencies and unsupported coverage.
    """
    status = 'remaining/proposed work, not scheduled or implemented by capture'
    effort = 'unknown; review boundedness estimates are not measured completion estimates'
    addresses = Addresses[ReviewF5]
    serves = Serves[NativeCompletion]
    requiresdecision = RequiresDecision[BoundaryOutcomes]

    produces = Produces[LookupOutcomeProduct]
    requiredcheck = RequiredCheck[SemanticBoundaryCheck]
