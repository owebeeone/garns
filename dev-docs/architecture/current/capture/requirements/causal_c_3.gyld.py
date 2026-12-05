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

class CausalTC15(Requirement):
    """
    | T-C15 | `source_binding.rs:278-279` | message match 'empty list requires expected element type' | P3-013 |
    """
    source_row_id = 'T-C15'
    status = 'accepted ledger obligation; detailed cells and later amendments linked, not silently rewritten'
    verification = 'not asserted by row presence'
    cites = Cites[CausalContract, CausalCells, OperatorDecisions, SchedulerPhaseTwo, ZipAcceptance]

class CausalTC16(Requirement):
    """
    | T-C16 | `failed_uses.rs:31-32` | message match 'empty list requires expected element type' | P3-013 |
    """
    source_row_id = 'T-C16'
    status = 'accepted ledger obligation; detailed cells and later amendments linked, not silently rewritten'
    verification = 'not asserted by row presence'
    cites = Cites[CausalContract, CausalCells, OperatorDecisions, SchedulerPhaseTwo, ZipAcceptance]

class CausalTC17(Requirement):
    """
    | T-C17 | `failed_uses.rs:143-145` | message match 'empty list requires expected element type' | P3-013 |
    """
    source_row_id = 'T-C17'
    status = 'accepted ledger obligation; detailed cells and later amendments linked, not silently rewritten'
    verification = 'not asserted by row presence'
    cites = Cites[CausalContract, CausalCells, OperatorDecisions, SchedulerPhaseTwo, ZipAcceptance]

class CausalTC18(Requirement):
    """
    | T-C18 | `failed_uses.rs:161-163` | message match 'empty list requires expected element type' | P3-013 |
    """
    source_row_id = 'T-C18'
    status = 'accepted ledger obligation; detailed cells and later amendments linked, not silently rewritten'
    verification = 'not asserted by row presence'
    cites = Cites[CausalContract, CausalCells, OperatorDecisions, SchedulerPhaseTwo, ZipAcceptance]

class CausalTC19(Requirement):
    """
    | T-C19 | `specializations.rs:313-314` | message match defers a dependent empty list | P3-013 |
    """
    source_row_id = 'T-C19'
    status = 'accepted ledger obligation; detailed cells and later amendments linked, not silently rewritten'
    verification = 'not asserted by row presence'
    cites = Cites[CausalContract, CausalCells, OperatorDecisions, SchedulerPhaseTwo, ZipAcceptance]

class CausalTC20(Requirement):
    """
    | T-C20 | `resolve.rs:523-524` | message match defers a dependent empty list | P3-013 |
    """
    source_row_id = 'T-C20'
    status = 'accepted ledger obligation; detailed cells and later amendments linked, not silently rewritten'
    verification = 'not asserted by row presence'
    cites = Cites[CausalContract, CausalCells, OperatorDecisions, SchedulerPhaseTwo, ZipAcceptance]

class CausalTC21(Requirement):
    """
    | T-C21 | `specializations.rs:323` | E_ARGUMENT_KIND is rewritten to E_SPECIALIZATION_KIND | P3-013 |
    """
    source_row_id = 'T-C21'
    status = 'accepted ledger obligation; detailed cells and later amendments linked, not silently rewritten'
    verification = 'not asserted by row presence'
    cites = Cites[CausalContract, CausalCells, OperatorDecisions, SchedulerPhaseTwo, ZipAcceptance]

