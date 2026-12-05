"""Source-qualified obligation, not a new implementation approval."""
from draft_concepts import Obligation, InProposal, Cites
from draft_proposal import DraftArchitectureOne
from draft_sources import QualitySource
class BoundedWork(Obligation):
    'No extra growing scan/copy factor; interning and indexed work; documented exceptions with reason, bound and measured growth.'
    provenance_detail = 'QualityR1 and QualityR2; each dimension plus complete source-to-import pipeline, not resolution alone.'
    status = 'applicable source obligation or explicit draft interpretation; no satisfaction asserted'
    inproposal = InProposal[DraftArchitectureOne]
    cites = Cites[QualitySource]
