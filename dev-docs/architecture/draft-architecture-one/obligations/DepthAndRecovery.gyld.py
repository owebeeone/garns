"""Source-qualified obligation, not a new implementation approval."""
from draft_concepts import Obligation, InProposal, Cites
from draft_proposal import DraftArchitectureOne
from draft_sources import QualitySource
class DepthAndRecovery(Obligation):
    'Preserve depth limits, cycle identity, positioned failure and independent sibling recovery without stack overflow.'
    provenance_detail = 'QualityR4/R8 and named amendments; approved stack policy cannot be silently replaced.'
    status = 'applicable source obligation or explicit draft interpretation; no satisfaction asserted'
    inproposal = InProposal[DraftArchitectureOne]
    cites = Cites[QualitySource]
