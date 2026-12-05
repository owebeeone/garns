"""delivery/occurrenceproducer: scoped records; follow typed links for supporting context."""
from garns_state_types import WorkPackage
from garns_state_relations import Addresses, RequiresDecision, Serves
from garns_state_decisions_open import (
    UseEncoding,
)
from garns_state_findings_review_f4 import (
    ReviewF4,
)
from garns_state_purpose_outcomes import (
    NativeCompletion,
)

from garns_state_relations import Produces
from garns_state_products_semantic import SourceUseProduct
from garns_state_relations import RequiredCheck
from garns_state_checks_semantic import UseProvenanceCheck

class OccurrenceProducer(WorkPackage):
    """
    Finish occurrence/ConceptApplication publication preserving shared semantic identity and nested per-use origins. Choose actual encoding first.
    """
    status = 'remaining/proposed work, not scheduled or implemented by capture'
    effort = 'unknown; review boundedness estimates are not measured completion estimates'
    addresses = Addresses[ReviewF4]
    serves = Serves[NativeCompletion]
    requiresdecision = RequiresDecision[UseEncoding]

    produces = Produces[SourceUseProduct]
    requiredcheck = RequiredCheck[UseProvenanceCheck]
