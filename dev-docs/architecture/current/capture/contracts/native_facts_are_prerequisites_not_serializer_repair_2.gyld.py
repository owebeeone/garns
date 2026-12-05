"""contracts/native_facts_are_prerequisites_not_serializer_repair: scoped records; follow typed links for supporting context."""
from garns_state_types import SourcePassage
from garns_state_relations import Cites, PartOf
from garns_state_contracts_native_facts_are_prerequisites_not_serializer_repair import (
    TransportSection8,
)
from garns_state_sources_TransportAcceptance import (
    TransportAcceptance,
)
from garns_state_sources_TransportContract import (
    TransportContract,
)

class TransportSection8Part2(SourcePassage):
    """
    is not a completed resource.
    
    Checking a value against `T.IdentityRole` checks the actual field's **role owner** against T 
    (or the existing resource-kind wildcard) and requires an identity-typed carrier, retaining the
     existing dependent-owner behavior. The carrier's target is a separate reference: a field 
    selected through First can have type `identity[Other]`, satisfy First.IdentityRole, and yield 
    Other from `IdentityRoleTarget`. That constructor extracts the actual type argument of the 
    checked identity carrier, not the role owner. Optional identity carriers and nominal wrappers 
    preserve both facts; neither can be guessed from a field name, path or resource-row shape. 
    This distinction follows `garns/frontend/templates.py:97–111,471–487`, not a new language 
    policy. Distinct role owners sharing one row are not interchangeable; aliases/diamonds 
    reaching the same selected owner deduplicate.
    
    A completed field selection then records a typed same-session fact `{receiver, raw_source, 
    canonical_field, role_owner, result_type, selected_environment}`. The canonical_field is the 
    actual selected row/resource-owned Field; role_owner is the actual resource/relation selected 
    by the owner-aware operation, not its schema type or the caller. The fact is keyed by the 
    actual member operation/context, so the serializer never independently enumerates a row and 
    infers ownership. The native semantic key preserves owner before canonical result-type 
    projection. Required facts must also cover implicit R.key and cross-owner generic rows.
    
    Publication turns canonical_field into the ordinary Field reference, role_owner into its real 
    declaration reference, and their pair into the canonical contextual facade. Per-use 
    argument/binding observations use semantic_reference occurrence records, not a second 
    contextual pair. Name/lookup targets select that reference; result_type remains the actual 
    field type. Any exposed role-constraint declaration retains its actual kind/reference identity
     from the owner-aware producer; it is not relabeled as Type, Resource or a fabricated argument
     list. Import validates the resulting category, pair, canonical-domain and semantic-reference 
    links; it does not rerun IdentityRole matching or prove native compiler correctness.
    
    This is a specified producer prerequisite, not a claim that current native code already 
    implements every owner-aware path. Acceptance must demonstrate two distinct owners with 
    identical row/type, aliases to one owner, constrained generic target formals, optional/nominal
     carriers, IdentityRoleTarget extraction, and imported contextual lookup identity. If an 
    earlier native operation drops owner, fix that operation and its shared fact/key **before** 
    serialization; adding a field to report JSON is not an acceptable substitute. The prospective 
    owner-aware term may be an internal tagged term or equivalent typed retained fact, but its 
    observable owner invariant and serialization path above are mandatory and do not depend on 
    that internal implementation choice.
    
    ### Anonymous query rows use existing type/field records
    
    A checked anonymous/projected row is represented by an actual canonical synthetic Type/record 
    declaration and its ordered canonical Field declarations using existing 
    TypeDetails/FieldDetails and declared_type links. Its name/kind, field labels, result types, 
    scope/binder identity and origins come from the native QueryFact/JoinFact/result-type 
    producers; the graph does not invent a named source record, infer fields from display text or 
    erase nominal declared rows. List/optional/carrier applications refer to that actual row 
    declaration through existing arguments and carrier links. Query aliases and implicit-field 
    locals use existing Local Field declarations with actual binder scope/name occurrence 
    """
    part = 2
    status = 'source-qualified passage continuation, not independent adoption'
    partof = PartOf[TransportSection8]
    cites = Cites[TransportContract, TransportAcceptance]

class TransportSection8Part3(SourcePassage):
    """
    identity, not template formals or inventory members. If per-use observations vary, 
    semantic_reference supplies occurrence views of the same semantic row/actuals.
    
    This fixes the representation choice without claiming producer completeness. The native 
    producer must supply a finite typed field/type graph and source provenance; graph import 
    checks those categories, ordering, local-owner and normalized-reference links without 
    evaluating projection/join expressions or reconstructing a query. Actual anonymous-row, 
    renamed/duplicate-label, key-lineage, nested carrier, query-alias and shadowed-local tests are
     implementation gates. Missing such facts is P (producer/consumer wiring), not authority to 
    introduce an opaque row payload or fake generic view.
    """
    part = 3
    status = 'source-qualified passage continuation, not independent adoption'
    partof = PartOf[TransportSection8]
    cites = Cites[TransportContract, TransportAcceptance]

