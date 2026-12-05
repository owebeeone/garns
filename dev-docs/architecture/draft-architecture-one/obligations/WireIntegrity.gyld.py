"""Source-qualified obligation, not a new implementation approval."""
from draft_concepts import Obligation, InProposal, Cites
from draft_proposal import DraftArchitectureOne
from draft_sources import ApplicationSource
class WireIntegrity(Obligation):
    'One current graph format; no parallel compatibility path; validate all records, references, categories, cycles and completion claims structurally.'
    provenance_detail = 'Import does not rerun semantics and is not proof that source/compiler facts are true.'
    status = 'applicable source obligation or explicit draft interpretation; no satisfaction asserted'
    inproposal = InProposal[DraftArchitectureOne]
    cites = Cites[ApplicationSource]
