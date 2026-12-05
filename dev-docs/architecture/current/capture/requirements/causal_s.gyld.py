"""requirements/causal_s: scoped records; follow typed links for supporting context."""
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

class CausalTS01(Requirement):
    """
    | T-S01 | `capture_uses.rs:36` | multiple selected candidates need selection-use recipes | to assign |
    """
    source_row_id = 'T-S01'
    status = 'accepted ledger obligation; detailed cells and later amendments linked, not silently rewritten'
    verification = 'not asserted by row presence'
    cites = Cites[CausalContract, CausalCells, OperatorDecisions, SchedulerPhaseTwo, ZipAcceptance]

class CausalTS02(Requirement):
    """
    | T-S02 | `capture_uses.rs:87` | selected admission decisions need complete use recipes | to assign |
    """
    source_row_id = 'T-S02'
    status = 'accepted ledger obligation; detailed cells and later amendments linked, not silently rewritten'
    verification = 'not asserted by row presence'
    cites = Cites[CausalContract, CausalCells, OperatorDecisions, SchedulerPhaseTwo, ZipAcceptance]

class CausalTS03(Requirement):
    """
    | T-S03 | `capture_uses.rs:172` | failed selected admission needs complete use recipes | to assign |
    """
    source_row_id = 'T-S03'
    status = 'accepted ledger obligation; detailed cells and later amendments linked, not silently rewritten'
    verification = 'not asserted by row presence'
    cites = Cites[CausalContract, CausalCells, OperatorDecisions, SchedulerPhaseTwo, ZipAcceptance]

class CausalTS04(Requirement):
    """
    | T-S04 | `capture_uses.rs:211` | selected structural constraints need admission-use recipes | to assign |
    """
    source_row_id = 'T-S04'
    status = 'accepted ledger obligation; detailed cells and later amendments linked, not silently rewritten'
    verification = 'not asserted by row presence'
    cites = Cites[CausalContract, CausalCells, OperatorDecisions, SchedulerPhaseTwo, ZipAcceptance]

class CausalTS05(Requirement):
    """
    | T-S05 | `capture_uses.rs:276` | selected successful support guards need exact interface proofs | to assign |
    """
    source_row_id = 'T-S05'
    status = 'accepted ledger obligation; detailed cells and later amendments linked, not silently rewritten'
    verification = 'not asserted by row presence'
    cites = Cites[CausalContract, CausalCells, OperatorDecisions, SchedulerPhaseTwo, ZipAcceptance]

class CausalTS06(Requirement):
    """
    | T-S06 | `capture_uses.rs:302` | pending selected conditions need symbolic use selection | to assign |
    """
    source_row_id = 'T-S06'
    status = 'accepted ledger obligation; detailed cells and later amendments linked, not silently rewritten'
    verification = 'not asserted by row presence'
    cites = Cites[CausalContract, CausalCells, OperatorDecisions, SchedulerPhaseTwo, ZipAcceptance]

class CausalTS07(Requirement):
    """
    | T-S07 | `capture_uses.rs:316` | selected admission decisions need complete use recipes | to assign |
    """
    source_row_id = 'T-S07'
    status = 'accepted ledger obligation; detailed cells and later amendments linked, not silently rewritten'
    verification = 'not asserted by row presence'
    cites = Cites[CausalContract, CausalCells, OperatorDecisions, SchedulerPhaseTwo, ZipAcceptance]

