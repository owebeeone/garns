"""contracts/namespace_domains_lookup_rows_and_pending_inspection: scoped records; follow typed links for supporting context."""
from garns_state_types import Contract, SourcePassage
from garns_state_relations import Cites, Constrains, PartOf
from garns_state_purpose_outcomes import (
    NativeCompletion,
)
from garns_state_sources_TransportAcceptance import (
    TransportAcceptance,
)
from garns_state_sources_TransportContract import (
    TransportContract,
)

class TransportSection5(Contract):
    """
    Full source-qualified text is retained in the linked TransportSection5Part records. Apply the parent authority and supersession qualifiers to every part; splitting does not create additional independent requirements.
    """
    source_heading = 'Namespace domains, lookup rows and pending inspection'
    status = 'saved contract passage; accepted tuple is distinct from later dirty clarifications'
    implementation_status = 'specified, not proof of producer completeness'
    cites = Cites[TransportContract, TransportAcceptance]
    constrains = Constrains[NativeCompletion]

class TransportSection5Part1(SourcePassage):
    """
    ## Namespace domains, lookup rows and pending inspection
    
    Keep initial and member modes distinct. Initial lookup combines the primary member domain with
     ordered captured lexical declaration scopes. Continuation always uses member mode; 
    root_world/access context never changes. Lexical inputs are structural snapshots, not fallback
     caches or invented provider ownership.
    
    The known member domain is the least fixed point of explicit members, canonical/contextual 
    field inputs, actual binding/formal inputs and base edges. **Every inherited base, named or 
    unnamed, contributes its inherited member domain; a named edge additionally contributes its 
    alias.** An owned creation contributes its actual creation declaration/name. A supplied 
    component contributes its formal/name through its explicit binding edge. These inputs do not 
    themselves grant visibility or select a winner.
    
    For each exposed `(root_world,context_view,mode)`, require exactly one authoritative 
    LookupRecord per name in its known domain, and no extra names. Surface contexts additionally 
    require intrinsic Surface. Outcomes are:
    
    | Outcome | Payload and public result |
    | --- | --- |
    | found | selected_source and target required; no negative candidates/reason. Source is a raw 
    immediate candidate; target follows explicit alias/binding/contextual-reference links. 
    Namespace target requires its exact continuation_view. |
    | absent | No target/source/candidates/continuation/reason. LookupError E_NAME in initial mode
     or E_MEMBER in member mode. This is a checked known-name absence, not pending. |
    | inaccessible | No success destination; nonempty canonical name-specific candidate evidence. 
    LookupError E_VISIBILITY. |
    | ambiguous | No success destination; actual competing candidate evidence. LookupError 
    E_AMBIGUOUS. |
    | unavailable | No success/candidate payload; explicit pending or unsupported reason, mapping 
    to NotImplementedError E_GRAPH_PENDING or E_GRAPH_UNSUPPORTED respectively. |
    
    Negative facts are trusted checked outcomes. Import validates complete coverage, candidate 
    categories/membership and structural links, not compiler visibility/selection correctness. In 
    a projection, found selected_source must belong to that name's public_sources; no excluded 
    source can authorize success. Negative evidence belongs to the complete canonical name-
    specific domain; its actual discriminator comes from the same checked operation. This 
    preserves known private errors without turning an excluded name into a public success. No 
    arbitrary recovery target is returned.
    
    Ordinary ambiguity requires distinct declaration candidates. A single canonical template 
    formal may justify ambiguity only through at least two represented candidate contexts: direct 
    formal membership with an actual binding, keyed by `(canonical nonprojection component-or-
    definition facade, selected source definition, full binding map sorted by formal identity)`. 
    Distinct providers with equal actuals count separately; repeated routes/Surface views of the 
    same provider do not. The same component with different bindings remains distinct. Runtime 
    locals, unrelated bindings or route count cannot supply this proof. Initial lexical snapshots 
    can supply only alternatives actually represented; do not invent a lexical provider owner. 
    These are structural consistency checks, not a reconstructed resolver.
    """
    part = 1
    status = 'source-qualified passage continuation, not independent adoption'
    partof = PartOf[TransportSection5]
    cites = Cites[TransportContract, TransportAcceptance]

