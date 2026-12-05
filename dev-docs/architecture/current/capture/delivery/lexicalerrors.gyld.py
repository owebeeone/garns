"""delivery/lexicalerrors: scoped records; follow typed links for supporting context."""
from garns_state_types import WorkPackage
from garns_state_relations import Addresses, Serves
from garns_state_findings_review_f14 import (
    ReviewF14,
)
from garns_state_purpose_outcomes import (
    NativeCompletion,
)

from garns_state_relations import Produces
from garns_state_products_semantic import LookupOutcomeProduct
from garns_state_relations import RequiredCheck
from garns_state_checks_semantic import SemanticBoundaryCheck

class LexicalErrors(WorkPackage):
    """
    Do not downgrade semantic errors in lexical creations to generic unavailable descriptors.
    """
    status = 'remaining/proposed work, not scheduled or implemented by capture'
    effort = 'unknown; review boundedness estimates are not measured completion estimates'
    addresses = Addresses[ReviewF14]
    serves = Serves[NativeCompletion]

    produces = Produces[LookupOutcomeProduct]
    requiredcheck = RequiredCheck[SemanticBoundaryCheck]
