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

class CausalTC22(Requirement):
    """
    | T-C22 | `source_binding.rs:278` | E_CONSTANT_INVALID_VALUE is rewritten to E_PACK_ELEMENT_UNTYPED (same site as the message match) | P3-013 |
    """
    source_row_id = 'T-C22'
    status = 'accepted ledger obligation; detailed cells and later amendments linked, not silently rewritten'
    verification = 'not asserted by row presence'
    cites = Cites[CausalContract, CausalCells, OperatorDecisions, SchedulerPhaseTwo, ZipAcceptance]

class CausalTC23(Requirement):
    """
    | T-C23 | `guard_proofs.rs:156` | a cached guard failure must match the diagnostic's code and source | to assign |
    """
    source_row_id = 'T-C23'
    status = 'accepted ledger obligation; detailed cells and later amendments linked, not silently rewritten'
    verification = 'not asserted by row presence'
    cites = Cites[CausalContract, CausalCells, OperatorDecisions, SchedulerPhaseTwo, ZipAcceptance]

class CausalTC24(Requirement):
    """
    | T-C24 | `conditions.rs:128` | evaluator Dependent makes a condition pending | to assign |
    """
    source_row_id = 'T-C24'
    status = 'accepted ledger obligation; detailed cells and later amendments linked, not silently rewritten'
    verification = 'not asserted by row presence'
    cites = Cites[CausalContract, CausalCells, OperatorDecisions, SchedulerPhaseTwo, ZipAcceptance]

class CausalTC25(Requirement):
    """
    | T-C25 | `constants.rs:102` | evaluator Dependent defers a constant | to assign |
    """
    source_row_id = 'T-C25'
    status = 'accepted ledger obligation; detailed cells and later amendments linked, not silently rewritten'
    verification = 'not asserted by row presence'
    cites = Cites[CausalContract, CausalCells, OperatorDecisions, SchedulerPhaseTwo, ZipAcceptance]

class CausalTC26(Requirement):
    """
    | T-C26 | `guard_uses.rs:228` | evaluator Dependent makes a guard pending | to assign |
    """
    source_row_id = 'T-C26'
    status = 'accepted ledger obligation; detailed cells and later amendments linked, not silently rewritten'
    verification = 'not asserted by row presence'
    cites = Cites[CausalContract, CausalCells, OperatorDecisions, SchedulerPhaseTwo, ZipAcceptance]

class CausalTC27(Requirement):
    """
    | T-C27 | `reference_uses.rs:96` | E_CONSTANT_UNSUPPORTED maps to evaluator Unsupported | to assign |
    """
    source_row_id = 'T-C27'
    status = 'accepted ledger obligation; detailed cells and later amendments linked, not silently rewritten'
    verification = 'not asserted by row presence'
    cites = Cites[CausalContract, CausalCells, OperatorDecisions, SchedulerPhaseTwo, ZipAcceptance]

class CausalTC28(Requirement):
    """
    | T-C28 | `reference_uses.rs:883` | evaluator Dependent keeps the failure's proof | to assign |
    """
    source_row_id = 'T-C28'
    status = 'accepted ledger obligation; detailed cells and later amendments linked, not silently rewritten'
    verification = 'not asserted by row presence'
    cites = Cites[CausalContract, CausalCells, OperatorDecisions, SchedulerPhaseTwo, ZipAcceptance]

