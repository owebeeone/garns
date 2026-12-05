"""evidence/acceptance_limits: scoped records; follow typed links for supporting context."""
from garns_state_types import Evidence
from garns_state_relations import Cites
from garns_state_sources_ArchitectureReview import (
    ArchitectureReview,
)
from garns_state_sources_PhaseThree import (
    PhaseThree,
)
from garns_state_sources_SchedulerPhaseTwo import (
    SchedulerPhaseTwo,
)
from garns_state_sources_SchemaAcceptance import (
    SchemaAcceptance,
)
from garns_state_sources_ZipAcceptance import (
    ZipAcceptance,
)

from garns_state_relations import Assesses
from garns_state_checks_consumer import SchemaAcceptanceCheck

class PythonAcceptanceUnverified(Evidence):
    """
    The independent review ran no Python tests because its .venv had no extension. Other historical wheel results concern intermediate snapshots. No current-source production-schema acceptance pass is asserted.
    """
    result = 'unverified for captured combined tree'
    cites = Cites[ArchitectureReview, PhaseThree, SchemaAcceptance]
    assesses = Assesses[SchemaAcceptanceCheck]

class PhaseTwoEvidence(Evidence):
    """
    Phase-two closure is established by the accepted zip-follow-up verdict within its scope. Its broad representation run and final index-only tests are incremental evidence, not a single all-green final-source run; no fresh wheel was claimed for that repair.
    """
    result = 'accepted historical evidence, scoped'
    cites = Cites[ZipAcceptance, SchedulerPhaseTwo]

