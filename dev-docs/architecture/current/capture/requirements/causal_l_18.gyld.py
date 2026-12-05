"""requirements/causal_l: scoped records; follow typed links for supporting context."""
from garns_state_types import Requirement
from garns_state_relations import Cites
from garns_state_sources_CausalCells import (
    CausalCells,
)
from garns_state_sources_CausalContract import (
    CausalContract,
)
from garns_state_sources_OperatorDecisions import (
    OperatorDecisions,
)
from garns_state_sources_SchedulerPhaseTwo import (
    SchedulerPhaseTwo,
)
from garns_state_sources_ZipAcceptance import (
    ZipAcceptance,
)

class CausalTL120(Requirement):
    """
    | T-L120 | P3-220 | 6 | Complete declaration-time P0-1 rules, including errors in programs with no create or use. |
    """
    source_row_id = 'T-L120'
    status = 'accepted ledger obligation; detailed cells and later amendments linked, not silently rewritten'
    verification = 'not asserted by row presence'
    cites = Cites[CausalContract, CausalCells, OperatorDecisions, SchedulerPhaseTwo, ZipAcceptance]

class CausalTL121(Requirement):
    """
    | T-L121 | P3-221 | 6 | Audit the seven D4 worked ordering rows, each as a test. |
    """
    source_row_id = 'T-L121'
    status = 'accepted ledger obligation; detailed cells and later amendments linked, not silently rewritten'
    verification = 'not asserted by row presence'
    cites = Cites[CausalContract, CausalCells, OperatorDecisions, SchedulerPhaseTwo, ZipAcceptance]

class CausalTL122(Requirement):
    """
    | T-L122 | P3-223 | 3 | Complete template-only speculative-state invariants for rejected candidates. |
    """
    source_row_id = 'T-L122'
    status = 'accepted ledger obligation; detailed cells and later amendments linked, not silently rewritten'
    verification = 'not asserted by row presence'
    cites = Cites[CausalContract, CausalCells, OperatorDecisions, SchedulerPhaseTwo, ZipAcceptance]

class CausalTL123(Requirement):
    """
    | T-L123 | P3-225 | 6 | H2 completion with a pending expansion waits for the length, then completes against the formal. |
    """
    source_row_id = 'T-L123'
    status = 'accepted ledger obligation; detailed cells and later amendments linked, not silently rewritten'
    verification = 'not asserted by row presence'
    cites = Cites[CausalContract, CausalCells, OperatorDecisions, SchedulerPhaseTwo, ZipAcceptance]

class CausalTL124(Requirement):
    """
    | T-L124 | P3-226 | 3 | Close the causal admission and result-contract seams needed by Phase 3 selection consumers. |
    """
    source_row_id = 'T-L124'
    status = 'accepted ledger obligation; detailed cells and later amendments linked, not silently rewritten'
    verification = 'not asserted by row presence'
    cites = Cites[CausalContract, CausalCells, OperatorDecisions, SchedulerPhaseTwo, ZipAcceptance]

class CausalTL125(Requirement):
    """
    | T-L125 | P3-228 | 6 | Complete the D5 cross-form result, diagnostic and pending matrix. |
    """
    source_row_id = 'T-L125'
    status = 'accepted ledger obligation; detailed cells and later amendments linked, not silently rewritten'
    verification = 'not asserted by row presence'
    cites = Cites[CausalContract, CausalCells, OperatorDecisions, SchedulerPhaseTwo, ZipAcceptance]

class CausalTL126(Requirement):
    """
    | T-L126 | P3-229 | 6 | All Phase 3 D5 pending rechecks and immediate-substitution cases. |
    """
    source_row_id = 'T-L126'
    status = 'accepted ledger obligation; detailed cells and later amendments linked, not silently rewritten'
    verification = 'not asserted by row presence'
    cites = Cites[CausalContract, CausalCells, OperatorDecisions, SchedulerPhaseTwo, ZipAcceptance]

