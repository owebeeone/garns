"""Draft producer/consumer contract; exact typed signatures are not yet selected."""
from draft_concepts import BoundaryContract, InProposal, Producer, Consumer, Requires
from draft_proposal import DraftArchitectureOne
from draft_unit_WorkCounters import WorkCounters
from draft_unit_QueryEngine import QueryEngine
from draft_unit_Encode import Encode
from draft_unit_Decode import Decode
from draft_unit_Reports import Reports
from draft_unit_Driver import Driver
from draft_unit_PublicApi import PublicApi
from draft_req_BoundedWork import BoundedWork
from draft_req_AcceptanceBeforeCompletion import AcceptanceBeforeCompletion
class EndToEndWork(BoundaryContract):
    'work accounted by stage and total, including publication/import/views'
    preconditions = 'fixed semantic inputs; output size and each scaling dimension explicit'
    postconditions = 'work accounted by stage and total, including publication/import/views'
    prohibited = 'scheduler-only passes presented as pipeline growth acceptance'
    outcome_contract = 'attributed per-stage/total work counts, not a readiness flag'
    ownership_contract = 'instrumentation observes actual operations without participating in semantic identity'
    growth_contract = 'each R2 dimension and full pipeline measured; output size and documented exceptions explicit'
    status = 'draft contract; no execution, conformance or approval asserted'
    inproposal = InProposal[DraftArchitectureOne]
    producer = Producer[WorkCounters, QueryEngine, Encode, Decode, Reports]
    consumer = Consumer[Driver, PublicApi]
    requires = Requires[BoundedWork, AcceptanceBeforeCompletion]
