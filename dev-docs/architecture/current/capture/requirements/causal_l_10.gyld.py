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

class CausalTL064(Requirement):
    """
    | T-L064 | P3-116 | 6 | H2 worked row: M[module G[type T]] with W[module G[type T, type U]] is E_FAMILY_SIGNATURE (nested, reversed). |
    """
    source_row_id = 'T-L064'
    status = 'accepted ledger obligation; detailed cells and later amendments linked, not silently rewritten'
    verification = 'not asserted by row presence'
    cites = Cites[CausalContract, CausalCells, OperatorDecisions, SchedulerPhaseTwo, ZipAcceptance]

class CausalTL065(Requirement):
    """
    | T-L065 | P3-117 | 6 | H2 worked row: M[module G[type T, type U]] with W[module G[type T]] is E_FAMILY_SIGNATURE (nested, reversed). |
    """
    source_row_id = 'T-L065'
    status = 'accepted ledger obligation; detailed cells and later amendments linked, not silently rewritten'
    verification = 'not asserted by row presence'
    cites = Cites[CausalContract, CausalCells, OperatorDecisions, SchedulerPhaseTwo, ZipAcceptance]

class CausalTL066(Requirement):
    """
    | T-L066 | P3-121 | 6 | Completion with pending M[Xs...] waits for the length, then completes and checks arity. |
    """
    source_row_id = 'T-L066'
    status = 'accepted ledger obligation; detailed cells and later amendments linked, not silently rewritten'
    verification = 'not asserted by row presence'
    cites = Cites[CausalContract, CausalCells, OperatorDecisions, SchedulerPhaseTwo, ZipAcceptance]

class CausalTL067(Requirement):
    """
    | T-L067 | P3-122 | 6 | Body M[Text, Text] against module M[type T] is E_ARITY even when the supplied family accepts it. |
    """
    source_row_id = 'T-L067'
    status = 'accepted ledger obligation; detailed cells and later amendments linked, not silently rewritten'
    verification = 'not asserted by row presence'
    cites = Cites[CausalContract, CausalCells, OperatorDecisions, SchedulerPhaseTwo, ZipAcceptance]

class CausalTL068(Requirement):
    """
    | T-L068 | P3-123 | 6 | H2 ordering: Box selects specialize[module N[type T]]; Tuple selects the more specific N[...Xs] candidate. |
    """
    source_row_id = 'T-L068'
    status = 'accepted ledger obligation; detailed cells and later amendments linked, not silently rewritten'
    verification = 'not asserted by row presence'
    cites = Cites[CausalContract, CausalCells, OperatorDecisions, SchedulerPhaseTwo, ZipAcceptance]

class CausalTL069(Requirement):
    """
    | T-L069 | P3-124 | 6 | H2 ordering: two equivalent family-pattern signatures tie with E_SPECIALIZATION_AMBIGUOUS. |
    """
    source_row_id = 'T-L069'
    status = 'accepted ledger obligation; detailed cells and later amendments linked, not silently rewritten'
    verification = 'not asserted by row presence'
    cites = Cites[CausalContract, CausalCells, OperatorDecisions, SchedulerPhaseTwo, ZipAcceptance]

class CausalTL070(Requirement):
    """
    | T-L070 | P3-125 | 3 | Family pattern variable whose signature the family does not satisfy is nonviable, with retained rejection evidence. |
    """
    source_row_id = 'T-L070'
    status = 'accepted ledger obligation; detailed cells and later amendments linked, not silently rewritten'
    verification = 'not asserted by row presence'
    cites = Cites[CausalContract, CausalCells, OperatorDecisions, SchedulerPhaseTwo, ZipAcceptance]

