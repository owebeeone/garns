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

class CausalTL092(Requirement):
    """
    | T-L092 | P3-180 | 6 | Forwarding nonempty and empty packs through alias-mediated applications |
    """
    source_row_id = 'T-L092'
    status = 'accepted ledger obligation; detailed cells and later amendments linked, not silently rewritten'
    verification = 'not asserted by row presence'
    cites = Cites[CausalContract, CausalCells, OperatorDecisions, SchedulerPhaseTwo, ZipAcceptance]

class CausalTL093(Requirement):
    """
    | T-L093 | P3-182 | 6 | Pairs odd-length and wrong-kind inputs have no viable specialization |
    """
    source_row_id = 'T-L093'
    status = 'accepted ledger obligation; detailed cells and later amendments linked, not silently rewritten'
    verification = 'not asserted by row presence'
    cites = Cites[CausalContract, CausalCells, OperatorDecisions, SchedulerPhaseTwo, ZipAcceptance]

class CausalTL094(Requirement):
    """
    | T-L094 | P3-183 | 6 | Alternative accepting patterns take inputs another Pairs pattern rejects |
    """
    source_row_id = 'T-L094'
    status = 'accepted ledger obligation; detailed cells and later amendments linked, not silently rewritten'
    verification = 'not asserted by row presence'
    cites = Cites[CausalContract, CausalCells, OperatorDecisions, SchedulerPhaseTwo, ZipAcceptance]

class CausalTL095(Requirement):
    """
    | T-L095 | P3-184 | 6 | Selected-body failure controls: errors inside a selected Pairs body are hard |
    """
    source_row_id = 'T-L095'
    status = 'accepted ledger obligation; detailed cells and later amendments linked, not silently rewritten'
    verification = 'not asserted by row presence'
    cites = Cites[CausalContract, CausalCells, OperatorDecisions, SchedulerPhaseTwo, ZipAcceptance]

class CausalTL096(Requirement):
    """
    | T-L096 | P3-187 | 6 | Repeated pack captures must bind equal sequences |
    """
    source_row_id = 'T-L096'
    status = 'accepted ledger obligation; detailed cells and later amendments linked, not silently rewritten'
    verification = 'not asserted by row presence'
    cites = Cites[CausalContract, CausalCells, OperatorDecisions, SchedulerPhaseTwo, ZipAcceptance]

class CausalTL097(Requirement):
    """
    | T-L097 | P3-188 | 6 | Overlapping patterns order by sequence subsumption; equivalent viable patterns are ambiguous |
    """
    source_row_id = 'T-L097'
    status = 'accepted ledger obligation; detailed cells and later amendments linked, not silently rewritten'
    verification = 'not asserted by row presence'
    cites = Cites[CausalContract, CausalCells, OperatorDecisions, SchedulerPhaseTwo, ZipAcceptance]

class CausalTL098(Requirement):
    """
    | T-L098 | P3-191 | 3 | Seam: ordering ranks only guard-filtered candidates, by pattern subsumption alone |
    """
    source_row_id = 'T-L098'
    status = 'accepted ledger obligation; detailed cells and later amendments linked, not silently rewritten'
    verification = 'not asserted by row presence'
    cites = Cites[CausalContract, CausalCells, OperatorDecisions, SchedulerPhaseTwo, ZipAcceptance]

