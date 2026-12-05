"""contracts/expressions_constants_and_occurrence_observations: scoped records; follow typed links for supporting context."""
from garns_state_types import SourcePassage
from garns_state_relations import Cites, PartOf
from garns_state_contracts_expressions_constants_and_occurrence_observations import (
    TransportSection7,
)
from garns_state_sources_TransportAcceptance import (
    TransportAcceptance,
)
from garns_state_sources_TransportContract import (
    TransportContract,
)

class TransportSection7Part2(SourcePassage):
    """
    The two C applications have equal formed-Concept identity; their Box argument declarations 
    also have equal identity. Nevertheless `.concept.arguments[0].arguments[0].origin` points to 
    different explicit 1 tokens (columns 98 and 112 in the single-line probe). A canonical 
    nonconstant Box link plus only the outer argument pack cannot encode both nested observations.
     Dropping origins, choosing the first use, returning bare Values or silently changing semantic
     identity would lose confirmed behavior. This establishes the need for an explicit semantic-
    reference relationship rather than a speculative generic overlay.
    
    Add nullable `DeclarationRecord.semantic_reference: NodeRef`. Null denotes a canonical 
    declaration/reference; existing ViewConstant occurrence records instead use their Value 
    payload as the semantic anchor and do not need semantic_reference. Some points **directly to a
     canonical DeclarationRecord of the same kind and view**, representing the same selected 
    semantic declaration. It is neither source_definition, alias_target, the contextual field 
    referent nor a new creation. Semantic-reference chains, self links and cycles are forbidden. 
    ViewConstant uses its existing payload normalization rather than an additional 
    semantic_reference; template formal descriptors also remain canonical. No new NodeTag is 
    needed.
    
    An occurrence declaration:
    
    - Has owner=null and component_view=null, owns no declaration/body membership, and never 
    enters ComponentView.members, canonical field lists, lexical declaration scopes, base/creation
     edges or World.declarations inventory. It denotes its canonical declaration through 
    semantic_reference; it is not another physical declaration.
    - Retains the canonical public class, name, path, selected definition and semantic facets. Its
     existing argument/binding/origin fields and reference-valued observations carry the **actual 
    per-use** metadata. Origins are actual source facts, not invented application coordinates or 
    an omitted canonical origin.
    - Uses existing declaration/view payloads. Semantic facet structure stays equivalent to the 
    canonical facet; per-use references may point to occurrence records recursively. If a public 
    expression observation varies with the captured occurrence environment, its existing 
    expression graph links preserve that observation while retaining the same source 
    syntax/semantic reference structure. This is linked observation data, not a second checker or 
    copied owning body.
    - Has public Declaration.identity equal to its canonical semantic target, while its portable 
    occurrence record ID remains distinct. Canonical ViewConstant references continue using exact 
    value identity; redundant occurrence Value records do not change that identity. No arbitrary 
    semantic-ID string is trusted; equality is delegated through an explicit typed canonical 
    reference and validated relationships.
    
    The source publisher interns canonical declarations by the **actual native semantic key**: 
    selected source declaration/body, actual instance or definition context, full captured 
    bindings and default-completed ordered arguments, using canonical semantic actual identities. 
    It obtains these from the retained binder/selection, not a graph-side positional rebind, 
    origin hash or reconstructed application. The canonical Concept link is shared by 
    repeated/defaulted equivalent applications. Each observed occurrence then carries its actual 
    argument and binding references recursively: outer C, inner Box and constant 1 may each have 
    separate occurrence records as needed. The actual declaration origin of C/Box is preserved; 
    nested constant origins remain their own real use/default origins.
    """
    part = 2
    status = 'source-qualified passage continuation, not independent adoption'
    partof = PartOf[TransportSection7]
    cites = Cites[TransportContract, TransportAcceptance]

