"""Draft producer/consumer contract; exact typed signatures are not yet selected."""
from draft_concepts import BoundaryContract, InProposal, Producer, Consumer, Requires
from draft_proposal import DraftArchitectureOne
from draft_unit_Snapshot import Snapshot
from draft_unit_PortableIdentity import PortableIdentity
from draft_unit_Encode import Encode
from draft_unit_WireRecords import WireRecords
from draft_unit_WireValidate import WireValidate
from draft_unit_Decode import Decode
from draft_req_WireIntegrity import WireIntegrity
from draft_req_ExactValues import ExactValues
from draft_req_BoundedWork import BoundedWork
from draft_req_DeterministicIdentity import DeterministicIdentity
class PortableProjection(BoundaryContract):
    'deterministic one-format records, exact values, origins, owners and pending facts'
    preconditions = 'snapshot is sealed and schema version is supported'
    postconditions = 'deterministic one-format records, exact values, origins, owners and pending facts'
    prohibited = 'resolve/bind/evaluate during encoding or emit allocation-dependent IDs'
    outcome_contract = 'one-format wire output or explicit encoding failure'
    ownership_contract = 'encoder borrows snapshot and owns export indexes/buffers only'
    growth_contract = 'one ID assignment/projection plus deterministic sorting; no re-resolution or clone proof'
    status = 'draft contract; no execution, conformance or approval asserted'
    inproposal = InProposal[DraftArchitectureOne]
    producer = Producer[Snapshot, PortableIdentity, Encode, WireRecords]
    consumer = Consumer[WireValidate, Decode]
    requires = Requires[WireIntegrity, ExactValues, BoundedWork, DeterministicIdentity]
