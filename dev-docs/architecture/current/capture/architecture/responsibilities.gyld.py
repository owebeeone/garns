"""architecture/responsibilities: scoped records; follow typed links for supporting context."""
from garns_state_types import Contract
from garns_state_relations import Cites
from garns_state_sources_ArchitectureComparison import (
    ArchitectureComparison,
)
from garns_state_sources_ArchitectureReview import (
    ArchitectureReview,
)
from garns_state_sources_CausalContract import (
    CausalContract,
)
from garns_state_sources_CstContract import (
    CstContract,
)
from garns_state_sources_FrontEndStructure import (
    FrontEndStructure,
)
from garns_state_sources_PhaseThree import (
    PhaseThree,
)
from garns_state_sources_SchedulerPhaseTwo import (
    SchedulerPhaseTwo,
)
from garns_state_sources_TransportContract import (
    TransportContract,
)

class SyntaxAndLinking(Contract):
    """
    Canonical grammar and immutable positioned CST feed declaration collection, lexical scopes and import/export linking. Capture does not alter parser behaviour.
    """
    cites = Cites[CstContract, FrontEndStructure]

class SchedulerAuthority(Contract):
    """
    Shared scheduler owns dependency execution, memoisation, cycle/limit handling and source semantic operations. Keys include meaning-changing bindings; caller evidence/diagnostic permissions stay outside shared producer identity.
    """
    cites = Cites[SchedulerPhaseTwo, CausalContract]

class CheckerAuthority(Contract):
    """
    Native checking drives the same Session and retains typed facts for expressions, fields, types, resources, queries, requirements and target attachments. Selection-context preconditions matter.
    """
    cites = Cites[ArchitectureReview, ArchitectureComparison]

class PublisherAuthority(Contract):
    """
    Publication consumes native facts and retained observers into owned arenas and metadata. It must not infer semantics, rebind arguments or run a parallel checker. Required closure/demand policy must be explicit.
    """
    cites = Cites[TransportContract, ArchitectureComparison]

class ImporterAuthority(Contract):
    """
    Importer checks discriminators, categories, links, ownership, namespace closure, cycles and coverage claims across unused as well as reachable records, without resolution or evaluation.
    """
    cites = Cites[TransportContract, ArchitectureReview]

class ConsumerAuthority(Contract):
    """
    PyO3 and Python graph/report interfaces project the Rust product and preserve existing public call shapes. Production switch requires rebuilt-extension acceptance, not prepared adapters alone.
    """
    cites = Cites[PhaseThree, ArchitectureReview]

