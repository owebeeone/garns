"""requirements/application: scoped records; follow typed links for supporting context."""
from garns_state_types import Requirement
from garns_state_relations import Cites, Supports
from garns_state_purpose_outcomes import (
    NativeCompletion,
)
from garns_state_sources_GreenfieldProposal import (
    GreenfieldProposal,
)
from garns_state_sources_TransportContract import (
    TransportContract,
)

class Identity(Requirement):
    """
    Portable identity and ordering exclude incidental allocation/traversal history and source coordinates. Semantic identity differs from occurrence identity; owner, role owner, carrier target and provider context are not interchangeable.
    """
    status = 'source-backed requirement; satisfaction not asserted'
    cites = Cites[TransportContract, GreenfieldProposal]
    supports = Supports[NativeCompletion]

