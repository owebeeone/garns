"""Source-qualified obligation, not a new implementation approval."""
from draft_concepts import Obligation, InProposal, Cites
from draft_proposal import DraftArchitectureOne
from draft_sources import ApplicationSource
class HonestOutcomes(Obligation):
    'Resolved, dependent, failed and unsupported are explicit; success, completion, absence and no-value observations do not collapse.'
    provenance_detail = 'Pending applications, symbolic inputs/bindings, origins and dependent declarations remain required.'
    status = 'applicable source obligation or explicit draft interpretation; no satisfaction asserted'
    inproposal = InProposal[DraftArchitectureOne]
    cites = Cites[ApplicationSource]
