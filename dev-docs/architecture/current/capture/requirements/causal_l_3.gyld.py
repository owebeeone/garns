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

class CausalTL015(Requirement):
    """
    | T-L015 | P3-039 | 6 | A / Args... expands the union pattern A / Args once per element |
    """
    source_row_id = 'T-L015'
    status = 'accepted ledger obligation; detailed cells and later amendments linked, not silently rewritten'
    verification = 'not asserted by row presence'
    cites = Cites[CausalContract, CausalCells, OperatorDecisions, SchedulerPhaseTwo, ZipAcceptance]

class CausalTL016(Requirement):
    """
    | T-L016 | P3-041 | 6 | Direct expansion Args... with empty, one-element and many-element packs |
    """
    source_row_id = 'T-L016'
    status = 'accepted ledger obligation; detailed cells and later amendments linked, not silently rewritten'
    verification = 'not asserted by row presence'
    cites = Cites[CausalContract, CausalCells, OperatorDecisions, SchedulerPhaseTwo, ZipAcceptance]

class CausalTL017(Requirement):
    """
    | T-L017 | P3-042 | 6 | Elementwise expansion Box[Args]... with empty, one-element and many-element packs |
    """
    source_row_id = 'T-L017'
    status = 'accepted ledger obligation; detailed cells and later amendments linked, not silently rewritten'
    verification = 'not asserted by row presence'
    cites = Cites[CausalContract, CausalCells, OperatorDecisions, SchedulerPhaseTwo, ZipAcceptance]

class CausalTL018(Requirement):
    """
    | T-L018 | P3-043 | 6 | Zipped expansion Pair[Ks, Vs]... with empty, one-element and many-element packs |
    """
    source_row_id = 'T-L018'
    status = 'accepted ledger obligation; detailed cells and later amendments linked, not silently rewritten'
    verification = 'not asserted by row presence'
    cites = Cites[CausalContract, CausalCells, OperatorDecisions, SchedulerPhaseTwo, ZipAcceptance]

class CausalTL019(Requirement):
    """
    | T-L019 | P3-044 | 6 | Concatenation A..., Integer, B... of several expansions in one argument list |
    """
    source_row_id = 'T-L019'
    status = 'accepted ledger obligation; detailed cells and later amendments linked, not silently rewritten'
    verification = 'not asserted by row presence'
    cites = Cites[CausalContract, CausalCells, OperatorDecisions, SchedulerPhaseTwo, ZipAcceptance]

class CausalTL020(Requirement):
    """
    | T-L020 | P3-045 | 6 | A concrete pack length mismatch in a zip is a hard error |
    """
    source_row_id = 'T-L020'
    status = 'accepted ledger obligation; detailed cells and later amendments linked, not silently rewritten'
    verification = 'not asserted by row presence'
    cites = Cites[CausalContract, CausalCells, OperatorDecisions, SchedulerPhaseTwo, ZipAcceptance]

class CausalTL021(Requirement):
    """
    | T-L021 | P3-046 | 6 | A pending pack length keeps the expansion pending, then it is rechecked after binding |
    """
    source_row_id = 'T-L021'
    status = 'accepted ledger obligation; detailed cells and later amendments linked, not silently rewritten'
    verification = 'not asserted by row presence'
    cites = Cites[CausalContract, CausalCells, OperatorDecisions, SchedulerPhaseTwo, ZipAcceptance]

