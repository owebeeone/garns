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

class CausalTL036(Requirement):
    """
    | T-L036 | P3-075 | 6 | Args...[I] and pack_element[I, Args...] return the same type, value, family and bound-module elements |
    """
    source_row_id = 'T-L036'
    status = 'accepted ledger obligation; detailed cells and later amendments linked, not silently rewritten'
    verification = 'not asserted by row presence'
    cites = Cites[CausalContract, CausalCells, OperatorDecisions, SchedulerPhaseTwo, ZipAcceptance]

class CausalTL037(Requirement):
    """
    | T-L037 | P3-076 | 6 | Cross-form tests compare result identity, diagnostics and pending state for every index case |
    """
    source_row_id = 'T-L037'
    status = 'accepted ledger obligation; detailed cells and later amendments linked, not silently rewritten'
    verification = 'not asserted by row presence'
    cites = Cites[CausalContract, CausalCells, OperatorDecisions, SchedulerPhaseTwo, ZipAcceptance]

class CausalTL038(Requirement):
    """
    | T-L038 | P3-077 | 6 | Box[Args]...[0] indexes the elementwise expansion |
    """
    source_row_id = 'T-L038'
    status = 'accepted ledger obligation; detailed cells and later amendments linked, not silently rewritten'
    verification = 'not asserted by row presence'
    cites = Cites[CausalContract, CausalCells, OperatorDecisions, SchedulerPhaseTwo, ZipAcceptance]

class CausalTL039(Requirement):
    """
    | T-L039 | P3-078 | 6 | Indexing a zipped multi-pack pattern |
    """
    source_row_id = 'T-L039'
    status = 'accepted ledger obligation; detailed cells and later amendments linked, not silently rewritten'
    verification = 'not asserted by row presence'
    cites = Cites[CausalContract, CausalCells, OperatorDecisions, SchedulerPhaseTwo, ZipAcceptance]

class CausalTL040(Requirement):
    """
    | T-L040 | P3-079 | 6 | Length mismatch is reported before indexing a zipped pattern |
    """
    source_row_id = 'T-L040'
    status = 'accepted ledger obligation; detailed cells and later amendments linked, not silently rewritten'
    verification = 'not asserted by row presence'
    cites = Cites[CausalContract, CausalCells, OperatorDecisions, SchedulerPhaseTwo, ZipAcceptance]

class CausalTL041(Requirement):
    """
    | T-L041 | P3-080 | 6 | pack_element[I, Integer, Rest...] over a concatenation |
    """
    source_row_id = 'T-L041'
    status = 'accepted ledger obligation; detailed cells and later amendments linked, not silently rewritten'
    verification = 'not asserted by row presence'
    cites = Cites[CausalContract, CausalCells, OperatorDecisions, SchedulerPhaseTwo, ZipAcceptance]

class CausalTL042(Requirement):
    """
    | T-L042 | P3-082 | 6 | Non-Integer and out-of-range index at an explicit site are hard E_PACK_INDEX |
    """
    source_row_id = 'T-L042'
    status = 'accepted ledger obligation; detailed cells and later amendments linked, not silently rewritten'
    verification = 'not asserted by row presence'
    cites = Cites[CausalContract, CausalCells, OperatorDecisions, SchedulerPhaseTwo, ZipAcceptance]

