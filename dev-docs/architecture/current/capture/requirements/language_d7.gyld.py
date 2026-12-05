"""requirements/language_d7: scoped records; follow typed links for supporting context."""
from garns_state_types import Requirement
from garns_state_relations import Cites
from garns_state_sources_OperatorDecisions import (
    OperatorDecisions,
)
from garns_state_sources_ResolverPlan import (
    ResolverPlan,
)
from garns_state_sources_VariadicRules import (
    VariadicRules,
)

class LanguageD7(Requirement):
    """
    ### D7. Qualifiers and type ascription (draft decision 7)
    
    There is no qualifier or ascription syntax. The amendment's single-binding rules
    leave no case that needs one. The one case that needs extra type information, an
    untyped empty list, is an error (`E_PACK_ELEMENT_UNTYPED`). It already has a supported
    spelling with existing features: bind the list through a typed public value formal and
    pass the reference, e.g.
    `module Typed[public value V:list[Integer]] {}` then `Typed[[]].V`. This is a
    closing decision, not a deferral: if no qualifier exists, nothing can depend on one.
    """
    source_id = 'D7'
    authority_note = 'language rules retained; replace both-routes/Python implementation wording per ResolverPlan and D-31; H4 uses R4'
    cites = Cites[VariadicRules, ResolverPlan, OperatorDecisions]

