"""Source-qualified obligation, not a new implementation approval."""
from draft_concepts import Obligation, InProposal, Cites
from draft_proposal import DraftArchitectureOne
from draft_sources import MeaningSource
class FrozenSharing(Obligation):
    'Collect through exclusive ownership; publish one immutable product; shared references/handles never imply declaration copies.'
    provenance_detail = 'Draft interpretation of owner-requested construct/freeze/share; read caches must not alter semantic state.'
    status = 'applicable source obligation or explicit draft interpretation; no satisfaction asserted'
    inproposal = InProposal[DraftArchitectureOne]
    cites = Cites[MeaningSource]
