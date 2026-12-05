"""observations/goldens: scoped records; follow typed links for supporting context."""
from garns_state_types import Observation
from garns_state_relations import Cites
from garns_state_sources_TransportContract import (
    TransportContract,
)

class GoldenState(Observation):
    """
    Current graph golden count and envelope versions were read directly without rewriting any file.
    """
    count = 22
    versions = {'1': 22}
    method = 'fresh JSON envelope inspection'
    acceptance_status = 'version is not semantic correctness'
    cites = Cites[TransportContract]

