"""retrospective/lessons: scoped records; follow typed links for supporting context."""
from garns_state_types import RetrospectiveRequirement
from garns_state_relations import Cites
from garns_state_sources_ArchitectureReview import (
    ArchitectureReview,
)
from garns_state_sources_CapturePractice import (
    CapturePractice,
)
from garns_state_sources_GreenfieldProposal import (
    GreenfieldProposal,
)
from garns_state_sources_PhaseThree import (
    PhaseThree,
)

class GoldenDefinitionLesson(RetrospectiveRequirement):
    """
    The earlier golden format existed but the required semantic product and assertions were insufficiently established. The owner identified this as enough to pause and define the deliverable, without predicting every later defect. This is a retrospective discovery, not a claim it was explicit from the start.
    """
    status = 'source-attributed retrospective lesson; do not backdate discovery or infer new implementation authority'
    cites = Cites[CapturePractice, ArchitectureReview]

class IntegrationLesson(RetrospectiveRequirement):
    """
    Consumer graph production was treated as final wiring although large semantic/provenance/publication obligations remained. Capture missing work packages and definition readiness rather than infer completion from phase names.
    """
    status = 'source-attributed retrospective lesson; do not backdate discovery or infer new implementation authority'
    cites = Cites[PhaseThree, GreenfieldProposal, ArchitectureReview]

class EvidenceScopeLesson(RetrospectiveRequirement):
    """
    Scheduler component and growth passes do not prove graph component or publisher growth gates. Preserve suite name, snapshot and scope; a test count alone is not readiness.
    """
    status = 'source-attributed retrospective lesson; do not backdate discovery or infer new implementation authority'
    cites = Cites[ArchitectureReview]

class ParallelismLesson(RetrospectiveRequirement):
    """
    The owner requested preserving completed work and consolidating later implementation review. Shared unsettled representation decisions must not be independently invented by parallel workers. File boundaries should minimise concentrated edits and keep new authored files at most 150 lines.
    """
    status = 'source-attributed retrospective lesson; do not backdate discovery or infer new implementation authority'
    cites = Cites[PhaseThree, CapturePractice]

