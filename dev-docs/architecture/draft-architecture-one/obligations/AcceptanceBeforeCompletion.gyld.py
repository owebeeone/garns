"""Source-qualified obligation, not a new implementation approval."""
from draft_concepts import Obligation, InProposal, Cites
from draft_proposal import DraftArchitectureOne
from draft_sources import LessonSource
class AcceptanceBeforeCompletion(Obligation):
    'Requirement-derived examples, negative controls, identity/provenance assertions and whole-pipeline work evidence precede completion claims.'
    provenance_detail = 'Snapshots/round trips alone can preserve an incomplete product; no gate is claimed passed here.'
    status = 'applicable source obligation or explicit draft interpretation; no satisfaction asserted'
    inproposal = InProposal[DraftArchitectureOne]
    cites = Cites[LessonSource]
