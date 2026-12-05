"""contracts/namespace_domains_lookup_rows_and_pending_inspection: scoped records; follow typed links for supporting context."""
from garns_state_types import SourcePassage
from garns_state_relations import Cites, PartOf
from garns_state_contracts_namespace_domains_lookup_rows_and_pending_inspection import (
    TransportSection5,
)
from garns_state_sources_TransportAcceptance import (
    TransportAcceptance,
)
from garns_state_sources_TransportContract import (
    TransportContract,
)

class TransportSection5Part2(SourcePassage):
    """
    `member_lookup_status=complete` certifies a fully enumerated member universe. `pending` 
    records an actual unresolved namespace remainder. It must come from a typed same-session 
    namespace/composition fact containing the actual pending reason/obligation and dependency; it 
    is not inferred from an unbound formal, empty members or an arbitrary diagnostic. The wire 
    status defines query behavior; it does not serialize a resolver-state blob or claim to prove 
    the compiler's pending judgment.
    
    Lookup precedence is exact:
    
    1. A known name always uses its required row, including absent, private and explicit 
    unavailable outcomes. Pending cannot hide a missing row or replace a known result.
    2. Outside the known domain of a complete universe, return the normal initial/member miss.
    3. Outside the known domain of a pending universe, raise NotImplementedError 
    E_GRAPH_UNSUPPORTED. The immutable graph cannot decide that arbitrary unknown query. This 
    differs deliberately from a known unavailable(pending) row's E_GRAPH_PENDING.
    
    A terminal Left lookup can therefore succeed while Left's deeper unknown names remain pending.
     Known private C retains its private row. Pending propagates through relevant named/unnamed 
    base inputs and projection_of; no fake target edge or creation represents an unresolved 
    dependency. A selected requested application must still pass complete-publication gates. A 
    lexical scope merely containing inspectable Left is not itself pending; its declaration 
    snapshot remains exact, and pending applies after continuation. Failure to capture a required 
    lexical snapshot cannot be hidden by this enum.
    
    Closure is finite over actual world/view/mode contexts and recorded type/field suffix links, 
    with identity guards. Missing rows, wrong continuation, duplicate keys and contradictory 
    status over represented pending inputs are E_GRAPH_FORMAT. Empty/nontext/dotted-string path 
    misuse retains the accepted TypeError contract. No import resumes resolution, parses sources 
    or infers a winner.
    """
    part = 2
    status = 'source-qualified passage continuation, not independent adoption'
    partof = PartOf[TransportSection5]
    cites = Cites[TransportContract, TransportAcceptance]

