"""delivery/provenancerepair: scoped records; follow typed links for supporting context."""
from garns_state_types import WorkPackage
from garns_state_relations import Addresses, RequiresDecision, Serves
from garns_state_decisions_open import (
    ReceiptResults,
)
from garns_state_findings_review_f8 import (
    ReviewF8,
)
from garns_state_purpose_outcomes import (
    NativeCompletion,
)

from garns_state_relations import Produces
from garns_state_products_semantic import SourceUseProduct
from garns_state_relations import RequiredCheck
from garns_state_checks_semantic import UseProvenanceCheck

class ProvenanceRepair(WorkPackage):
    """
    Resolve returned-receipt design and ensure source-use walks are acyclic/bounded without growing event/proof scans.
    """
    status = 'remaining/proposed work, not scheduled or implemented by capture'
    effort = 'unknown; review boundedness estimates are not measured completion estimates'
    addresses = Addresses[ReviewF8]
    serves = Serves[NativeCompletion]
    requiresdecision = RequiresDecision[ReceiptResults]

    produces = Produces[SourceUseProduct]
    requiredcheck = RequiredCheck[UseProvenanceCheck]
