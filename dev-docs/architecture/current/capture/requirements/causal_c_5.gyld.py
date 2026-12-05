"""requirements/causal_c: scoped records; follow typed links for supporting context."""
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

class CausalTC29(Requirement):
    """
    | T-C29 | `reference_uses.rs:891` | evaluator Unsupported versus token-dependent failure | to assign |
    """
    source_row_id = 'T-C29'
    status = 'accepted ledger obligation; detailed cells and later amendments linked, not silently rewritten'
    verification = 'not asserted by row presence'
    cites = Cites[CausalContract, CausalCells, OperatorDecisions, SchedulerPhaseTwo, ZipAcceptance]

class CausalTC30(Requirement):
    """
    | T-C30 | `value_uses.rs:357-358` | Dependent, or a token-dependent non-Unsupported failure, triggers validity checking | to assign |
    """
    source_row_id = 'T-C30'
    status = 'accepted ledger obligation; detailed cells and later amendments linked, not silently rewritten'
    verification = 'not asserted by row presence'
    cites = Cites[CausalContract, CausalCells, OperatorDecisions, SchedulerPhaseTwo, ZipAcceptance]

class CausalTC31(Requirement):
    """
    | T-C31 | `value_uses.rs:371-372` | Unsupported or an independent failure stays the result | to assign |
    """
    source_row_id = 'T-C31'
    status = 'accepted ledger obligation; detailed cells and later amendments linked, not silently rewritten'
    verification = 'not asserted by row presence'
    cites = Cites[CausalContract, CausalCells, OperatorDecisions, SchedulerPhaseTwo, ZipAcceptance]

class CausalTC32(Requirement):
    """
    | T-C32 | `value_uses.rs:378` | same-code check merges the validity proof | to assign |
    """
    source_row_id = 'T-C32'
    status = 'accepted ledger obligation; detailed cells and later amendments linked, not silently rewritten'
    verification = 'not asserted by row presence'
    cites = Cites[CausalContract, CausalCells, OperatorDecisions, SchedulerPhaseTwo, ZipAcceptance]

class CausalTC33(Requirement):
    """
    | T-C33 | `value_uses.rs:408` | evaluator Dependent defers a value use | to assign |
    """
    source_row_id = 'T-C33'
    status = 'accepted ledger obligation; detailed cells and later amendments linked, not silently rewritten'
    verification = 'not asserted by row presence'
    cites = Cites[CausalContract, CausalCells, OperatorDecisions, SchedulerPhaseTwo, ZipAcceptance]

