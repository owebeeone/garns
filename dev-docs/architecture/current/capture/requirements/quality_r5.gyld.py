"""requirements/quality_r5: scoped records; follow typed links for supporting context."""
from garns_state_types import Requirement
from garns_state_relations import Cites
from garns_state_sources_ResolverPlan import (
    ResolverPlan,
)

class QualityR5(Requirement):
    """
    **R5. Determinism.** Identical input gives identical output, run to run and machine to
    machine. Anything that reaches output (diagnostics, selection trace, graph, reports)
    uses insertion-ordered collections or explicit sorting. Unordered hash maps are used
    only for lookups whose iteration order never escapes. No randomness anywhere.
    """
    source_id = 'R5'
    status = 'operator-approved requirement, subject to named amendments'
    acceptance_status = 'not inferred from capture'
    cites = Cites[ResolverPlan]

