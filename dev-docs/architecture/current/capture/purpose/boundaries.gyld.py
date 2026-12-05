"""purpose/boundaries: scoped records; follow typed links for supporting context."""
from garns_state_types import Boundary, Claim
from garns_state_relations import Cites
from garns_state_sources_ArchitectureReview import (
    ArchitectureReview,
)
from garns_state_sources_CausalContract import (
    CausalContract,
)
from garns_state_sources_ExactNumbers import (
    ExactNumbers,
)
from garns_state_sources_PhaseThree import (
    PhaseThree,
)
from garns_state_sources_ResolverPlan import (
    ResolverPlan,
)
from garns_state_sources_TautReleaseSwitch import (
    TautReleaseSwitch,
)
from garns_state_sources_TransportContract import (
    TransportContract,
)
from garns_state_sources_VariadicRules import (
    VariadicRules,
)

class CaptureBoundary(Boundary):
    """
    Author a source-qualified account of current GARNS under the agreed categories, using small linked files. Preserve prior capture and all existing source/reviews. No fixes, production switch, release, dependency change, MCP server or new review agents are authorised by capture.
    """
    file_max_lines = 150
    scope_basis = 'owner instructions in this conversation'

class ProductionBoundary(Boundary):
    """
    Phase-three implementation boundary covers GARNS native semantic producers, reports, graph/schema/import/views, PyO3, consumer adapters and synthetic tests. Grammar/parser semantics, upstream Taut and downstream private schemas remain reference-only. Separate manifest exceptions are the released compiler selection and existing arbitrary_precision feature.
    """
    cites = Cites[PhaseThree, TautReleaseSwitch, ExactNumbers]

class CoverageDeclaration(Claim):
    """
    This captures the current resolver/application transition across all agreed categories, retaining full R1-R8 and D/H rule passages, causal ledger identifiers, graph coverage/probes, review findings, decisions and evidence qualifications. Source files remain authoritative for unexpanded language details. It is not a fresh whole-language correctness audit or a claim that every historic requirement has been independently re-adjudicated.
    """
    coverage = 'explicit principal-source extraction plus linked controlling references'
    completion = 'capture completeness is bounded by this declared corpus; unknowns remain explicit'
    cites = Cites[ResolverPlan, VariadicRules, CausalContract, TransportContract, ArchitectureReview]

