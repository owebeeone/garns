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

class CausalTL050(Requirement):
    """
    | T-L050 | P3-093 | 6 | H6 pack element: index errors at an explicit site are hard |
    """
    source_row_id = 'T-L050'
    status = 'accepted ledger obligation; detailed cells and later amendments linked, not silently rewritten'
    verification = 'not asserted by row presence'
    cites = Cites[CausalContract, CausalCells, OperatorDecisions, SchedulerPhaseTwo, ZipAcceptance]

class CausalTL051(Requirement):
    """
    | T-L051 | P3-094 | 3 | H6 pack element: dependent index error during immediate substitution is nonviable |
    """
    source_row_id = 'T-L051'
    status = 'accepted ledger obligation; detailed cells and later amendments linked, not silently rewritten'
    verification = 'not asserted by row presence'
    cites = Cites[CausalContract, CausalCells, OperatorDecisions, SchedulerPhaseTwo, ZipAcceptance]

class CausalTL052(Requirement):
    """
    | T-L052 | P3-095 | 6 | H6 pack element: pending list and index stay pending, then resolve |
    """
    source_row_id = 'T-L052'
    status = 'accepted ledger obligation; detailed cells and later amendments linked, not silently rewritten'
    verification = 'not asserted by row presence'
    cites = Cites[CausalContract, CausalCells, OperatorDecisions, SchedulerPhaseTwo, ZipAcceptance]

class CausalTL053(Requirement):
    """
    | T-L053 | P3-097 | 6 | H6 pack element: runtime list or catalogue receiver gives E_PACK_ELEMENT_RUNTIME; string receiver rejected |
    """
    source_row_id = 'T-L053'
    status = 'accepted ledger obligation; detailed cells and later amendments linked, not silently rewritten'
    verification = 'not asserted by row presence'
    cites = Cites[CausalContract, CausalCells, OperatorDecisions, SchedulerPhaseTwo, ZipAcceptance]

class CausalTL054(Requirement):
    """
    | T-L054 | P3-099 | 6 | Pending pack never treated as empty: an unknown-length pack keeps every consumer pending. |
    """
    source_row_id = 'T-L054'
    status = 'accepted ledger obligation; detailed cells and later amendments linked, not silently rewritten'
    verification = 'not asserted by row presence'
    cites = Cites[CausalContract, CausalCells, OperatorDecisions, SchedulerPhaseTwo, ZipAcceptance]

class CausalTL055(Requirement):
    """
    | T-L055 | P3-100 | 6 | Unknown-length expansion arity: excess explicit fixed actuals are hard E_ARITY at declaration; otherwise pending. |
    """
    source_row_id = 'T-L055'
    status = 'accepted ledger obligation; detailed cells and later amendments linked, not silently rewritten'
    verification = 'not asserted by row presence'
    cites = Cites[CausalContract, CausalCells, OperatorDecisions, SchedulerPhaseTwo, ZipAcceptance]

class CausalTL056(Requirement):
    """
    | T-L056 | P3-101 | 6 | Identity: an empty pack ('pack', ()) differs from an omitted or unbound pack formal. |
    """
    source_row_id = 'T-L056'
    status = 'accepted ledger obligation; detailed cells and later amendments linked, not silently rewritten'
    verification = 'not asserted by row presence'
    cites = Cites[CausalContract, CausalCells, OperatorDecisions, SchedulerPhaseTwo, ZipAcceptance]

