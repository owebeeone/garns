"""contracts/native_facts_are_prerequisites_not_serializer_repair: scoped records; follow typed links for supporting context."""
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

class TransportSection8(Contract):
    """
    Full source-qualified text is retained in the linked TransportSection8Part records. Apply the parent authority and supersession qualifiers to every part; splitting does not create additional independent requirements.
    """
    source_heading = 'Native facts are prerequisites, not serializer repairs'
    status = 'saved contract passage; accepted tuple is distinct from later dirty clarifications'
    implementation_status = 'specified, not proof of producer completeness'
    cites = Cites[TransportContract, TransportAcceptance]
    constrains = Constrains[NativeCompletion]

class TransportSection8Part1(SourcePassage):
    """
    ## Native facts are prerequisites, not serializer repairs
    
    Checked Expression/Callable/Type/Resource/Relation/Field/Concept/Requirement facts must share 
    the existing Session and retained expression arena. Graph construction and import do not run a
     second checker, re-evaluate constraints, reparse/reopen source, or extract semantics from 
    report JSON. Existing report coverage and graph coverage are separate contracts.
    
    The bridge must retain:
    
    - Actual contextual member selection `{canonical referent, role_owner, selected environment}` 
    for direct row fields **and resource-owned keys/fields**, with ordered complete canonical 
    member evidence. Resource.fields alone is insufficient.
    - Exact Source/View row, nonempty unique key paths, successful View query root, query 
    aliases/locals/projections/joins and row/result types; no fabricated Source query or empty 
    successful View fact.
    - Actual namespace status with typed unresolved-dependency reason/obligation and known 
    outcomes; actual Surface term/public eligibility; raw lookup source separately from target and
     continuation.
    - Owner-aware IdentityRole semantics and selected member facts under the invariant below; no 
    report-only reconstruction after native owner loss.
    - Formed Concept witness plus actual argument/default/forwarded source provenance; real 
    context-slot Signature proof, without a fake callable result or Unit.
    - Ordered family/all then selected/local Requirement facts with actual primary/selected owner,
     captured environment, condition root and clause origin. Selection must not invent a 
    positional family rebind.
    - Actual creation target-scope attachments in outer-to-inner order, and target-name 
    attachments, with real module references, owner paths and origins.
    
    If native checking has already lost an owner, reference context, argument origin or query 
    root, adding a JSON field alone cannot restore parity. The appropriate same-session producer 
    hook must be demonstrated. Missing facts yield explicit unsupported/unavailable behavior, 
    never a generic specialized-class substitute or guessed success. Structural type/expression 
    references may legitimately reach lexical helpers/captured bindings beyond world inventory; 
    import must not demand impossible membership-only proof of every checked link.
    
    ### IdentityRole owner retention and serialization invariant
    
    The confirmed native owner-loss probe selected the same named field through distinct R1 and R2
     identity owners and obtained the same BoundField with role_owner absent, even though the 
    reference consumer distinguishes those owners. This is an earlier semantic evidence loss, not 
    just a missing JSON property. The field/result schema type alone cannot recover which owner 
    was selected.
    
    The source contract constructs `T.IdentityRole` as a role constraint retaining the exact T 
    reference, including an actual resource, resource-kind input or dependent target formal. It 
    does not mean an unowned nominal marker named IdentityRole. A successful native member 
    operation must retain an owner-aware semantic term/fact, conceptually `IdentityRole(owner=T)`,
     whose key includes the actual canonical owner and selected context. Alias, optional, nominal 
    identity-carrier and trait/interface forwarding cannot replace T with a generic resource kind 
    or only the final row/type. Pending T remains a real dependent owner with its obligation; it 
    """
    part = 1
    status = 'source-qualified passage continuation, not independent adoption'
    partof = PartOf[TransportSection8]
    cites = Cites[TransportContract, TransportAcceptance]

