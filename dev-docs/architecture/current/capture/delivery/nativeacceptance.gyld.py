"""delivery/nativeacceptance: scoped records; follow typed links for supporting context."""
from garns_state_types import WorkPackage
from garns_state_relations import Addresses, DependsOn, Serves
from garns_state_delivery_identityrolepublication import (
    IdentityRolePublication,
)
from garns_state_delivery_livevalidation import (
    LiveValidation,
)
from garns_state_delivery_lookuprepair import (
    LookupRepair,
)
from garns_state_delivery_occurrenceproducer import (
    OccurrenceProducer,
)
from garns_state_delivery_scalaractualrepair import (
    ScalarActualRepair,
)
from garns_state_delivery_selectionfactsrepair import (
    SelectionFactsRepair,
)
from garns_state_evidence_acceptance_limits import (
    PythonAcceptanceUnverified,
)
from garns_state_purpose_outcomes import (
    NativeCompletion,
    SchemaUsability,
)

from garns_state_relations import Produces
from garns_state_products_consumers import SchemaAcceptanceEvidence
from garns_state_relations import RequiredCheck
from garns_state_checks_consumer import SchemaAcceptanceCheck
from garns_state_checks_semantic import TypedViewContextCheck
from garns_state_findings_remaining_integration import TypedViewEnumContext, ReportedGetterIntegration

class NativeAcceptance(WorkPackage):
    """
    Build a fresh ABI3 extension and verify source-to-live-to-import synthetic schema acceptance, malformed inputs, identity/order and report parity.
    """
    status = 'remaining/proposed work, not scheduled or implemented by capture'
    effort = 'unknown; review boundedness estimates are not measured completion estimates'
    addresses = Addresses[PythonAcceptanceUnverified, TypedViewEnumContext, ReportedGetterIntegration]
    serves = Serves[NativeCompletion, SchemaUsability]
    dependson = DependsOn[SelectionFactsRepair, ScalarActualRepair, OccurrenceProducer, IdentityRolePublication, LookupRepair, LiveValidation]

    produces = Produces[SchemaAcceptanceEvidence]
    requiredcheck = RequiredCheck[SchemaAcceptanceCheck, TypedViewContextCheck]
