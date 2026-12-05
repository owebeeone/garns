"""Source-qualified obligation, not a new implementation approval."""
from draft_concepts import Obligation, InProposal, Cites
from draft_proposal import DraftArchitectureOne
from draft_sources import LanguageSource
class LanguageContract(Obligation):
    'Language meaning includes declarations/imports/visibility, types, generic and variadic binding, selection, runtime expression checking, resources/queries and causal diagnostics.'
    provenance_detail = 'D1-D8, H1-H6 and causal ledger; exact applicability must be mapped before implementing each area.'
    status = 'applicable source obligation or explicit draft interpretation; no satisfaction asserted'
    inproposal = InProposal[DraftArchitectureOne]
    cites = Cites[LanguageSource]
