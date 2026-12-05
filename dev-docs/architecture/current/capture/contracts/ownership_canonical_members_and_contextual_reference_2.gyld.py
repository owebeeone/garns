"""contracts/ownership_canonical_members_and_contextual_reference: scoped records; follow typed links for supporting context."""
from garns_state_types import SourcePassage
from garns_state_relations import Cites, PartOf
from garns_state_contracts_ownership_canonical_members_and_contextual_reference import (
    TransportSection4,
)
from garns_state_sources_TransportAcceptance import (
    TransportAcceptance,
)
from garns_state_sources_TransportContract import (
    TransportContract,
)

class TransportSection4Part2(SourcePassage):
    """
    - The contextual record has no physical owner or component_view and owns no members. 
    Alias/constant payloads are null. It owns no default_expressions or policy_expressions; 
    absence or an explicitly permitted canonical empty sequence is allowed, never copied nonempty 
    roots.
    - Public name/path/origin/declared_type/bindings/arguments/requirements/attachments and 
    routine observations delegate to the canonical referent. This is **public metadata equality**,
     not equality of the facade's empty owned-routine payload. A convenience default_expression 
    getter follows referent before consulting routines.
    - Its origin is the canonical field's actual origin: a row field for Row.id, the actual 
    identity clause for implicit R.key. Query/use-site syntax retains its own span separately.
    - Its semantic identity is `(contextual_field, referent semantic identity, role_owner semantic
     identity)`, excluding coordinates, path spelling, traversal indices and report JSON. Repeated
     routes share it; different selected owners do not.
    
    Build a reverse index over **all** paired records, including unused ones. There is exactly one
     pair per field in O's complete canonical selectable-field domain and no extras. Source/View 
    forwarded_fields equals the ordered index result for its declared row. Target namespace fields
     use the same index over its full selectable-field domain while Resource.fields remains 
    independent. Missing key mapping plus missing key lookup still fails against the retained 
    canonical resource-owned member. Facades never enter TypeDetails.fields, ordinary 
    ComponentView.members or World.declarations. Canonical resource-owned members remain ordinary 
    members; whether they enter World inventory follows the established inventory contract, not 
    their availability through lookup.
    
    A suffix after a contextual field follows its canonical declared_type/carrier links with the 
    original root access. Context is not sticky: Items.detail.value returns ordinary Detail.value 
    unless that later operation itself selects another contextual namespace. Owner/referent/alias-
    carrier walks use identity guards; field/query/reference cycles remain links and finite 
    supplied paths terminate without recursive copying. Native illegal dependency cycles remain 
    native errors.
    """
    part = 2
    status = 'source-qualified passage continuation, not independent adoption'
    partof = PartOf[TransportSection4]
    cites = Cites[TransportContract, TransportAcceptance]

