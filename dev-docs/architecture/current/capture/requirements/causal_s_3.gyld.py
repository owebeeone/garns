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

class CausalTS15(Requirement):
    """
    | T-S15 | `reference_uses.rs:303` | expression probes need causal operand uses | to assign |
    """
    source_row_id = 'T-S15'
    status = 'accepted ledger obligation; detailed cells and later amendments linked, not silently rewritten'
    verification = 'not asserted by row presence'
    cites = Cites[CausalContract, CausalCells, OperatorDecisions, SchedulerPhaseTwo, ZipAcceptance]

class CausalTS16(Requirement):
    """
    | T-S16 | `reference_uses.rs:341` | runtime calls require semantic expression resolution | to assign |
    """
    source_row_id = 'T-S16'
    status = 'accepted ledger obligation; detailed cells and later amendments linked, not silently rewritten'
    verification = 'not asserted by row presence'
    cites = Cites[CausalContract, CausalCells, OperatorDecisions, SchedulerPhaseTwo, ZipAcceptance]

class CausalTS17(Requirement):
    """
    | T-S17 | `admission.rs:141` | constraint requires semantic admission (D8 fail-closed) | to assign |
    """
    source_row_id = 'T-S17'
    status = 'accepted ledger obligation; detailed cells and later amendments linked, not silently rewritten'
    verification = 'not asserted by row presence'
    cites = Cites[CausalContract, CausalCells, OperatorDecisions, SchedulerPhaseTwo, ZipAcceptance]

class CausalTS18(Requirement):
    """
    | T-S18 | `admission.rs:241` | structural member contract requires semantic admission (D8 fail-closed) | to assign |
    """
    source_row_id = 'T-S18'
    status = 'accepted ledger obligation; detailed cells and later amendments linked, not silently rewritten'
    verification = 'not asserted by row presence'
    cites = Cites[CausalContract, CausalCells, OperatorDecisions, SchedulerPhaseTwo, ZipAcceptance]

class CausalTS19(Requirement):
    """
    | T-S19 | `admission.rs:256` | member requirement needs the condition evaluator | to assign |
    """
    source_row_id = 'T-S19'
    status = 'accepted ledger obligation; detailed cells and later amendments linked, not silently rewritten'
    verification = 'not asserted by row presence'
    cites = Cites[CausalContract, CausalCells, OperatorDecisions, SchedulerPhaseTwo, ZipAcceptance]

class CausalTS20(Requirement):
    """
    | T-S20 | `binding.rs:215` | constraint requires semantic admission (D8 fail-closed) | to assign |
    """
    source_row_id = 'T-S20'
    status = 'accepted ledger obligation; detailed cells and later amendments linked, not silently rewritten'
    verification = 'not asserted by row presence'
    cites = Cites[CausalContract, CausalCells, OperatorDecisions, SchedulerPhaseTwo, ZipAcceptance]

class CausalTS21(Requirement):
    """
    | T-S21 | `capture_uses.rs:34-39` (`capture_recipe`), reached from `argument_uses.rs` `complete_application_use` | primary fallback among several candidates whose receiver or supplied arguments carry evidence: the Stage 2 containment fails closed until slice 1 records the rejection decisions (added at Checkpoint 1 at the request of both Stages 2-4 reviewers, Code P3-1 and State P3-1; D-12 approved 1 November 2026 in G6AU; one added row outside the frozen 186) | P3-011, P3-001 |
    """
    source_row_id = 'T-S21'
    status = 'accepted ledger obligation; detailed cells and later amendments linked, not silently rewritten'
    verification = 'not asserted by row presence'
    cites = Cites[CausalContract, CausalCells, OperatorDecisions, SchedulerPhaseTwo, ZipAcceptance]

