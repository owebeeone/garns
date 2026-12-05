"""delivery/identityrolepublication: scoped records; follow typed links for supporting context."""
from garns_state_types import WorkPackage
from garns_state_relations import Addresses, Serves
from garns_state_findings_review_f10 import (
    ReviewF10,
)
from garns_state_purpose_outcomes import (
    NativeCompletion,
)

from garns_state_relations import Produces
from garns_state_products_publication import IdentityRoleProduct
from garns_state_relations import RequiredCheck
from garns_state_checks_semantic import SemanticBoundaryCheck

class IdentityRolePublication(WorkPackage):
    """
    Encode retained IdentityRole owner and authored-versus-computed builtin binding observations. No dependency on occurrence encoding is assumed merely because both producers are incomplete.
    """
    status = 'remaining/proposed work, not scheduled or implemented by capture'
    effort = 'unknown; review boundedness estimates are not measured completion estimates'
    addresses = Addresses[ReviewF10]
    serves = Serves[NativeCompletion]

    produces = Produces[IdentityRoleProduct]
    requiredcheck = RequiredCheck[SemanticBoundaryCheck]
