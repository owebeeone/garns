"""Draft producer/consumer contract; exact typed signatures are not yet selected."""
from draft_concepts import BoundaryContract, InProposal, Producer, Consumer, Requires
from draft_proposal import DraftArchitectureOne
from draft_unit_Evidence import Evidence
from draft_unit_Selection import Selection
from draft_unit_QueryEngine import QueryEngine
from draft_unit_Driver import Driver
from draft_unit_Diagnostics import Diagnostics
from draft_req_LanguageContract import LanguageContract
from draft_req_HonestOutcomes import HonestOutcomes
from draft_req_BoundedWork import BoundedWork
class CausalFailure(BoundaryContract):
    'hard failure versus admissible candidate rejection remains correct for each caller'
    preconditions = 'caller-independent contradiction facts retained before projection'
    postconditions = 'hard failure versus admissible candidate rejection remains correct for each caller'
    prohibited = 'one witness pair replacing multiple independent zip contradictions'
    outcome_contract = 'hard failure, permitted rejection or genuinely pending proof'
    ownership_contract = 'immutable proof recipes shared; caller permission applied locally'
    growth_contract = 'all participating zip shapes retained compactly; no expanded cause chain per caller'
    status = 'draft contract; no execution, conformance or approval asserted'
    inproposal = InProposal[DraftArchitectureOne]
    producer = Producer[Evidence, Selection]
    consumer = Consumer[QueryEngine, Driver, Diagnostics]
    requires = Requires[LanguageContract, HonestOutcomes, BoundedWork]
