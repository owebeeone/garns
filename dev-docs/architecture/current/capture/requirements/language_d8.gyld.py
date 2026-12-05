"""requirements/language_d8: scoped records; follow typed links for supporting context."""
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

class LanguageD8(Requirement):
    """
    ### D8. Intent-typed and constrained value consumption (draft decision 8)
    
    Pack consumption runs **exactly the scalar admission checks** for the receiving
    formal, applied to the already-formed element: kind (`matches_kind`/`check_kind`),
    constraint compatibility (`compatible`, including nominal intent rules and
    `E_CONSTRAINT`), family signature (`match_family`), selected-component check and module
    projection. The fail-closed rule is adopted: where the receiving constraint cannot be
    checked by the supported constant-type service, the result is a positioned
    `E_CONSTANT_UNSUPPORTED`, never silent acceptance as the base scalar type.
    
    **Operator amendment D-22, 1 November 2026:** nominal intent compatibility is a
    supported admission check, not arbitrary predicate evaluation. A formed Integer
    constant that does not satisfy the nominal intent gives `E_CONSTRAINT`, equally
    for scalar and captured arguments; a constrained candidate may be nonviable. An
    enclosing probe may soften a failure only when its decisive cause genuinely
    depends on that probe's substituted input (D-9). Reserve hard
    `E_CONSTANT_UNSUPPORTED` for checks the supported service cannot perform. No
    arbitrary intent-predicate evaluator is authorized by this amendment.
    """
    source_id = 'D8'
    authority_note = 'language rules retained; replace both-routes/Python implementation wording per ResolverPlan and D-31; H4 uses R4'
    cites = Cites[VariadicRules, ResolverPlan, OperatorDecisions]

