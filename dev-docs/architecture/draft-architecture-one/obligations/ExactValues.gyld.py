"""Source-qualified obligation, not a new implementation approval."""
from draft_concepts import Obligation, InProposal, Cites
from draft_proposal import DraftArchitectureOne
from draft_sources import ApplicationSource
class ExactValues(Obligation):
    'Preserve exact integers and decimals, raw literals and normalized semantic constants without lossy conversion.'
    provenance_detail = 'No accidental new template scalar category; explicit null/no-value/unsupported distinctions.'
    status = 'applicable source obligation or explicit draft interpretation; no satisfaction asserted'
    inproposal = InProposal[DraftArchitectureOne]
    cites = Cites[ApplicationSource]
