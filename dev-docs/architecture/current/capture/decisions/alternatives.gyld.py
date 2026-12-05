"""decisions/alternatives: scoped records; follow typed links for supporting context."""
from garns_state_types import Alternative
from garns_state_relations import Answers, Cites
from garns_state_decisions_open import (
    PendingRoots,
    ReceiptResults,
    SurfaceStatus,
    UseEncoding,
)
from garns_state_sources_ArchitectureComparison import (
    ArchitectureComparison,
)
from garns_state_sources_ArchitectureReview import (
    ArchitectureReview,
)
from garns_state_sources_GreenfieldProposal import (
    GreenfieldProposal,
)
from garns_state_sources_OperatorDecisions import (
    OperatorDecisions,
)
from garns_state_sources_TransportContract import (
    TransportContract,
)

class KeepOccurrenceDeclarations(Alternative):
    """
    Keep the accepted occurrence-declaration clones and their canonical-equivalence validation; finish the unimplemented producer.
    """
    selection = 'not selected by this capture'
    answers = Answers[UseEncoding]
    cites = Cites[TransportContract]

class AdoptUseRecords(Alternative):
    """
    Amend to explicit semantic-reference/use records with origin and child uses. Reviewer prefers this; no owner selection recorded.
    """
    selection = 'not selected by this capture'
    answers = Answers[UseEncoding]
    cites = Cites[ArchitectureComparison, GreenfieldProposal]

class ReturnReceipts(Alternative):
    """
    Return retained receipt handles with semantic operation results, extending the existing path without replacing the scheduler task model.
    """
    selection = 'not selected by this capture'
    answers = Answers[ReceiptResults]
    cites = Cites[ArchitectureComparison]

class RetainReceiptHooks(Alternative):
    """
    Retain current hook storage, addressing scans and acyclicity explicitly if selected; no claim that current retrieval meets complexity requirements.
    """
    selection = 'not selected by this capture'
    answers = Answers[ReceiptResults]
    cites = Cites[ArchitectureComparison]

class SurfaceMatchesUnderlying(Alternative):
    """
    Projection status equals underlying status; align producer/importer/test if established against the source contract. Reviewer recommends this.
    """
    selection = 'not selected by this capture'
    answers = Answers[SurfaceStatus]
    cites = Cites[ArchitectureReview]

class SurfaceEligiblePending(Alternative):
    """
    Projection pending reflects eligible dependencies only; explain and validate how import can check the recorded assertion without re-resolving.
    """
    selection = 'not selected by this capture'
    answers = Answers[SurfaceStatus]
    cites = Cites[ArchitectureReview]

class PublishPendingRecords(Alternative):
    """
    Implement required pending-root/generic-dependency records under D-32; preserve obligations and honest completion.
    """
    selection = 'not selected by this capture'
    answers = Answers[PendingRoots]
    cites = Cites[OperatorDecisions, ArchitectureReview]

class RequestPendingScopeChange(Alternative):
    """
    Ask the owner to narrow the requirement; this is a scope amendment, not a default repair option authorised by the review.
    """
    selection = 'not selected by this capture'
    answers = Answers[PendingRoots]
    cites = Cites[OperatorDecisions, ArchitectureReview]

