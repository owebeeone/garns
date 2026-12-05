"""requirements/causal_principle: scoped records; follow typed links for supporting context."""
from garns_state_types import Requirement
from garns_state_relations import Cites
from garns_state_sources_CausalContract import (
    CausalContract,
)
from garns_state_sources_ZipAcceptance import (
    ZipAcceptance,
)

class CausalPrinciple(Requirement):
    """
    ## 1. Principle
    
    Only an actual-argument-dependent failure in an allowed immediate context may reject a candidate (P0-1 rule 1, RustResolver-Phase0-Log.md 161-167; VariadicTemplates-ImplementationPlan-DRAFT.md 847-849). Independent errors, reached selected-body errors, ambiguity, cycles, resource failures and unsupported semantic services keep their hard behavior. Mandatory independent-sibling validation still applies after a dependent failure (VariadicTemplates-DRAFT.md 329-331). Definition-time impossibility from declared kinds, arity or deducibility is an error where written (P0-1 rules 1 and 4). A closed-false guard is an ordinary candidate filter (D-20, operator decision 1 November 2026); selected-body duplicate rule 3 remains selection-time (D-26).
    
    The open question this contract answers is not the principle but the procedure: which operation, which property of an input and which nesting of probes decide hard versus soft, construct by construct (second review P1-1).
    
    ## 2. Vocabulary
    
    | Term | Meaning |
    |---|---|
    | Immediate context | An interface opened for one candidate's substitution (`Substitution::interface`, `uses.rs:633-638`); its token marks causes that may reject that candidate |
    | Body barrier | A selected definition body (`Substitution::body`, `uses.rs:639-643`); it hides the caller's token, so failures inside are hard unless a new probe opens its own context |
    | Use evidence | The tokens an argument's property depends on, kept per use, never in semantic identity (`uses.rs:42-59`) |
    | Facet | Which property of an input a decision read: value, kind, type, validity, shape or member. An implementation vocabulary, not a language axiom |
    | Decisive failure | The one failure that justifies a candidate's rejection; earlier successful or unused operands are not part of it |
    | Rejection stage | Pattern, admission, non-deduced replay, guard, or the primary requirement |
    """
    status = 'accepted principle; caller evidence is separate from semantic identity'
    cites = Cites[CausalContract, ZipAcceptance]

