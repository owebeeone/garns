"""requirements/quality_r8: scoped records; follow typed links for supporting context."""
from garns_state_types import Requirement
from garns_state_relations import Cites
from garns_state_sources_ResolverPlan import (
    ResolverPlan,
)

class QualityR8(Requirement):
    """
    **R8. Correctness fixes**, each with tests and listed expected differences:
    - recursion through member references resolves correctly at every depth (today it is
      wrong from depth 2);
    - inheritance cycles are detected by instance identity, so terminating recursive
      inheritance is accepted and a true repeat is still `E_INHERITANCE_CYCLE`;
    - no crash: a panic never escapes to Python. It becomes the existing `E_INTERNAL`
      diagnostic (already emitted by `validator.py` and `analyzer.py` for unexpected
      failures), and stack overflow is prevented by R4.
    """
    source_id = 'R8'
    status = 'operator-approved requirement, subject to named amendments'
    acceptance_status = 'not inferred from capture'
    cites = Cites[ResolverPlan]

