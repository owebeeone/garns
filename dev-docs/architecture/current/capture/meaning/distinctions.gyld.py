"""meaning/distinctions: scoped records; follow typed links for supporting context."""
from garns_state_types import Invariant
from garns_state_relations import Cites
from garns_state_sources_ArchitectureComparison import (
    ArchitectureComparison,
)
from garns_state_sources_GreenfieldProposal import (
    GreenfieldProposal,
)
from garns_state_sources_TransportContract import (
    TransportContract,
)

class DeclarationAndUse(Invariant):
    """
    Canonical declaration/application identity may be shared while each use retains nested argument origins and formal associations. Occurrence encoding remains an explicit open design question after the reviewer comparison.
    """
    cites = Cites[TransportContract, GreenfieldProposal, ArchitectureComparison]

class OwnerKinds(Invariant):
    """
    Physical declaration owner, instance parent, namespace provider, resource role owner and identity-carrier target are distinct. First.direct may satisfy First.IdentityRole while its identity[Other] carrier yields Other.
    """
    cites = Cites[TransportContract, GreenfieldProposal]

class NamespaceOutcomes(Invariant):
    """
    Known absence, inaccessible, ambiguous, pending and unsupported outcomes are distinct; known-name rows take precedence over pending remainder, and import cannot choose a semantic winner.
    """
    cites = Cites[TransportContract]

class LiteralObservation(Invariant):
    """
    Runtime literal payload/type observations are independent. False and zero remain present; missing type, null literal, no-value body and unsupported computation are distinct.
    """
    cites = Cites[TransportContract]

class SnapshotTrust(Invariant):
    """
    Live and imported views read immutable published data. Structural import consistency is not proof that compiler facts match original source; a supplied snapshot must state that trust boundary.
    """
    cites = Cites[TransportContract, GreenfieldProposal]

