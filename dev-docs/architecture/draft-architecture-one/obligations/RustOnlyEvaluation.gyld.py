from draft_concepts import Obligation, InProposal, Cites
from draft_proposal import DraftArchitectureOne, OwnerClarification
class RustOnlyEvaluation(Obligation):
    """Python is required library access only. Rust owns every semantic operation. The Python probe evaluator is removed, not retained as fallback or oracle."""
    provenance_detail = 'explicit owner clarification supersedes earlier optional-binding interpretation and old Python-oracle test method, not required language semantics'
    status = 'owner requirement; architecture remains unapproved'
    inproposal = InProposal[DraftArchitectureOne]
    cites = Cites[OwnerClarification]
