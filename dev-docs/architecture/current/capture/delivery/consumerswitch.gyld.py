"""delivery/consumerswitch: scoped records; follow typed links for supporting context."""
from garns_state_types import WorkPackage
from garns_state_relations import Addresses, DependsOn, Serves
from garns_state_delivery_nativeacceptance import (
    NativeAcceptance,
)
from garns_state_observations_production import (
    PythonProduction,
)
from garns_state_purpose_outcomes import (
    NativeCompletion,
)

from garns_state_relations import Produces
from garns_state_products_consumers import PythonConsumerProduct
from garns_state_relations import RequiredCheck
from garns_state_checks_consumer import ConsumerRoutingCheck

class ConsumerSwitch(WorkPackage):
    """
    Switch the real Python validator/analyzer/graph entry points only after native acceptance supports their contracts; no fallback.
    """
    status = 'remaining/proposed work, not scheduled or implemented by capture'
    effort = 'unknown; review boundedness estimates are not measured completion estimates'
    addresses = Addresses[PythonProduction]
    serves = Serves[NativeCompletion]
    dependson = DependsOn[NativeAcceptance]

    produces = Produces[PythonConsumerProduct]
    requiredcheck = RequiredCheck[ConsumerRoutingCheck]
