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

class CausalTL127(Requirement):
    """
    | T-L127 | P3-230 | 3 | Pending use-pack recipes for causal expansions, family completion, indices and builtins (Phase 3 seam). |
    """
    source_row_id = 'T-L127'
    status = 'accepted ledger obligation; detailed cells and later amendments linked, not silently rewritten'
    verification = 'not asserted by row presence'
    cites = Cites[CausalContract, CausalCells, OperatorDecisions, SchedulerPhaseTwo, ZipAcceptance]

class CausalTL128(Requirement):
    """
    | T-L128 | P3-232 | 6 | Type and constraint admission coverage for consumed elements, including intent rules and E_CONSTRAINT. |
    """
    source_row_id = 'T-L128'
    status = 'accepted ledger obligation; detailed cells and later amendments linked, not silently rewritten'
    verification = 'not asserted by row presence'
    cites = Cites[CausalContract, CausalCells, OperatorDecisions, SchedulerPhaseTwo, ZipAcceptance]

class CausalTL129(Requirement):
    """
    | T-L129 | P3-234 | 6 | D8 fail-closed: an unsupported receiving constraint gives a positioned hard E_CONSTANT_UNSUPPORTED. |
    """
    source_row_id = 'T-L129'
    status = 'accepted ledger obligation; detailed cells and later amendments linked, not silently rewritten'
    verification = 'not asserted by row presence'
    cites = Cites[CausalContract, CausalCells, OperatorDecisions, SchedulerPhaseTwo, ZipAcceptance]

class CausalTL130(Requirement):
    """
    | T-L130 | P3-238 | 6 | Replay emits the reference's dependent identity for 23 open dependent member results. |
    """
    source_row_id = 'T-L130'
    status = 'accepted ledger obligation; detailed cells and later amendments linked, not silently rewritten'
    verification = 'not asserted by row presence'
    cites = Cites[CausalContract, CausalCells, OperatorDecisions, SchedulerPhaseTwo, ZipAcceptance]

class CausalTL131(Requirement):
    """
    | T-L131 | P3-239 | 6 | Query 6431: identity projection emits only the selected body's identity bindings. |
    """
    source_row_id = 'T-L131'
    status = 'accepted ledger obligation; detailed cells and later amendments linked, not silently rewritten'
    verification = 'not asserted by row presence'
    cites = Cites[CausalContract, CausalCells, OperatorDecisions, SchedulerPhaseTwo, ZipAcceptance]

class CausalTL132(Requirement):
    """
    | T-L132 | P3-240 | 6 | Triage the 35 separately retained setup-diagnostic programs against the reference. |
    """
    source_row_id = 'T-L132'
    status = 'accepted ledger obligation; detailed cells and later amendments linked, not silently rewritten'
    verification = 'not asserted by row presence'
    cites = Cites[CausalContract, CausalCells, OperatorDecisions, SchedulerPhaseTwo, ZipAcceptance]

class CausalTL133(Requirement):
    """
    | T-L133 | P3-242 | 3 | Selection record carries guard decisions for guarded candidates (Phase 3 seam). |
    """
    source_row_id = 'T-L133'
    status = 'accepted ledger obligation; detailed cells and later amendments linked, not silently rewritten'
    verification = 'not asserted by row presence'
    cites = Cites[CausalContract, CausalCells, OperatorDecisions, SchedulerPhaseTwo, ZipAcceptance]

