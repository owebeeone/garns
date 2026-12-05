"""requirements/language_h2: scoped records; follow typed links for supporting context."""
from garns_state_types import SourcePassage
from garns_state_relations import Cites, PartOf
from garns_state_requirements_language_h2 import (
    LanguageH2,
)
from garns_state_sources_OperatorDecisions import (
    OperatorDecisions,
)
from garns_state_sources_ResolverPlan import (
    ResolverPlan,
)
from garns_state_sources_VariadicRules import (
    VariadicRules,
)

class LanguageH2Part2(SourcePassage):
    """
    defaults and records every program whose meaning changes.
    
    **Where the relation is used.**
    - `match_family` at binding, in both routes. The candidate route gains family-parameter
      application and default handling; these are no longer "not yet supported".
    - Structural surface checks (`structural`) that compare family-kinded requirements.
    - Specialization pattern variables of family kind: a family matches a pattern
      variable `N[sig]` only if it satisfies `sig`.
    - **Ordering.** When one family matches several family-pattern candidates, a candidate
      whose signature S1 satisfies another candidate's signature S2 is at least as
      specific. A family whose own signature is a candidate's signature therefore always
      selects that candidate, so programs that select today keep their selection.
      Equivalent signatures tie, and the tie is `E_SPECIALIZATION_AMBIGUOUS`.
    
    **Result contracts.** `module M[sig]: Surface[...]` contracts (`expected_surface`) bind
    the formal's own parameters from the completed list. That includes a pack formal of S,
    bound as a pack (D6).
    
    **Not provable at binding, unchanged.** The supplied family's own `requires` clauses
    are still checked when the body's application is selected (`E_NO_SPECIALIZATION` /
    `E_TEMPLATE_REQUIREMENT`), exactly as today (section 8).
    
    Worked outcomes, each one a test (`Box[type T]`, `Pair[type T, type U]`,
    `Opt[type T, type U=Text]`, `Tuple[...Items]`, `Head[type T, ...Rest]`):
    
    | Formal | Supplied | Result |
    |---|---|---|
    | `module M[type T]` | `Box` | satisfies |
    | `module M[type T]` | `Tuple` | satisfies (`M[X]` → `Tuple[X]`) |
    | `module M[type T]` | `Opt` | satisfies (A's extra parameter is defaulted) |
    | `module M[type T]` | `Pair` | `E_FAMILY_SIGNATURE` (A's extra parameter has no default) |
    | `module M[type T, type U=Text]` | `Tuple` | satisfies (`M[X]` → `Tuple[X, Text]`) |
    | `module M[...Xs]` | `Tuple` | satisfies |
    | `module M[...Xs]` | `Head` | `E_FAMILY_SIGNATURE` (`M[]` is not accepted by `Head`) |
    | `module M[type T, ...Xs]` | `Head` | satisfies |
    | `module M[...Xs]` | `Box` | `E_FAMILY_SIGNATURE` (no pack) |
    | `module M[target T]` | `Box` | `E_FAMILY_SIGNATURE` (kind) |
    | `module M[module G[type T]]` | `W[module G[type T, type U]]` | `E_FAMILY_SIGNATURE` (nested,
     reversed: `G[type T]` does not satisfy `G[type T, type U]`) |
    | `module M[module G[type T, type U]]` | `W[module G[type T]]` | `E_FAMILY_SIGNATURE` (nested,
     reversed: `G[type T, type U]` does not satisfy `G[type T]`) |
    | `module M[module G[...Xs]]` | `W[module G[type T]]` | satisfies (`G[...Xs]` satisfies 
    `G[type T]`) |
    """
    part = 2
    status = 'source-qualified passage continuation, not independent adoption'
    partof = PartOf[LanguageH2]
    cites = Cites[VariadicRules, ResolverPlan, OperatorDecisions]

