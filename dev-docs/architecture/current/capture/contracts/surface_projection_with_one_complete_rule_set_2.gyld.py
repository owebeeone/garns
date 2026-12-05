"""contracts/surface_projection_with_one_complete_rule_set: scoped records; follow typed links for supporting context."""
from garns_state_types import SourcePassage
from garns_state_relations import Cites, PartOf
from garns_state_contracts_surface_projection_with_one_complete_rule_set import (
    TransportSection6,
)
from garns_state_sources_TransportAcceptance import (
    TransportAcceptance,
)
from garns_state_sources_TransportContract import (
    TransportContract,
)

class TransportSection6Part2(SourcePassage):
    """
    | Public alias A to excluded T | A's raw alias is eligible; target T follows real links. T's 
    own direct outcome is independent. |
    | Public/unmarked ordinary alias versus private alias to public Row | Preserve each raw name 
    and actual eligibility; a public target does not publicize its alias. |
    | Ordinary generic definition | Inspect only the actual declared contract; no default 
    application or creation is invented. |
    | Specialization family without implicit common Surface | Explicit unavailable inspection; 
    source E_FAMILY_SURFACE retained. |
    | Left and Left.Surface pending universe | Both terminals succeed; known C stays private; 
    unknown T/Future both unsupported pending-tail queries. |
    
    Projection identity is `(surface_projection, underlying semantic view identity)`. It excludes 
    coordinates and observed payload contents. Borrowed candidates retain owners; projection 
    links/members/lookups never expand World.declarations inventory. No projection membership edge
     is added. Existing canonical inventory order/deduplication is exact. In particular, old 
    inventory recursion includes record/trait/context/value_type, not automatically Signature or 
    Enum descendants; their fields/variants can remain available through fields/find without 
    invented inventory entries.
    """
    part = 2
    status = 'source-qualified passage continuation, not independent adoption'
    partof = PartOf[TransportSection6]
    cites = Cites[TransportContract, TransportAcceptance]

