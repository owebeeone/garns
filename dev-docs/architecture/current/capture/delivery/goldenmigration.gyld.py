"""delivery/goldenmigration: scoped records; follow typed links for supporting context."""
from garns_state_types import WorkPackage
from garns_state_relations import Addresses, DependsOn, Serves
from garns_state_delivery_libraryownerrepair import (
    LibraryOwnerRepair,
)
from garns_state_delivery_scalaractualrepair import (
    ScalarActualRepair,
)
from garns_state_findings_review_f3 import (
    ReviewF3,
)
from garns_state_observations_goldens import (
    GoldenState,
)
from garns_state_purpose_outcomes import (
    NativeCompletion,
)

from garns_state_relations import Produces
from garns_state_products_publication import FrozenGoldenProduct
from garns_state_relations import RequiredCheck
from garns_state_checks_goldens import GoldenSemanticsCheck

class GoldenMigration(WorkPackage):
    """
    Migrate 22 production graph snapshots under the one-format rule, retaining source and semantic assertions. Library ownership/publication must first be usable.
    """
    status = 'remaining/proposed work, not scheduled or implemented by capture'
    effort = 'unknown; review boundedness estimates are not measured completion estimates'
    addresses = Addresses[GoldenState, ReviewF3]
    serves = Serves[NativeCompletion]
    dependson = DependsOn[LibraryOwnerRepair, ScalarActualRepair]

    produces = Produces[FrozenGoldenProduct]
    requiredcheck = RequiredCheck[GoldenSemanticsCheck]
