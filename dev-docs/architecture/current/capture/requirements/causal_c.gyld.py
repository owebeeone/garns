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

class CausalTC01(Requirement):
    """
    | T-C01 | `uses.rs:676-695` | rejection-permission code set, 17 codes (Substitution::can_reject) | P3-013 |
    """
    source_row_id = 'T-C01'
    status = 'accepted ledger obligation; detailed cells and later amendments linked, not silently rewritten'
    verification = 'not asserted by row presence'
    cites = Cites[CausalContract, CausalCells, OperatorDecisions, SchedulerPhaseTwo, ZipAcceptance]

class CausalTC02(Requirement):
    """
    | T-C02 | `guard_uses.rs:111-130` | copy of the 17-code set (is_primary_guard_failure) | P3-013 |
    """
    source_row_id = 'T-C02'
    status = 'accepted ledger obligation; detailed cells and later amendments linked, not silently rewritten'
    verification = 'not asserted by row presence'
    cites = Cites[CausalContract, CausalCells, OperatorDecisions, SchedulerPhaseTwo, ZipAcceptance]

class CausalTC03(Requirement):
    """
    | T-C03 | `guard_uses.rs:103` | call-site E_TEMPLATE_REQUIREMENT counts as a primary guard failure | P3-013 |
    """
    source_row_id = 'T-C03'
    status = 'accepted ledger obligation; detailed cells and later amendments linked, not silently rewritten'
    verification = 'not asserted by row presence'
    cites = Cites[CausalContract, CausalCells, OperatorDecisions, SchedulerPhaseTwo, ZipAcceptance]

class CausalTC04(Requirement):
    """
    | T-C04 | `specializations.rs:791-800` | 5 admission codes reject a captured candidate; a default's failure stays hard | P3-013 |
    """
    source_row_id = 'T-C04'
    status = 'accepted ledger obligation; detailed cells and later amendments linked, not silently rewritten'
    verification = 'not asserted by row presence'
    cites = Cites[CausalContract, CausalCells, OperatorDecisions, SchedulerPhaseTwo, ZipAcceptance]

class CausalTC05(Requirement):
    """
    | T-C05 | `matching.rs:203` | E_FAMILY_SIGNATURE is a deduction non-match | P3-013 |
    """
    source_row_id = 'T-C05'
    status = 'accepted ledger obligation; detailed cells and later amendments linked, not silently rewritten'
    verification = 'not asserted by row presence'
    cites = Cites[CausalContract, CausalCells, OperatorDecisions, SchedulerPhaseTwo, ZipAcceptance]

class CausalTC06(Requirement):
    """
    | T-C06 | `capture_patterns.rs:93` | E_FAMILY_SIGNATURE is a capture-proof non-match (type facet) | P3-013 |
    """
    source_row_id = 'T-C06'
    status = 'accepted ledger obligation; detailed cells and later amendments linked, not silently rewritten'
    verification = 'not asserted by row presence'
    cites = Cites[CausalContract, CausalCells, OperatorDecisions, SchedulerPhaseTwo, ZipAcceptance]

class CausalTC07(Requirement):
    """
    | T-C07 | `admission.rs:181` | E_MEMBER is a soft structural non-match | P3-013 |
    """
    source_row_id = 'T-C07'
    status = 'accepted ledger obligation; detailed cells and later amendments linked, not silently rewritten'
    verification = 'not asserted by row presence'
    cites = Cites[CausalContract, CausalCells, OperatorDecisions, SchedulerPhaseTwo, ZipAcceptance]

