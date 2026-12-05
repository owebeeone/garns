"""requirements/language_d2: scoped records; follow typed links for supporting context."""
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

class LanguageD2(Requirement):
    """
    ### D2. One trailing pack per primary header, several per specialization, no pack default (draft decision 2)
    
    Confirmed as the rule:
    
    - A primary/family header has at most one pack formal, and it is last
      (`E_PACK_POSITION`, `E_PACK_MULTIPLE`). A pack formal has no default: the grammar rejects
      one as a parse error (amended 1 November 2026 by operator decision D-10, which dropped
      `E_PACK_DEFAULT`).
    - A partial specialization's own header may declare **several** pack formals
      (operator decision). Each one may appear only as the trailing expansion of a
      sequence pattern, and each sequence has at most one such tail (D4). For example,
      `specialize[...A, ...B] module F[Tuple[A...], Tuple[B...]]` is valid: each pack is
      deduced from its own sequence. A specialization pack may sit anywhere in the
      specialization's own header, because those formals are deduced, not bound by position.
    - Binding (draft rule 2, kept): fixed formals bind first, positionally, with their
      defaults. Remaining actuals bind the pack. A pack is never "missing".
    - A module-family formal header may declare a pack: `module M[...Xs]`. Signature
      matching rules are in H2.
    """
    source_id = 'D2'
    authority_note = 'language rules retained; replace both-routes/Python implementation wording per ResolverPlan and D-31; H4 uses R4'
    cites = Cites[VariadicRules, ResolverPlan, OperatorDecisions]

