"""risks/assumptions: scoped records; follow typed links for supporting context."""
from garns_state_types import Assumption
from garns_state_relations import Cites
from garns_state_sources_ArchitectureComparison import (
    ArchitectureComparison,
)
from garns_state_sources_ArchitectureReview import (
    ArchitectureReview,
)
from garns_state_sources_TransportContract import (
    TransportContract,
)

class RepairEstimate(Assumption):
    """
    The independent reviewer judges structural repairs bounded and a rewrite unnecessary. Treat this as an informed estimate, not a measured schedule or proof that no further defects exist; the checker was sampled.
    """
    status = 'reviewer assessment, not owner commitment'
    cites = Cites[ArchitectureReview, ArchitectureComparison]

class SchemaAdequacy(Assumption):
    """
    The accepted schema is sufficient for the accepted occurrence-clone design. A decision to adopt explicit use records would require a coordinated contract/schema amendment; this capture does not assume both designs fit identical wire shapes.
    """
    status = 'conditional on representation decision'
    cites = Cites[TransportContract, ArchitectureComparison]

