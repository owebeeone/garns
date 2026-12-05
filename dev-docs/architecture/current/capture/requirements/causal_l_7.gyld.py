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

class CausalTL043(Requirement):
    """
    | T-L043 | P3-083 | 3 | Index failure inside an immediate substitution makes the candidate nonviable (Phase 3 seam) |
    """
    source_row_id = 'T-L043'
    status = 'accepted ledger obligation; detailed cells and later amendments linked, not silently rewritten'
    verification = 'not asserted by row presence'
    cites = Cites[CausalContract, CausalCells, OperatorDecisions, SchedulerPhaseTwo, ZipAcceptance]

class CausalTL044(Requirement):
    """
    | T-L044 | P3-086 | 6 | H6 value template argument: first, last and chained index, including pattern value positions |
    """
    source_row_id = 'T-L044'
    status = 'accepted ledger obligation; detailed cells and later amendments linked, not silently rewritten'
    verification = 'not asserted by row presence'
    cites = Cites[CausalContract, CausalCells, OperatorDecisions, SchedulerPhaseTwo, ZipAcceptance]

class CausalTL045(Requirement):
    """
    | T-L045 | P3-087 | 6 | H6 value template argument: index errors at an explicit site are hard |
    """
    source_row_id = 'T-L045'
    status = 'accepted ledger obligation; detailed cells and later amendments linked, not silently rewritten'
    verification = 'not asserted by row presence'
    cites = Cites[CausalContract, CausalCells, OperatorDecisions, SchedulerPhaseTwo, ZipAcceptance]

class CausalTL046(Requirement):
    """
    | T-L046 | P3-088 | 3 | H6 value template argument: dependent index error during immediate substitution is nonviable |
    """
    source_row_id = 'T-L046'
    status = 'accepted ledger obligation; detailed cells and later amendments linked, not silently rewritten'
    verification = 'not asserted by row presence'
    cites = Cites[CausalContract, CausalCells, OperatorDecisions, SchedulerPhaseTwo, ZipAcceptance]

class CausalTL047(Requirement):
    """
    | T-L047 | P3-089 | 6 | H6 value template argument: pending list and pending index stay pending, then resolve |
    """
    source_row_id = 'T-L047'
    status = 'accepted ledger obligation; detailed cells and later amendments linked, not silently rewritten'
    verification = 'not asserted by row presence'
    cites = Cites[CausalContract, CausalCells, OperatorDecisions, SchedulerPhaseTwo, ZipAcceptance]

class CausalTL048(Requirement):
    """
    | T-L048 | P3-091 | 6 | H6 value template argument: a string receiver is rejected |
    """
    source_row_id = 'T-L048'
    status = 'accepted ledger obligation; detailed cells and later amendments linked, not silently rewritten'
    verification = 'not asserted by row presence'
    cites = Cites[CausalContract, CausalCells, OperatorDecisions, SchedulerPhaseTwo, ZipAcceptance]

class CausalTL049(Requirement):
    """
    | T-L049 | P3-092 | 6 | H6 pack element: first, last and chained index, including pattern positions |
    """
    source_row_id = 'T-L049'
    status = 'accepted ledger obligation; detailed cells and later amendments linked, not silently rewritten'
    verification = 'not asserted by row presence'
    cites = Cites[CausalContract, CausalCells, OperatorDecisions, SchedulerPhaseTwo, ZipAcceptance]

