"""Source-qualified obligation, not a new implementation approval."""
from draft_concepts import Obligation, InProposal, Cites
from draft_proposal import DraftArchitectureOne, OwnerClarification
from draft_sources import ApplicationSource
class ConsumerContract(Obligation):
    'Rust owns the semantic product. Required Python preserves the required public views/reports without carrying a Python resolver.'
    provenance_detail = 'Owner clarification requires Python access and excludes Python evaluator/oracle tests; preserve applicable public contracts.'
    status = 'applicable source obligation or explicit draft interpretation; no satisfaction asserted'
    inproposal = InProposal[DraftArchitectureOne]
    cites = Cites[ApplicationSource, OwnerClarification]
