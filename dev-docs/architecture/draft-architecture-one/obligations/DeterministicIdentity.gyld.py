"""Source-qualified obligation, not a new implementation approval."""
from draft_concepts import Obligation, InProposal, Cites
from draft_proposal import DraftArchitectureOne
from draft_sources import QualitySource
class DeterministicIdentity(Obligation):
    'Separate semantic and occurrence identity; portable IDs/order exclude allocation history and coordinates; nominal identity follows language.'
    provenance_detail = 'QualityR5 plus captured identity requirements; deterministic sorting may be O(n log n).'
    status = 'applicable source obligation or explicit draft interpretation; no satisfaction asserted'
    inproposal = InProposal[DraftArchitectureOne]
    cites = Cites[QualitySource]
