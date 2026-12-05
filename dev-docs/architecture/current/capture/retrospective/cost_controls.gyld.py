"""Recent process directions, not a newly installed policy or implementation gate."""
from garns_state_types import RetrospectiveRequirement, Claim
from garns_state_relations import Cites
from garns_state_sources_PhaseThree import PhaseThree
from garns_state_sources_GreenfieldProposal import GreenfieldProposal
from garns_state_sources_CaptureReviewDirection import CaptureReviewDirection

class ReclassifyMajorWork(RetrospectiveRequirement):
    """The owner identifies failure to recognise a major work package as the primary planning failure, not merely a missing individual test."""
    consequence = 'expose newly discovered architecture/product work before describing it as final integration'
    status = 'owner-endorsed discussion principle; no new source changes authorised'
    cites = Cites[CaptureReviewDirection, GreenfieldProposal]

class BoundChurnAndParallelism(RetrospectiveRequirement):
    """Preserve architectural knowledge and stable contracts; avoid repeated whole-codebase digestion and independent redesign by parallel workers."""
    consequence = 'reassess parallelism after in-flight work; justify substantial replacement and measure capability gained'
    status = 'owner-endorsed discussion principle; no model reassignment or new agent dispatch by capture'
    cites = Cites[CaptureReviewDirection, PhaseThree]

class ModelDisclosure(RetrospectiveRequirement):
    """Report model assignments before future dispatch and consolidate implementation review rather than review every completed piece."""
    status = 'recorded owner direction; no reviewers launched here'
    cites = Cites[PhaseThree]

class QuotaAttributionLimit(Claim):
    """Agent elapsed runtime, test durations and changed-line counts do not establish charged quota by agent, test or redesign."""
    evidence_status = 'no authoritative per-agent billing breakdown captured; no numerical cost allocation asserted'
    consequence = 'do not infer continuous inference time from a long-lived agent or fabricate savings estimates'
    cites = Cites[CaptureReviewDirection]
