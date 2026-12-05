"""delivery/dependency_limits: scoped records; follow typed links for supporting context."""
from garns_state_types import Claim
from garns_state_relations import Cites
from garns_state_sources_ArchitectureComparison import (
    ArchitectureComparison,
)
from garns_state_sources_ArchitectureReview import (
    ArchitectureReview,
)

class DependencyCoverage(Claim):
    """
    Links record concrete necessary dependencies identified in this capture, not a proof that the task graph is exhaustive. In particular graph ownership and pending interpretation differ from schema field availability; a missing edge is not proof of independence.
    """
    coverage = 'partial dependency analysis, explicit unknown'
    cites = Cites[ArchitectureReview, ArchitectureComparison]

