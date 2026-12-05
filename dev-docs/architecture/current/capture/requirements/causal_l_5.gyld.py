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

class CausalTL029(Requirement):
    """
    | T-L029 | P3-065 | 6 | D4 row 6: [Tuple[A...], Tuple[B...]] vs [Tuple[A...], Tuple[Integer, B...]] selects the second |
    """
    source_row_id = 'T-L029'
    status = 'accepted ledger obligation; detailed cells and later amendments linked, not silently rewritten'
    verification = 'not asserted by row presence'
    cites = Cites[CausalContract, CausalCells, OperatorDecisions, SchedulerPhaseTwo, ZipAcceptance]

class CausalTL030(Requirement):
    """
    | T-L030 | P3-066 | 6 | D4 row 7: [Tuple[Integer, A...], Tuple[B...]] vs [Tuple[A...], Tuple[Integer, B...]] is ambiguous |
    """
    source_row_id = 'T-L030'
    status = 'accepted ledger obligation; detailed cells and later amendments linked, not silently rewritten'
    verification = 'not asserted by row presence'
    cites = Cites[CausalContract, CausalCells, OperatorDecisions, SchedulerPhaseTwo, ZipAcceptance]

class CausalTL031(Requirement):
    """
    | T-L031 | P3-067 | 6 | Nested sequence patterns F[Box[H, T...]] |
    """
    source_row_id = 'T-L031'
    status = 'accepted ledger obligation; detailed cells and later amendments linked, not silently rewritten'
    verification = 'not asserted by row presence'
    cites = Cites[CausalContract, CausalCells, OperatorDecisions, SchedulerPhaseTwo, ZipAcceptance]

class CausalTL032(Requirement):
    """
    | T-L032 | P3-068 | 6 | Several specialization packs with independent empty, one and many bindings each |
    """
    source_row_id = 'T-L032'
    status = 'accepted ledger obligation; detailed cells and later amendments linked, not silently rewritten'
    verification = 'not asserted by row presence'
    cites = Cites[CausalContract, CausalCells, OperatorDecisions, SchedulerPhaseTwo, ZipAcceptance]

class CausalTL033(Requirement):
    """
    | T-L033 | P3-069 | 6 | Same pack variable in two sequences binds only equal sequences |
    """
    source_row_id = 'T-L033'
    status = 'accepted ledger obligation; detailed cells and later amendments linked, not silently rewritten'
    verification = 'not asserted by row presence'
    cites = Cites[CausalContract, CausalCells, OperatorDecisions, SchedulerPhaseTwo, ZipAcceptance]

class CausalTL034(Requirement):
    """
    | T-L034 | P3-072 | 6 | Repeated pack-variable equality: same length and pairwise-equal identity |
    """
    source_row_id = 'T-L034'
    status = 'accepted ledger obligation; detailed cells and later amendments linked, not silently rewritten'
    verification = 'not asserted by row presence'
    cites = Cites[CausalContract, CausalCells, OperatorDecisions, SchedulerPhaseTwo, ZipAcceptance]

class CausalTL035(Requirement):
    """
    | T-L035 | P3-074 | 6 | Seam for 734: pack_length is an exact IntegerValue usable in value positions |
    """
    source_row_id = 'T-L035'
    status = 'accepted ledger obligation; detailed cells and later amendments linked, not silently rewritten'
    verification = 'not asserted by row presence'
    cites = Cites[CausalContract, CausalCells, OperatorDecisions, SchedulerPhaseTwo, ZipAcceptance]

