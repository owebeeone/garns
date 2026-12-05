"""Source-qualified obligation, not a new implementation approval."""
from draft_concepts import Obligation, InProposal, Cites
from draft_proposal import DraftArchitectureOne
from draft_sources import MeaningSource
class UseProvenance(Obligation):
    'Share canonical applications while retaining supplied/defaulted/forwarded arguments, formal slots and nested use origins.'
    provenance_detail = 'Meaning-changing bindings belong in semantic keys; caller occurrence/report permissions do not automatically belong there.'
    status = 'applicable source obligation or explicit draft interpretation; no satisfaction asserted'
    inproposal = InProposal[DraftArchitectureOne]
    cites = Cites[MeaningSource]
