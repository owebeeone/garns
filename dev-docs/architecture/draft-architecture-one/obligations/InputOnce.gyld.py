"""Source-qualified obligation, not a new implementation approval."""
from draft_concepts import Obligation, InProposal, Cites
from draft_proposal import DraftArchitectureOne
from draft_sources import ApplicationSource
class InputOnce(Obligation):
    'Loaded syntax is validated and consumed without rereading/reparsing; native filesystem loading uses canonical logical names and rejects backslash import spellings.'
    provenance_detail = 'Loading and syntax-only admission remain distinct from semantic checking.'
    status = 'applicable source obligation or explicit draft interpretation; no satisfaction asserted'
    inproposal = InProposal[DraftArchitectureOne]
    cites = Cites[ApplicationSource]
