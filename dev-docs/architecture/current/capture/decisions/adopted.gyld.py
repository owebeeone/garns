"""decisions/adopted: scoped records; follow typed links for supporting context."""
from garns_state_types import Decision
from garns_state_relations import Cites
from garns_state_sources_ExactNumbers import (
    ExactNumbers,
)
from garns_state_sources_OperatorDecisions import (
    OperatorDecisions,
)
from garns_state_sources_SchedulerPhaseTwo import (
    SchedulerPhaseTwo,
)
from garns_state_sources_TautReleaseSwitch import (
    TautReleaseSwitch,
)
from garns_state_sources_TransportAcceptance import (
    TransportAcceptance,
)
from garns_state_sources_TransportAuthority import (
    TransportAuthority,
)
from garns_state_sources_ZipAcceptance import (
    ZipAcceptance,
)

class SingleSchedulerDecision(Decision):
    """
    Adopt one Rust production resolver driven by the shared scheduler; legacy routes are migration debt, Python semantics only an oracle/orchestration after final cutover.
    """
    status = 'accepted operator D-31'
    cites = Cites[OperatorDecisions, SchedulerPhaseTwo]

class GraphContractDecision(Decision):
    """
    Rust owns the graph while preserving existing public graph contracts and explicit generic dependencies; port remaining semantics by area after the scheduler foundation.
    """
    status = 'accepted operator D-32(a), D-33(a)'
    cites = Cites[OperatorDecisions]

class SingleGraphFormatDecision(Decision):
    """
    Support one current format and migrate the 22 goldens. No dual-reader or migration adapter is required.
    """
    status = 'accepted later operator amendment'
    cites = Cites[TransportAuthority, TransportAcceptance]

class ReleasedTautDecision(Decision):
    """
    Use installed taut-proto 0.11.1 for development generation; source checkout detached, ordinary builds consume generated files.
    """
    status = 'operator-directed switch, recorded verified'
    cites = Cites[TautReleaseSwitch]

class ExactJsonFeatureDecision(Decision):
    """
    Enable only the existing serde_json arbitrary_precision feature; no crate/version change and no expanded graph scalar category.
    """
    status = 'explicit operator exception'
    cites = Cites[ExactNumbers]

class PhaseTwoClosedDecision(Decision):
    """
    Accept scheduler migration after separately authorised zip repair at 23c5bc19; scope and incremental verification remain bounded.
    """
    status = 'accepted historical checkpoint, not current whole-tree acceptance'
    cites = Cites[SchedulerPhaseTwo, ZipAcceptance]

class TransportDesignClosedDecision(Decision):
    """
    Accept consolidated transport design at GARNS e6415e8 and root 4aa776bf; release implementation authority after GO without claiming source acceptance.
    """
    status = 'accepted design only'
    cites = Cites[TransportAcceptance, TransportAuthority]

