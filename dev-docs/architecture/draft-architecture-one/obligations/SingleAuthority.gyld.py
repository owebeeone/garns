"""Source-qualified obligation, not a new implementation approval."""
from draft_concepts import Obligation, InProposal, Cites
from draft_proposal import DraftArchitectureOne
from draft_sources import ApplicationSource
class SingleAuthority(Obligation):
    'Semantic rules have one authoritative home; checks retain typed facts; publication/import/report/binding layers never reconstruct meaning.'
    provenance_detail = 'NativeFacts requirement and boundaries; supported query outcomes must survive every handoff.'
    status = 'applicable source obligation or explicit draft interpretation; no satisfaction asserted'
    inproposal = InProposal[DraftArchitectureOne]
    cites = Cites[ApplicationSource]
