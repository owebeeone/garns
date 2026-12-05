"""delivery/admissionrepair: scoped records; follow typed links for supporting context."""
from garns_state_types import WorkPackage
from garns_state_relations import Addresses, RequiresDecision, Serves
from garns_state_decisions_open import (
    AdmissionBySyntax,
)
from garns_state_findings_review_f9 import (
    ReviewF9,
)
from garns_state_purpose_outcomes import (
    NativeCompletion,
)

from garns_state_relations import Produces
from garns_state_products_semantic import CheckedSemanticProduct
from garns_state_relations import RequiredCheck
from garns_state_checks_goldens import LanguageParityCheck

class AdmissionRepair(WorkPackage):
    """
    Resolve token-comparison widening against actual language authority; preserve unsupported outcomes where no rule admits the operation.
    """
    status = 'remaining/proposed work, not scheduled or implemented by capture'
    effort = 'unknown; review boundedness estimates are not measured completion estimates'
    addresses = Addresses[ReviewF9]
    serves = Serves[NativeCompletion]
    requiresdecision = RequiresDecision[AdmissionBySyntax]

    produces = Produces[CheckedSemanticProduct]
    requiredcheck = RequiredCheck[LanguageParityCheck]
