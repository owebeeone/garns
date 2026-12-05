"""requirements/quality_r7: scoped records; follow typed links for supporting context."""
from garns_state_types import Requirement
from garns_state_relations import Cites
from garns_state_sources_ResolverPlan import (
    ResolverPlan,
)

class QualityR7(Requirement):
    """
    **R7. Full variadic from the first commit.** No flag. Every rule in D1–D8, H1–H3 and H6
    is implemented as the corresponding area is built, with its acceptance tests.
    """
    source_id = 'R7'
    status = 'operator-approved requirement, subject to named amendments'
    acceptance_status = 'not inferred from capture'
    cites = Cites[ResolverPlan]

