"""delivery/selectionfactsrepair: scoped records; follow typed links for supporting context."""
from garns_state_types import WorkPackage
from garns_state_relations import Addresses, Serves
from garns_state_findings_review_f1 import (
    ReviewF1,
)
from garns_state_purpose_outcomes import (
    NativeCompletion,
)

from garns_state_relations import Produces
from garns_state_products_semantic import CheckedSemanticProduct
from garns_state_relations import RequiredCheck
from garns_state_checks_semantic import SemanticBoundaryCheck

class SelectionFactsRepair(WorkPackage):
    """
    Drive publication checking with the selected-component validation context, avoiding isolated fresh-state assumptions. No change implemented by this capture.
    """
    status = 'remaining/proposed work, not scheduled or implemented by capture'
    effort = 'unknown; review boundedness estimates are not measured completion estimates'
    addresses = Addresses[ReviewF1]
    serves = Serves[NativeCompletion]

    produces = Produces[CheckedSemanticProduct]
    requiredcheck = RequiredCheck[SemanticBoundaryCheck]
