"""requirements/language_h5: scoped records; follow typed links for supporting context."""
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

class LanguageH5(Requirement):
    """
    ### H5. Every templatable kind and both routes
    
    Pack services apply to modules, worlds, builds, deployments, types, intents,
    records, traits, values, recipes, profiles, general aliases, concepts and
    module-family formal headers, through the shared owners. An unsupported route is an
    acceptance failure, not a skip. Expansion sites include every template `bracket_arguments`
    position: references, `create`, `inherits` base specs, alias targets, field types,
    guards and specialization patterns.
    """
    source_id = 'H5'
    authority_note = 'language rules retained; replace both-routes/Python implementation wording per ResolverPlan and D-31; H4 uses R4'
    cites = Cites[VariadicRules, ResolverPlan, OperatorDecisions]

