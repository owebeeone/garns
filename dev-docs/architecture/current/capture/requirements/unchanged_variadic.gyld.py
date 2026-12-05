"""requirements/unchanged_variadic: scoped records; follow typed links for supporting context."""
from garns_state_types import Requirement
from garns_state_relations import Cites
from garns_state_sources_VariadicRules import (
    VariadicRules,
)

class UnchangedVariadic(Requirement):
    """
    ## 8. Unchanged existing behavior that packs inherit
    
    - Compile-time evaluation scope: no runtime execution, and no arbitrary intent-predicate
      evaluation (D8).
    - Failure boundaries: hard explicit-argument errors; causal-context rejection only in
      immediate substitution; selected-body hard barrier; ambiguity, cycles and budgets
      are never mismatches.
    - Requirements: candidate-local `requires`, primary-only `requires all`, filtering before
      ordering, no condition-strength ranking.
    - Specialization ownership by the family's source package; aliases do not transfer it.
    - A supplied family's own `requires` clauses are checked at selection, not when the
      family is bound to a family formal (H2).
    - Separate creations stay separate instances; authored ASTs are shared and immutable.
    """
    status = 'preserve existing behaviour except explicit amendments'
    cites = Cites[VariadicRules]

