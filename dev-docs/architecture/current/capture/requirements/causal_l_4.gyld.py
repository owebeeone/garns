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

class CausalTL022(Requirement):
    """
    | T-L022 | P3-052 | 6 | Receiver dispatch: an indexable value xs[Args...] gives E_PACK_EXPANSION_CONTEXT |
    """
    source_row_id = 'T-L022'
    status = 'accepted ledger obligation; detailed cells and later amendments linked, not silently rewritten'
    verification = 'not asserted by row presence'
    cites = Cites[CausalContract, CausalCells, OperatorDecisions, SchedulerPhaseTwo, ZipAcceptance]

class CausalTL023(Requirement):
    """
    | T-L023 | P3-053 | 6 | Receiver dispatch: a pending receiver stays pending, then is rechecked after binding |
    """
    source_row_id = 'T-L023'
    status = 'accepted ledger obligation; detailed cells and later amendments linked, not silently rewritten'
    verification = 'not asserted by row presence'
    cites = Cites[CausalContract, CausalCells, OperatorDecisions, SchedulerPhaseTwo, ZipAcceptance]

class CausalTL024(Requirement):
    """
    | T-L024 | P3-058 | 6 | F[] with a pending receiver stays pending |
    """
    source_row_id = 'T-L024'
    status = 'accepted ledger obligation; detailed cells and later amendments linked, not silently rewritten'
    verification = 'not asserted by row presence'
    cites = Cites[CausalContract, CausalCells, OperatorDecisions, SchedulerPhaseTwo, ZipAcceptance]

class CausalTL025(Requirement):
    """
    | T-L025 | P3-060 | 6 | D4 row 1: [T, Rest...] vs [T, U] on [A, B] selects [T, U] |
    """
    source_row_id = 'T-L025'
    status = 'accepted ledger obligation; detailed cells and later amendments linked, not silently rewritten'
    verification = 'not asserted by row presence'
    cites = Cites[CausalContract, CausalCells, OperatorDecisions, SchedulerPhaseTwo, ZipAcceptance]

class CausalTL026(Requirement):
    """
    | T-L026 | P3-061 | 6 | D4 row 2: [T, Rest...] vs [Integer, Rest...] on [Integer, B] selects [Integer, Rest...] |
    """
    source_row_id = 'T-L026'
    status = 'accepted ledger obligation; detailed cells and later amendments linked, not silently rewritten'
    verification = 'not asserted by row presence'
    cites = Cites[CausalContract, CausalCells, OperatorDecisions, SchedulerPhaseTwo, ZipAcceptance]

class CausalTL027(Requirement):
    """
    | T-L027 | P3-062 | 6 | D4 row 3: [Integer, Rest...] vs [T, U] on [Integer, Text] is ambiguous |
    """
    source_row_id = 'T-L027'
    status = 'accepted ledger obligation; detailed cells and later amendments linked, not silently rewritten'
    verification = 'not asserted by row presence'
    cites = Cites[CausalContract, CausalCells, OperatorDecisions, SchedulerPhaseTwo, ZipAcceptance]

class CausalTL028(Requirement):
    """
    | T-L028 | P3-064 | 6 | D4 row 5: [T, Label, Rest...] vs [T, Rest...] on [A, "x"] selects the longer prefix |
    """
    source_row_id = 'T-L028'
    status = 'accepted ledger obligation; detailed cells and later amendments linked, not silently rewritten'
    verification = 'not asserted by row presence'
    cites = Cites[CausalContract, CausalCells, OperatorDecisions, SchedulerPhaseTwo, ZipAcceptance]

