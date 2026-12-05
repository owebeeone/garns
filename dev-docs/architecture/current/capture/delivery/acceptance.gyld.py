"""delivery/acceptance: scoped records; follow typed links for supporting context."""
from garns_state_types import Contract
from garns_state_relations import Cites, Constrains
from garns_state_delivery_consumerswitch import (
    ConsumerSwitch,
)
from garns_state_delivery_goldenmigration import (
    GoldenMigration,
)
from garns_state_delivery_nativeacceptance import (
    NativeAcceptance,
)
from garns_state_sources_ArchitectureReview import (
    ArchitectureReview,
)
from garns_state_sources_OperatorDecisions import (
    OperatorDecisions,
)
from garns_state_sources_PhaseThree import (
    PhaseThree,
)

class AcceptanceContract(Contract):
    """
    Cutover acceptance includes a rebuilt ABI3 wheel; source/live/imported probe matrix; the required Rust suites and negative imports; all 22 frozen current-format goldens preserving semantic assertions; publication growth; production check/analyze/graph routes with Python semantic imports blocked. Required generic/pending coverage remains under D-32. Some gates depend on open choices; no current completion verdict is derived.
    """
    cites = Cites[PhaseThree, ArchitectureReview, OperatorDecisions]
    constrains = Constrains[ConsumerSwitch, NativeAcceptance, GoldenMigration]

