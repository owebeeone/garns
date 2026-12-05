"""Draft producer/consumer contract; exact typed signatures are not yet selected."""
from draft_concepts import BoundaryContract, InProposal, Producer, Consumer, Requires
from draft_proposal import DraftArchitectureOne
from draft_unit_Driver import Driver
from draft_unit_Snapshot import Snapshot
from draft_unit_Reports import Reports
from draft_req_HonestOutcomes import HonestOutcomes
from draft_req_SingleAuthority import SingleAuthority
from draft_req_AcceptanceBeforeCompletion import AcceptanceBeforeCompletion
class DemandedProduct(BoundaryContract):
    'per-root resolved/failed/pending results plus required closure; sibling failures isolated'
    preconditions = 'explicit root demands and completion policy selected'
    postconditions = 'per-root resolved/failed/pending results plus required closure; sibling failures isolated'
    prohibited = 'partial success described as complete or hidden eager generic expansion'
    outcome_contract = 'per-root passed and complete separately; failed siblings do not hide healthy roots'
    ownership_contract = 'driver owns session until terminal demand result; snapshot finish consumes mutable builder'
    growth_contract = 'demand closure explicit and deduplicated; no consumer repeats semantic checking'
    status = 'draft contract; no execution, conformance or approval asserted'
    inproposal = InProposal[DraftArchitectureOne]
    producer = Producer[Driver]
    consumer = Consumer[Snapshot, Reports]
    requires = Requires[HonestOutcomes, SingleAuthority, AcceptanceBeforeCompletion]
