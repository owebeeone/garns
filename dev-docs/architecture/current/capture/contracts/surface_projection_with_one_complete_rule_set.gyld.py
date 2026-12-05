"""contracts/surface_projection_with_one_complete_rule_set: scoped records; follow typed links for supporting context."""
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

class TransportSection6(Contract):
    """
    Full source-qualified text is retained in the linked TransportSection6Part records. Apply the parent authority and supersession qualifiers to every part; splitting does not create additional independent requirements.
    """
    source_heading = 'Surface projection, with one complete rule set'
    status = 'saved contract passage; accepted tuple is distinct from later dirty clarifications'
    implementation_status = 'specified, not proof of producer completeness'
    cites = Cites[TransportContract, TransportAcceptance]
    constrains = Constrains[NativeCompletion]

class TransportSection6Part1(SourcePassage):
    """
    ## Surface projection, with one complete rule set
    
    Add surface_projection role with projection_of and projection_members. Projection_of points to
     an actual **nonprojection** eligible module namespace V. Component/definition/bindings 
    reflect V's real selected context, including no component for an uncreated definition. Its 
    distinct module facade P has its own component_view, no physical owner, and actual Surface 
    metadata. No creation, application, owner reassignment or alias trick is introduced.
    
    P has `members=[]`, `edges=[]`, `lexical_scopes=[]`. Its borrowed projection_members is an 
    inline list `{name,public_sources}`. It has exactly one entry for **every known canonical 
    member name** of V, excluding lexical names and intrinsic Surface, including 
    private/unmarked/formal names with an empty public_sources list. Sources are raw canonical 
    candidates before dereference. Public eligibility is captured by the native Surface operation;
     no import visibility inference or grouping by target identity is allowed.
    
    Each known partition name requires a root-keyed lookup row, even when public_sources is empty.
     This redesign replaces the old inline excluded_outcome/excluded_sources proposal and the 
    competing no-row/E_MEMBER rules with the explicit absent row above. Thus known private C can 
    be inaccessible while another known exclusion is absent; root-sensitive outcomes stay on 
    existing root-keyed records. Missing partition entries fail equality with V's structurally 
    derived known domain; missing rows fail row closure. Joint deletion of a public entry and row 
    cannot evade the retained canonical domain. Changing checked eligibility plus outcomes 
    consistently is semantic fact forgery, not independent source correctness import claims to 
    authenticate.
    
    An eligible canonical module contributes intrinsic Surface with its actual found or 
    unavailable outcome. Available P.Surface returns P with the same projection continuation; 
    projection_of cannot point to a projection, so this is an observation cycle, not an ownership 
    chain. Unsupported specialization-family Surface remains unavailable with real source 
    E_FAMILY_SURFACE diagnostics; no selected body/common interface is fabricated. Unsupported 
    kinds do not acquire this intrinsic.
    
    Projection lookup uses member mode, no lexical fallback, the original root access and its 
    checked public restriction. Found members retain canonical identity and continue in their 
    canonical namespace; projection is not sticky on Row.id or a later module. A later explicit 
    eligible Surface request establishes that later projection. Projecting a relation owner does 
    not create a second contextual role owner.
    
    | Surface case | Required result |
    | --- | --- |
    | Data and available Data.Surface | Distinct facade identities; same actual selected 
    definition/environment/created anchor. |
    | Data.Row and Data.Surface.Row; Row.id | Same canonical declarations, owners and field 
    identities. |
    | Empty complete namespace | Real projection, empty known partition, intrinsic self-Surface; 
    unknown member is E_MEMBER. |
    | Private/unmarked known names | Retained partition entries; required checked 
    absent/inaccessible/other negative row, no success from excluded sources. |
    | Public formal T | Its raw formal is eligible; target is actual bound or dependent 
    descriptor, no invented substitution. |
    """
    part = 1
    status = 'source-qualified passage continuation, not independent adoption'
    partof = PartOf[TransportSection6]
    cites = Cites[TransportContract, TransportAcceptance]

