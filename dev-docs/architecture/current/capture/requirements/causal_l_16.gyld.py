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

class CausalTL106(Requirement):
    """
    | T-L106 | P3-205 | 6 | Unapplied family and its explicit empty application captured together keep distinct bindings, identity, admissible consuming formals |
    """
    source_row_id = 'T-L106'
    status = 'accepted ledger obligation; detailed cells and later amendments linked, not silently rewritten'
    verification = 'not asserted by row presence'
    cites = Cites[CausalContract, CausalCells, OperatorDecisions, SchedulerPhaseTwo, ZipAcceptance]

class CausalTL107(Requirement):
    """
    | T-L107 | P3-206 | 3 | Failing concrete nested application in explicit pack is hard despite outer fallback; dependent one pends, rechecks; barriers, budgets preserved |
    """
    source_row_id = 'T-L107'
    status = 'accepted ledger obligation; detailed cells and later amendments linked, not silently rewritten'
    verification = 'not asserted by row presence'
    cites = Cites[CausalContract, CausalCells, OperatorDecisions, SchedulerPhaseTwo, ZipAcceptance]

class CausalTL108(Requirement):
    """
    | T-L108 | P3-207 | 6 | Untyped versus already-typed empty list: no later candidate retroactively assigns a different canonical element identity |
    """
    source_row_id = 'T-L108'
    status = 'accepted ledger obligation; detailed cells and later amendments linked, not silently rewritten'
    verification = 'not asserted by row presence'
    cites = Cites[CausalContract, CausalCells, OperatorDecisions, SchedulerPhaseTwo, ZipAcceptance]

class CausalTL109(Requirement):
    """
    | T-L109 | P3-208 | 6 | Defaults: all three FixedPrefix applications plus the wrong-kind second actual |
    """
    source_row_id = 'T-L109'
    status = 'accepted ledger obligation; detailed cells and later amendments linked, not silently rewritten'
    verification = 'not asserted by row presence'
    cites = Cites[CausalContract, CausalCells, OperatorDecisions, SchedulerPhaseTwo, ZipAcceptance]

class CausalTL110(Requirement):
    """
    | T-L110 | P3-210 | 3 | Same Text element: pattern rejection versus selected-body forwarding rejection outcomes; unsupported intent admission hard, never base scalar |
    """
    source_row_id = 'T-L110'
    status = 'accepted ledger obligation; detailed cells and later amendments linked, not silently rewritten'
    verification = 'not asserted by row presence'
    cites = Cites[CausalContract, CausalCells, OperatorDecisions, SchedulerPhaseTwo, ZipAcceptance]

class CausalTL111(Requirement):
    """
    | T-L111 | P3-211 | 6 | Audit the complete scalar-versus-captured admission matrix across every admission check. |
    """
    source_row_id = 'T-L111'
    status = 'accepted ledger obligation; detailed cells and later amendments linked, not silently rewritten'
    verification = 'not asserted by row presence'
    cites = Cites[CausalContract, CausalCells, OperatorDecisions, SchedulerPhaseTwo, ZipAcceptance]

class CausalTL112(Requirement):
    """
    | T-L112 | P3-212 | 6 | H1 kind-mismatch diagnostic names the actual family, suggests its empty application, notes the capture site. |
    """
    source_row_id = 'T-L112'
    status = 'accepted ledger obligation; detailed cells and later amendments linked, not silently rewritten'
    verification = 'not asserted by row presence'
    cites = Cites[CausalContract, CausalCells, OperatorDecisions, SchedulerPhaseTwo, ZipAcceptance]

