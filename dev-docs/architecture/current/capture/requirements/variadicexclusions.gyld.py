"""requirements/variadicexclusions: scoped records; follow typed links for supporting context."""
from garns_state_types import Requirement
from garns_state_relations import Cites
from garns_state_sources_VariadicRules import (
    VariadicRules,
)

class VariadicExclusions(Requirement):
    """
    ## 7. Excluded by design (defined diagnostics, not deferred)
    
    | Form | Outcome | Reason |
    |---|---|---|
    | More than one pack in a primary or family-formal header | `E_PACK_MULTIPLE` | Positional binding would be ambiguous. (Specialization headers may declare several; D2.) |
    | Two pack tails in one pattern sequence, or a tail that is not last | `E_PACK_PATTERN` | The split point is not deducible. |
    | Pack default | Parse error: the grammar has no default for a pack formal (amended 1 November 2026, D-10; `E_PACK_DEFAULT` dropped) | An empty pack is already the "nothing supplied" case. |
    | `public ...Args` | `E_PACK_PUBLIC` | Packs are not members; index with `Args...[I]`. |
    | Re-expanding a pack inside an already expanded pattern | `E_PACK_NESTED_EXPANSION` | The meaning (Cartesian or nested) is not first-order. |
    | Elementwise pattern in a specialization pattern | `E_PACK_PATTERN` | Not deducible by first-order matching. |
    | Expansion outside bracket arguments (calls, list literals, bodies, expressions) | Parse error | Packs are compile-time argument sequences only. |
    | Expansion inside an index bracket (`xs[Args...]`) | `E_PACK_EXPANSION_CONTEXT` | Only template applications take argument sequences. |
    | Whitespace inside `...[` | Parse error | Keeps expansion and indexing conflict-free (D1). |
    | Fold expressions | No syntax exists (ordinary parse error) | Covered by recursion and `pack_length`. |
    | Runtime variadic functions/predicates; packs in function parameters | No syntax exists | Draft boundary: functions do not gain template headers. |
    | Named template arguments, skip markers | No syntax exists | Draft defaults rule. |
    | Qualifier / type-ascription syntax | No syntax exists | D7. |
    | Proving constraint implication beyond token identity (family signatures) | `E_FAMILY_SIGNATURE` | H2 rule 3: today's conservative proof is kept. |
    """
    status = 'controlling language/acceptance source passage; no execution inferred'
    cites = Cites[VariadicRules]

