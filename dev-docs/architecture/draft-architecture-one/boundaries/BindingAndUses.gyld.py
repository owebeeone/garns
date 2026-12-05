"""Draft producer/consumer contract; exact typed signatures are not yet selected."""
from draft_concepts import BoundaryContract, InProposal, Producer, Consumer, Requires
from draft_proposal import DraftArchitectureOne
from draft_unit_Binding import Binding
from draft_unit_UseRecords import UseRecords
from draft_unit_Selection import Selection
from draft_unit_Composition import Composition
from draft_unit_ExpressionData import ExpressionData
from draft_unit_ReadViews import ReadViews
from draft_unit_Encode import Encode
from draft_req_UseProvenance import UseProvenance
from draft_req_BoundedWork import BoundedWork
from draft_req_LanguageContract import LanguageContract
class BindingAndUses(BoundaryContract):
    'shared canonical arguments plus exact per-use receipt/child associations'
    preconditions = 'formal identities and source occurrence are known; defaults actually bound'
    postconditions = 'shared canonical arguments plus exact per-use receipt/child associations'
    prohibited = 'zip arbitrary formals with equal-valued actuals or share one caller origin as meaning'
    outcome_contract = 'bound canonical environment plus use receipt, dependent shape, or precise argument failure'
    ownership_contract = 'binding temporaries private; stable semantic arguments shared, occurrence receipts distinct'
    growth_contract = 'consume shared sequences by view; no tail/environment copy per element'
    status = 'draft contract; no execution, conformance or approval asserted'
    inproposal = InProposal[DraftArchitectureOne]
    producer = Producer[Binding, UseRecords]
    consumer = Consumer[Selection, Composition, ExpressionData, ReadViews, Encode]
    requires = Requires[UseProvenance, BoundedWork, LanguageContract]
