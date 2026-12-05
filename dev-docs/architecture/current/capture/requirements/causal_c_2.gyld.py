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

class CausalTC08(Requirement):
    """
    | T-C08 | `admission.rs:192` | E_CONSTRAINT is a soft structural non-match | P3-013 |
    """
    source_row_id = 'T-C08'
    status = 'accepted ledger obligation; detailed cells and later amendments linked, not silently rewritten'
    verification = 'not asserted by row presence'
    cites = Cites[CausalContract, CausalCells, OperatorDecisions, SchedulerPhaseTwo, ZipAcceptance]

class CausalTC09(Requirement):
    """
    | T-C09 | `reference_uses.rs:558-565` | 5 always-hard codes take closed evidence | P3-013 |
    """
    source_row_id = 'T-C09'
    status = 'accepted ledger obligation; detailed cells and later amendments linked, not silently rewritten'
    verification = 'not asserted by row presence'
    cites = Cites[CausalContract, CausalCells, OperatorDecisions, SchedulerPhaseTwo, ZipAcceptance]

class CausalTC10(Requirement):
    """
    | T-C10 | `source_binding.rs:251-257` | code selects kind, type or value evidence for a binding failure | P3-013 |
    """
    source_row_id = 'T-C10'
    status = 'accepted ledger obligation; detailed cells and later amendments linked, not silently rewritten'
    verification = 'not asserted by row presence'
    cites = Cites[CausalContract, CausalCells, OperatorDecisions, SchedulerPhaseTwo, ZipAcceptance]

class CausalTC11(Requirement):
    """
    | T-C11 | `source_binding.rs:532-541` | code selects kind, type or value evidence for an admission failure | P3-013 |
    """
    source_row_id = 'T-C11'
    status = 'accepted ledger obligation; detailed cells and later amendments linked, not silently rewritten'
    verification = 'not asserted by row presence'
    cites = Cites[CausalContract, CausalCells, OperatorDecisions, SchedulerPhaseTwo, ZipAcceptance]

class CausalTC12(Requirement):
    """
    | T-C12 | `index_uses.rs:107-118` | code selects index-type, receiver-type or shape evidence | P3-013 |
    """
    source_row_id = 'T-C12'
    status = 'accepted ledger obligation; detailed cells and later amendments linked, not silently rewritten'
    verification = 'not asserted by row presence'
    cites = Cites[CausalContract, CausalCells, OperatorDecisions, SchedulerPhaseTwo, ZipAcceptance]

class CausalTC13(Requirement):
    """
    | T-C13 | `pack_builtin_uses.rs:90-91` | E_ARITY selects shape evidence | P3-013 |
    """
    source_row_id = 'T-C13'
    status = 'accepted ledger obligation; detailed cells and later amendments linked, not silently rewritten'
    verification = 'not asserted by row presence'
    cites = Cites[CausalContract, CausalCells, OperatorDecisions, SchedulerPhaseTwo, ZipAcceptance]

class CausalTC14(Requirement):
    """
    | T-C14 | `source_binding.rs:418-423` | E_ARITY selects length evidence | P3-013 |
    """
    source_row_id = 'T-C14'
    status = 'accepted ledger obligation; detailed cells and later amendments linked, not silently rewritten'
    verification = 'not asserted by row presence'
    cites = Cites[CausalContract, CausalCells, OperatorDecisions, SchedulerPhaseTwo, ZipAcceptance]

