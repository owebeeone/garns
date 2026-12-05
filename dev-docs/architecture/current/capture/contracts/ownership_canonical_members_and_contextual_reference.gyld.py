"""contracts/ownership_canonical_members_and_contextual_reference: scoped records; follow typed links for supporting context."""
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

class TransportSection4(Contract):
    """
    Full source-qualified text is retained in the linked TransportSection4Part records. Apply the parent authority and supersession qualifiers to every part; splitting does not create additional independent requirements.
    """
    source_heading = 'Ownership, canonical members and contextual references'
    status = 'saved contract passage; accepted tuple is distinct from later dirty clarifications'
    implementation_status = 'specified, not proof of producer completeness'
    cites = Cites[TransportContract, TransportAcceptance]
    constrains = Constrains[NativeCompletion]

class TransportSection4Part1(SourcePassage):
    """
    ## Ownership, canonical members and contextual references
    
    Retain the accepted distinctions between source-definition descriptor, canonical created 
    component, selected body view and public declaration facade. A primary facade owns its exact 
    created body; an owned-base facade belongs to that same canonical component and owns its 
    selected base body. A member's owner is the **immediate enclosing declaration facade**, not 
    blindly the primary creation. The separate component_view identifies the selected 
    interpretation. Shared edges never reparent a provider. Real definition namespaces have no 
    fabricated creation. Owned creations can be declared in an actual definition namespace; their 
    checked primary facade still belongs to that exact declaring facade.
    
    Every Source/View/Target namespace uses a definition-role ComponentView whose facade is that 
    bound relation/resource declaration, with its actual enclosing declaration owner and separate 
    context-independent source descriptor. `component=null` fabricates no new creation. Its 
    ordinary physical members retain actual owners. Field namespace lookup uses the checked 
    contextual references below, not a fast path that returns canonical fields.
    
    For a role owner O, define its canonical selectable-field domain from **two explicit 
    structural inputs**:
    
    1. Fields of its exact declared row/carrier/data-namespace links, preserving that nominal 
    row's identity and checked field order.
    2. Actual canonical Field declarations physically owned by O and recorded as ordinary members 
    of O's namespace. This includes the real identity-clause key of a rowless extern resource. 
    Such a field may have O, rather than a record, as its owner.
    
    Source/View use the applicable checked row-field domain. Targets include their applicable row 
    fields and actual resource-owned fields. Native member-selection facts establish the precise 
    domain and any precedence/collision outcome; import follows explicit links and never selects a
     winner. All real non-field namespace members, such as a supported resource catalogue, remain 
    ordinary checked members, not field facades. Their admission is separately assessed in the 
    coverage matrix.
    
    **ResourceDetails.fields remains exactly the canonical sequence returned by Resource.fields.**
     It can be empty while the namespace has the implicit key. Do not insert that key into 
    Resource.fields or invent a row to make domain derivation convenient. Conversely, a resource-
    owned key must not disappear merely because no row links exist. The ordinary namespace members
     and owner/member inverse checks provide its structural evidence; the complete contextual 
    index must cover it. Deleting a retained canonical member's membership is malformed. Deleting 
    all canonical source inputs and every corresponding record is compiler-fact forgery, not a 
    source-completeness claim import can prove independently.
    
    For paired contextual records:
    
    - kind is Field and view is Field. Referent is an ordinary noncontextual canonical Field, 
    owned by its actual record/type namespace **or actual resource namespace**, as proven by the 
    key case. Self/chained/contextual referents are forbidden.
    - role_owner is the exact bound Source/View relation or Target resource selected by the real 
    member operation. It may have different bindings/instance from the referent's owner. No 
    relation payload is attached to a Target.
    """
    part = 1
    status = 'source-qualified passage continuation, not independent adoption'
    partof = PartOf[TransportSection4]
    cites = Cites[TransportContract, TransportAcceptance]

