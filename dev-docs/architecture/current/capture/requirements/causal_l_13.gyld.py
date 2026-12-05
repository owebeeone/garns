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

class CausalTL085(Requirement):
    """
    | T-L085 | P3-164 | 3 | Errors in explicitly written arguments stay hard, never candidate rejection |
    """
    source_row_id = 'T-L085'
    status = 'accepted ledger obligation; detailed cells and later amendments linked, not silently rewritten'
    verification = 'not asserted by row presence'
    cites = Cites[CausalContract, CausalCells, OperatorDecisions, SchedulerPhaseTwo, ZipAcceptance]

class CausalTL086(Requirement):
    """
    | T-L086 | P3-165 | 3 | Only argument-dependent failures in immediate substitution reject a candidate |
    """
    source_row_id = 'T-L086'
    status = 'accepted ledger obligation; detailed cells and later amendments linked, not silently rewritten'
    verification = 'not asserted by row presence'
    cites = Cites[CausalContract, CausalCells, OperatorDecisions, SchedulerPhaseTwo, ZipAcceptance]

class CausalTL087(Requirement):
    """
    | T-L087 | P3-166 | 3 | Selected-body errors are a hard barrier; no fallback to the primary or another candidate |
    """
    source_row_id = 'T-L087'
    status = 'accepted ledger obligation; detailed cells and later amendments linked, not silently rewritten'
    verification = 'not asserted by row presence'
    cites = Cites[CausalContract, CausalCells, OperatorDecisions, SchedulerPhaseTwo, ZipAcceptance]

class CausalTL088(Requirement):
    """
    | T-L088 | P3-167 | 3 | Ambiguity, cycles and budget exhaustion inside candidate substitution stay hard, never mismatches |
    """
    source_row_id = 'T-L088'
    status = 'accepted ledger obligation; detailed cells and later amendments linked, not silently rewritten'
    verification = 'not asserted by row presence'
    cites = Cites[CausalContract, CausalCells, OperatorDecisions, SchedulerPhaseTwo, ZipAcceptance]

class CausalTL089(Requirement):
    """
    | T-L089 | P3-168 | 3 | Seam: the selection record keeps guard rejections before ranking and ranks by pattern only |
    """
    source_row_id = 'T-L089'
    status = 'accepted ledger obligation; detailed cells and later amendments linked, not silently rewritten'
    verification = 'not asserted by row presence'
    cites = Cites[CausalContract, CausalCells, OperatorDecisions, SchedulerPhaseTwo, ZipAcceptance]

class CausalTL090(Requirement):
    """
    | T-L090 | P3-175 | 6 | Typed unpacking: type, Integer, Boolean, Text and module patterns each consume only their kind |
    """
    source_row_id = 'T-L090'
    status = 'accepted ledger obligation; detailed cells and later amendments linked, not silently rewritten'
    verification = 'not asserted by row presence'
    cites = Cites[CausalContract, CausalCells, OperatorDecisions, SchedulerPhaseTwo, ZipAcceptance]

class CausalTL091(Requirement):
    """
    | T-L091 | P3-178 | 6 | Dependent value elements stay pending, then become concrete values when bound |
    """
    source_row_id = 'T-L091'
    status = 'accepted ledger obligation; detailed cells and later amendments linked, not silently rewritten'
    verification = 'not asserted by row presence'
    cites = Cites[CausalContract, CausalCells, OperatorDecisions, SchedulerPhaseTwo, ZipAcceptance]

