"""contracts/one_wire_proposal_and_unchanged_existing_routes: scoped records; follow typed links for supporting context."""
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

class TransportSection3(Contract):
    """
    Full source-qualified text is retained in the linked TransportSection3Part records. Apply the parent authority and supersession qualifiers to every part; splitting does not create additional independent requirements.
    """
    source_heading = 'One wire proposal and unchanged existing routes'
    status = 'saved contract passage; accepted tuple is distinct from later dirty clarifications'
    implementation_status = 'specified, not proof of producer completeness'
    cites = Cites[TransportContract, TransportAcceptance]
    constrains = Constrains[NativeCompletion]

class TransportSection3Part1(SourcePassage):
    """
    ## One wire proposal and unchanged existing routes
    
    Use one coordinated **unreleased v2** schema. Do not publish two incompatible formats called 
    v2. Tags are allocated only after this shape is settled; existing numbers are not reused. If a
     v2 release intervenes, these deltas require the next supported version.
    
    | Record | Proposed delta | Why existing fields are insufficient |
    | --- | --- | --- |
    | FieldDetails | Nullable `default_expressions` and `policy_expressions` sequence NodeRefs | 
    Proposed unreleased additions: the pinned authored baseline has only declared_type. These 
    links associate ordered expression roots with a field; absent means no routines. Parameter 
    defaults have at most one root and no policy roots. |
    | DeclarationRecord | New relation view arm with RelationDetails below | Source/View are 
    generic public Declarations, but need explicit checked row/key/query/forwarding links. 
    ResourceDetails would change their public class/contract. |
    | DeclarationRecord | Nullable paired `referent`, `role_owner` | Owner, component_view, 
    alias_target, source origin and bindings cannot distinguish canonical Row.id from Items.id 
    without false ownership or substitution. |
    | DeclarationRecord | Nullable `semantic_reference` to a canonical same-kind/view declaration 
    | Nested argument occurrences can share semantic identity while exposing different 
    argument/binding origins. Canonical-only links cannot carry those observations. |
    | ComponentViewRecord | Role `surface_projection`; nullable `projection_of` and inline 
    `projection_members` | Canonical membership cannot express a distinct non-owning public-
    contract projection. |
    | ComponentViewRecord | Required `member_lookup_status: complete | pending` | Finite name rows
     cannot distinguish a genuine miss from an unresolved arbitrary unknown name while keeping the
     terminal definition inspectable. |
    | LookupRecord | Outcome `absent` | Known Surface exclusion can be ordinary absence or a 
    private error. Root-keyed rows must record that distinction without assuming it is invariant 
    across access contexts or overloading pending. |
    
    **Unwired requirements, target attachments, literal observations, scalar actual declaration 
    wrappers and the basic ConceptApplication arm do not themselves require new fields.** Existing
     RequirementRecord, TargetAttachmentRecord, Declaration argument/binding sequences, 
    ConceptExpressionDetails and nullable Expression.result_type must be used first. The two 
    FieldDetails routine links above are proposed unreleased additions relative to the pinned 
    authored schema, not an already committed wire route; no further routine field is selected. 
    The semantic_reference field is justified by the nested Box probe below and introduces no new 
    NodeTag or untyped reference blob.
    
    RelationDetails has:
    
    | Field | Contract |
    | --- | --- |
    | declared_row | Required Declaration reference to the exact checked nominal/constrained row 
    and captured context. |
    | key_paths | Ordered **nonempty list** of unique NamePaths; each path has nonempty 
    components. |
    | query | Null for Source; actual checked shared-arena Expression root required for View. |
    | forwarded_fields | Required sequence of contextual field references in checked canonical 
    """
    part = 1
    status = 'source-qualified passage continuation, not independent adoption'
    partof = PartOf[TransportSection3]
    cites = Cites[TransportContract, TransportAcceptance]

class TransportSection3Part2(SourcePassage):
    """
    row-field order. |
    
    Source/View retain generic Python Declaration class and their real kind. They gain no public 
    row_type, fields, identity_paths or Resource API through this private payload. Targets retain 
    ResourceDetails and Resource class. No source declaration is relabeled to fit a convenient 
    facet.
    """
    part = 2
    status = 'source-qualified passage continuation, not independent adoption'
    partof = PartOf[TransportSection3]
    cites = Cites[TransportContract, TransportAcceptance]

