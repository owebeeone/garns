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

class CausalTL113(Requirement):
    """
    | T-L113 | P3-213 | 6 | Binding errors certain from declared kinds or arity are reported at the declaration, without any use. |
    """
    source_row_id = 'T-L113'
    status = 'accepted ledger obligation; detailed cells and later amendments linked, not silently rewritten'
    verification = 'not asserted by row presence'
    cites = Cites[CausalContract, CausalCells, OperatorDecisions, SchedulerPhaseTwo, ZipAcceptance]

class CausalTL114(Requirement):
    """
    | T-L114 | P3-214 | 6 | Form union and optional type expressions as type entities in template-argument positions. |
    """
    source_row_id = 'T-L114'
    status = 'accepted ledger obligation; detailed cells and later amendments linked, not silently rewritten'
    verification = 'not asserted by row presence'
    cites = Cites[CausalContract, CausalCells, OperatorDecisions, SchedulerPhaseTwo, ZipAcceptance]

class CausalTL115(Requirement):
    """
    | T-L115 | P3-215 | 6 | Runtime call, runtime list and catalogue indexing in a pack element give defined positioned diagnostics. |
    """
    source_row_id = 'T-L115'
    status = 'accepted ledger obligation; detailed cells and later amendments linked, not silently rewritten'
    verification = 'not asserted by row presence'
    cites = Cites[CausalContract, CausalCells, OperatorDecisions, SchedulerPhaseTwo, ZipAcceptance]

class CausalTL116(Requirement):
    """
    | T-L116 | P3-216 | 6 | Filed per-templatable-kind matrix instead of assuming the category mapping proves H5. |
    """
    source_row_id = 'T-L116'
    status = 'accepted ledger obligation; detailed cells and later amendments linked, not silently rewritten'
    verification = 'not asserted by row presence'
    cites = Cites[CausalContract, CausalCells, OperatorDecisions, SchedulerPhaseTwo, ZipAcceptance]

class CausalTL117(Requirement):
    """
    | T-L117 | P3-217 | 6 | General pending-to-concrete rechecking of applications, expansions and indices. |
    """
    source_row_id = 'T-L117'
    status = 'accepted ledger obligation; detailed cells and later amendments linked, not silently rewritten'
    verification = 'not asserted by row presence'
    cites = Cites[CausalContract, CausalCells, OperatorDecisions, SchedulerPhaseTwo, ZipAcceptance]

class CausalTL118(Requirement):
    """
    | T-L118 | P3-218 | 6 | Partial binding and recovery when another expansion or prefix-dependent operand fails. |
    """
    source_row_id = 'T-L118'
    status = 'accepted ledger obligation; detailed cells and later amendments linked, not silently rewritten'
    verification = 'not asserted by row presence'
    cites = Cites[CausalContract, CausalCells, OperatorDecisions, SchedulerPhaseTwo, ZipAcceptance]

class CausalTL119(Requirement):
    """
    | T-L119 | P3-219 | 6 | Explicit coverage of every required pending receiver and default combination. |
    """
    source_row_id = 'T-L119'
    status = 'accepted ledger obligation; detailed cells and later amendments linked, not silently rewritten'
    verification = 'not asserted by row presence'
    cites = Cites[CausalContract, CausalCells, OperatorDecisions, SchedulerPhaseTwo, ZipAcceptance]

