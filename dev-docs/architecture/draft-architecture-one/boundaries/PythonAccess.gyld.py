"""Draft producer/consumer contract; exact typed signatures are not yet selected."""
from draft_concepts import BoundaryContract, InProposal, Producer, Consumer, Requires
from draft_proposal import DraftArchitectureOne
from draft_unit_PublicApi import PublicApi
from draft_unit_ReadViews import ReadViews
from draft_unit_Reports import Reports
from draft_unit_PythonBinding import PythonBinding
from draft_req_ConsumerContract import ConsumerContract
from draft_req_FrozenSharing import FrozenSharing
from draft_req_InputOnce import InputOnce
class PythonAccess(BoundaryContract):
    'lifetime-safe shared snapshot wrappers and faithful reports/errors'
    preconditions = 'required Python binding built against supported native contract'
    postconditions = 'lifetime-safe shared snapshot wrappers and faithful reports/errors'
    prohibited = 'Python semantic fallback or whole-graph wrapper copies'
    outcome_contract = 'Python public result/view or actionable input/native failure; no semantic fallback'
    ownership_contract = 'required wrappers keep shared frozen Rust owner alive; no mutable arena pointers escape'
    growth_contract = 'handle wrappers do not copy the graph or rerun getters semantically'
    status = 'draft contract; no execution, conformance or approval asserted'
    inproposal = InProposal[DraftArchitectureOne]
    producer = Producer[PublicApi, ReadViews, Reports]
    consumer = Consumer[PythonBinding]
    requires = Requires[ConsumerContract, FrozenSharing, InputOnce]
