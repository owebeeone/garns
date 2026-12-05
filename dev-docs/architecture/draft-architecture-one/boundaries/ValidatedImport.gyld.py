"""Draft producer/consumer contract; exact typed signatures are not yet selected."""
from draft_concepts import BoundaryContract, InProposal, Producer, Consumer, Requires
from draft_proposal import DraftArchitectureOne
from draft_unit_WireValidate import WireValidate
from draft_unit_Decode import Decode
from draft_unit_ReadViews import ReadViews
from draft_unit_Reports import Reports
from draft_req_WireIntegrity import WireIntegrity
from draft_req_FrozenSharing import FrozenSharing
from draft_req_OwnerSeparation import OwnerSeparation
class ValidatedImport(BoundaryContract):
    'same read model as live snapshot, explicit format errors before exposure'
    preconditions = 'all records including unused ones satisfy structural contract'
    postconditions = 'same read model as live snapshot, explicit format errors before exposure'
    prohibited = 'semantic re-resolution or clone-equivalence work substituting direct references'
    outcome_contract = 'fully linked/sealed snapshot or format/integrity errors before exposure'
    ownership_contract = 'decoder owns unpublished candidate; shared Integrity consumes read-only candidate before seal'
    growth_contract = 'indexed linking and cycle/ownership checks across all records, once'
    status = 'draft contract; no execution, conformance or approval asserted'
    inproposal = InProposal[DraftArchitectureOne]
    producer = Producer[WireValidate, Decode]
    consumer = Consumer[ReadViews, Reports]
    requires = Requires[WireIntegrity, FrozenSharing, OwnerSeparation]
