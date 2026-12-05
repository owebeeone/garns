"""requirements/language_d3: scoped records; follow typed links for supporting context."""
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

class LanguageD3(Requirement):
    """
    ### D3. Expansion scope (draft decision 3)
    
    All of the following are in scope:
    
    1. **Direct forwarding** `Args...`.
    2. **Elementwise expansion** `Box[Args]...`: the pattern is any template argument
       containing at least one unexpanded pack name. It produces one actual per element,
       in order, substituting the element's existing binding. It does not reparse a
       spelling.
    3. **Multiple packs in one pattern** `Pair[Keys, Values]...`: positional zip. Every
       pack named in the pattern must have the same length. A concrete mismatch is
       `E_PACK_LENGTH_MISMATCH`. A mismatch already determined by known lengths is reported
       without waiting for other pending lengths; hard versus soft follows the decisive
       evidence and boundary. Otherwise an unknown required length keeps the expansion
       pending (operator decision D-17, 1 November 2026).
    4. **Several expansions in one argument list** `F[A..., Integer, B...]`: in
       non-pattern (forwarding) positions they concatenate in order. No deduction is
       involved, so no ordering rule is needed.
    
    Restrictions, each with a defined diagnostic:
    
    - An expansion may appear only inside a *template* argument list. Outside
      `bracket_arguments`, `...` is a parse error (D1). Inside brackets the receiver
      decides:
      - a family receiver accepts the expansion;
      - an indexable-value receiver, as in `xs[Args...]`, gives `E_PACK_EXPANSION_CONTEXT`;
      - a pending receiver, as in `M.Items[Args...]` with `M` unbound, stays pending and is
        checked after binding.
    - A pack name used without `...`, and not as the receiver of `...[I]`, gives
      `E_PACK_UNEXPANDED` (draft rule 6).
    - `...` on a pattern with no pack name gives `E_EXPANSION_NOT_PACK`.
    - A pack name already under an inner `...` cannot be expanded again by an outer one
      (`E_PACK_NESTED_EXPANSION`). This is the only nesting rule; it is listed in section 7.
    - In a **specialization pattern** (a deduction context), the only expansion allowed is
      one bare trailing pack name per sequence (D4). Different sequences in the same
      pattern may each end in their own pack. An elementwise pattern there gives
      `E_PACK_PATTERN`, because `Box[T]...` cannot be deduced from a sequence by
      first-order matching.
    """
    source_id = 'D3'
    authority_note = 'language rules retained; replace both-routes/Python implementation wording per ResolverPlan and D-31; H4 uses R4'
    cites = Cites[VariadicRules, ResolverPlan, OperatorDecisions]

