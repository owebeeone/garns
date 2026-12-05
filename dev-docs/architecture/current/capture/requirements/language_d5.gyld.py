"""requirements/language_d5: scoped records; follow typed links for supporting context."""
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

class LanguageD5(Requirement):
    """
    ### D5. Pack length and indexed access (draft decision 5)
    
    Operator decision (30 October 2026): **indexing syntax `Pattern...[I]`**, with the C++26
    spelling (P2662 `Ts...[N]`), plus two builtins. All three share one implementation
    in the shared core.
    
    - **`Pattern...[I]`**: element `I` (zero-based) of the expansion of `Pattern`.
      - `Args...[0]` indexes a pack directly. `Box[Args]...[0]` indexes an elementwise
        expansion: it is `Box[` element 0 of `Args` `]`.
      - The result keeps its existing classification and identity: a type stays a type, a
        family stays a family.
      - It consumes the pack. `Args...[0]` is not an unexpanded use, and `Args...[0]...` is
        `E_EXPANSION_NOT_PACK`, because nothing is left to expand. `...[I]` on a pattern
        with no pack is also `E_EXPANSION_NOT_PACK`.
      - With several packs in the pattern, their lengths must match (D3 zip rule) before
        indexing.
    - **`pack_element[I, ...]`** (builtin) indexes any argument sequence. That includes
      concatenations that no single pattern can express, such as
      `pack_element[I, Integer, Rest...]`. For a single pattern,
      `pack_element[I, X...]` and `X...[I]` are defined to be identical: the same result,
      diagnostics and pending behavior, checked by a cross-form test.
    - **`pack_length[...]`** (builtin) is a compile-time IntegerValue, usable in
      `evaluate(...)` guards and value positions, e.g. `pack_length[Args...]`.
    - **Index rules, all three forms:**
      - `I` must be a compile-time Integer. A non-Integer gives `E_PACK_INDEX`.
      - A concrete out-of-range index is `E_PACK_INDEX`: hard at an explicit site, nonviable
        only inside an immediate substitution context under the existing causal-failure
        rules.
      - A pending `I` or pending pack stays pending.
    - **Shadowing.** The two builtins are ordinary names in the builtin scope, so a user
      declaration named `pack_length` hides the builtin in its scope (as `identity` can be
      hidden today); this is not an error. `...[` is syntax and cannot be shadowed.
    - Fold expressions are excluded (section 7). Recursion, indexing and `pack_length`
      cover the needs stated in the draft and elaboration.
    """
    source_id = 'D5'
    authority_note = 'language rules retained; replace both-routes/Python implementation wording per ResolverPlan and D-31; H4 uses R4'
    cites = Cites[VariadicRules, ResolverPlan, OperatorDecisions]

