"""Source-qualified obligation, not a new implementation approval."""
from draft_concepts import Obligation, InProposal, Cites
from draft_proposal import DraftArchitectureOne
from draft_sources import MeaningSource
class OwnerSeparation(Obligation):
    'Lexical owner, component instance parent, namespace provider, resource role owner and identity carrier are distinct relationships.'
    provenance_detail = 'No overloaded owner field or guessed contextual receiver.'
    status = 'applicable source obligation or explicit draft interpretation; no satisfaction asserted'
    inproposal = InProposal[DraftArchitectureOne]
    cites = Cites[MeaningSource]
