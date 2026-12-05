"""Assembly only: no duplicated domain information."""
from gyld import Component, use
from garns_state_sources_ArchitectureComparison import (
    ArchitectureComparison,
)
from garns_state_sources_ArchitectureReview import (
    ArchitectureReview,
)
from garns_state_sources_CausalCells import (
    CausalCells,
)
from garns_state_sources_CausalContract import (
    CausalContract,
)
from garns_state_sources_EnumHintFinding import (
    EnumHintFinding,
)
from garns_state_sources_ExactNumbers import (
    ExactNumbers,
)
from garns_state_sources_GreenfieldProposal import (
    GreenfieldProposal,
)
from garns_state_sources_OperatorDecisions import (
    OperatorDecisions,
)
from garns_state_sources_PhaseThree import (
    PhaseThree,
)
from garns_state_sources_ProductReadme import (
    ProductReadme,
)
from garns_state_sources_ResolverPlan import (
    ResolverPlan,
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
from garns_state_sources_TransportContract import (
    TransportContract,
)
from garns_state_sources_VariadicRules import (
    VariadicRules,
)
from garns_state_sources_ZipAcceptance import (
    ZipAcceptance,
)

class StateIndex1(Component):
    """Flat root slots; record ownership is not code/deployment ownership."""
    phasethree = use(PhaseThree)
    resolverplan = use(ResolverPlan)
    variadicrules = use(VariadicRules)
    causalcontract = use(CausalContract)
    causalcells = use(CausalCells)
    operatordecisions = use(OperatorDecisions)
    schedulerphasetwo = use(SchedulerPhaseTwo)
    zipacceptance = use(ZipAcceptance)
    transportcontract = use(TransportContract)
    transportauthority = use(TransportAuthority)
    transportacceptance = use(TransportAcceptance)
    architecturereview = use(ArchitectureReview)
    architecturecomparison = use(ArchitectureComparison)
    greenfieldproposal = use(GreenfieldProposal)
    tautreleaseswitch = use(TautReleaseSwitch)
    exactnumbers = use(ExactNumbers)
    enumhintfinding = use(EnumHintFinding)
    productreadme = use(ProductReadme)
