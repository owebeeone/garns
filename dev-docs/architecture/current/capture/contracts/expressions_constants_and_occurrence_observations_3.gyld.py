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

class TransportSection7Part3(SourcePassage):
    """
    Import resolves semantic_reference once and checks the following finite structural contract 
    with identity-pair guards:
    
    1. The target is canonical, same kind/view, with compatible canonical name/path and selected 
    declaration/facet structure. It is not an unrelated node, a source-only placeholder, an alias 
    hop or a fabricated specialized class.
    2. Argument lengths and order agree. Actuals are semantically equal only if they normalize to 
    the same canonical declaration identity, or are exact equal **typed** constants (including 
    list element-type identity and recursive payload). Boolean 1 and Integer 1 are different; 
    decimals/null do not enter scalar constant admission. A display name, matching origin, payload
     hash or equal final schema type is not enough.
    3. Binding formal descriptors are canonical actual template formals (semantic_reference is 
    forbidden on a formal descriptor); full binding key sets agree, and each actual is deeply 
    semantically equal. Own-formal versus captured associations are the actual binder-produced 
    associations, preserved by explicit formal references. Import does not zip selected formals to
     family arguments or infer an association by equal value. Distinct slots with equal payloads 
    retain distinct occurrence references when their observations differ; missing/ambiguous 
    associations reject.
    4. Public semantic links normalize consistently, including declared types, aliases, callable 
    parameters/body, conditions/requires, field routines and attachments. Compare source syntax 
    structure/tokens and normalized reference links where applicable, not by evaluating 
    expressions. Actual optional observations remain subject to their own category rules; absence 
    does not authorize inferred facts. Arbitrary changed bodies, targets, binding sets, argument 
    order or facet kind reject.
    5. Namespace-valued occurrences continue in the canonical target's namespace view. Lookup 
    validation follows semantic_reference before checking continuation; the occurrence itself does
     not become a second facade or obtain lexical fallback. Raw candidate-domain and ownership 
    checks use canonical references, while selected public targets may be occurrence records with 
    equivalent identity.
    
    ConceptExpressionDetails.concept may reference the actual occurrence Concept declaration; its 
    arguments sequence must be the exact ordered **occurrence reference IDs** returned by that 
    Concept's arguments. Those arguments semantically match the canonical Concept's arguments 
    under the rules above, but need not be the same physical IDs. `.concept.arguments`, 
    `.concept.bindings` and Expression.arguments therefore agree on per-use observations without 
    losing the canonical semantic identity. Repeated, explicit, implicit-default, named and 
    forwarded bindings require acceptance tests; nested argument/reference packs are traversed as 
    links, not flattened or guessed.
    
    For contextual fields, keep exactly one **canonical contextual facade** per `(canonical 
    referent, canonical role owner)`. A further occurrence of that same contextual reference uses 
    semantic_reference to that facade and leaves its own referent/role_owner pair null; do not 
    duplicate the pair or physical owner. Its public getters retain the actual per-use 
    observations while semantic identity delegates to the canonical contextual facade. A pair's 
    ordinary canonical referent is never an occurrence record. Occurrence role-owner observations 
    normalize to the same actual canonical relation/resource identity; different actual owners 
    remain distinct.
    
    Canonical semantic IDs exclude coordinates and occurrence origins. Occurrence IDs use the 
    canonical semantic identity plus a stable observation owner, relative CST occurrence and 
    """
    part = 3
    status = 'source-qualified passage continuation, not independent adoption'
    partof = PartOf[TransportSection7]
    cites = Cites[TransportContract, TransportAcceptance]

class TransportSection7Part4(SourcePassage):
    """
    argument/binding slot path, excluding source coordinates and global traversal order. Identical
     payloads in distinct positions remain distinct occurrence records where needed. Inserting 
    unrelated declarations/blank lines preserves those IDs while updating origins. No reference 
    cycle may be hidden by identity normalization; permitted type/field/query cycles use guarded 
    walks.
    
    The same normalization applies to nested actual declaration views, not only the outer Concept.
     Generic arguments and binding actuals may reference occurrence declarations; typed Value 
    access remains available only through each value declaration's constant_value. The actual 
    formed witness, selected environment, default-completed ordered arguments and source 
    provenance remain required producer evidence. A missing actual frame/provenance hook blocks 
    implementation acceptance, but is not a missing wire choice: existing declaration payloads 
    plus semantic_reference carry it. No fake Unit/result type, caller-derived origin, or invented
     pack Declaration is permitted.
    """
    part = 4
    status = 'source-qualified passage continuation, not independent adoption'
    partof = PartOf[TransportSection7]
    cites = Cites[TransportContract, TransportAcceptance]

