"""requirements/language_h3: scoped records; follow typed links for supporting context."""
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

class LanguageH3(Requirement):
    """
    ### H3. Classification algorithm by syntax shape (makes the amendment executable)
    
    The amendment says each element is classified by evaluation or resolution. The
    concrete dispatch, used identically by both routes:
    
    | Element syntax | Formation | Result |
    |---|---|---|
    | Union `A \\| B`, `optional T`, `optional[T]` | `resolve_type(..., 'argument')` | type entity |
    | Reference spine with member and bracket steps only | `resolve_reference(..., 'argument')`, dereference aliases; each bracket step dispatched on its receiver (below) | category of the resolved entity: type, constant value, module, bound module, family, component, concept application value, etc. |
    | Reference spine containing a call step `(...)` | none | `E_PACK_ELEMENT_RUNTIME` (no runtime execution) |
    | `Pattern...[I]` | indexing (D5) | the selected element, with its existing classification |
    | Any other expression (literals, list literals, operators, `supports`/`evaluate`) | `resolve_constant(..., expected=None)` | constant value with its own type |
    | A nested `Pattern...` | expansion (D3) | spliced elements, each already classified |
    
    Bracket steps. Since the square-bracket switch, application and indexing share one
    syntax, so the shape alone no longer separates them. Each bracket step is resolved
    through its receiver, left to right, exactly as the accepted switch does elsewhere:
    
    - **Template family:** an application, classified by its selected result.
    - **Compile-time constant list:** constant indexing (H6). The element is the selected
      list element, a constant value. If the index is not a compile-time constant, the
      element gives `E_PACK_ELEMENT_RUNTIME`.
    - **Any other indexable value** (a runtime list, a catalogue): runtime indexing, so
      the element gives `E_PACK_ELEMENT_RUNTIME`.
    - **Pending receiver:** the element stays pending with its syntax and environment. It is
      classified once the receiver is bound and is never guessed in the meantime.
    
    The `'argument'` purpose is chosen because it already suppresses the implicit
    default application performed for `'instantiate'`/`'inherit'`/`'type'` (in
    `resolve_reference.omitted`). An unapplied family therefore stays a family.
    """
    source_id = 'H3'
    authority_note = 'language rules retained; replace both-routes/Python implementation wording per ResolverPlan and D-31; H4 uses R4'
    cites = Cites[VariadicRules, ResolverPlan, OperatorDecisions]

