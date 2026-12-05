"""decisions/supersession: scoped records; follow typed links for supporting context."""
from garns_state_types import Ruling
from garns_state_relations import Cites
from garns_state_sources_OperatorDecisions import (
    OperatorDecisions,
)
from garns_state_sources_SchedulerPhaseTwo import (
    SchedulerPhaseTwo,
)
from garns_state_sources_TransportAcceptance import (
    TransportAcceptance,
)
from garns_state_sources_TransportAuthority import (
    TransportAuthority,
)

class Supersession(Ruling):
    """
    D-31/scheduler acceptance supersede old recursive-driver and permanent fallback descriptions. The single-format ruling supersedes v1 readers/producers/downgrades and parallel goldens in historical component/literal/implementation notes. Current snapshot observations supersede old progress counts only for the inspected properties. A document title or modification timestamp alone does not establish authority.
    """
    cites = Cites[OperatorDecisions, SchedulerPhaseTwo, TransportAuthority, TransportAcceptance]

