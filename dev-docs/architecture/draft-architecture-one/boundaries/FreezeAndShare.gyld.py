"""Draft producer/consumer contract; exact typed signatures are not yet selected."""
from draft_concepts import BoundaryContract, InProposal, Producer, Consumer, Requires
from draft_proposal import DraftArchitectureOne
from draft_unit_ProgramBuilder import ProgramBuilder
from draft_unit_Snapshot import Snapshot
from draft_unit_ReadViews import ReadViews
from draft_unit_Reports import Reports
from draft_unit_Encode import Encode
from draft_req_FrozenSharing import FrozenSharing
from draft_req_DeterministicIdentity import DeterministicIdentity
from draft_req_UseProvenance import UseProvenance
from draft_unit_Integrity import Integrity

class FreezeAndShare(BoundaryContract):
    'one immutable owned snapshot; shared handles preserve identity and use context'
    preconditions = 'demanded closure and live structural invariants checked'
    postconditions = 'one immutable owned snapshot; shared handles preserve identity and use context'
    prohibited = 'semantic mutation through caches or copying full declarations for callers'
    outcome_contract = 'validated immutable snapshot or integrity diagnostics; pending facts may be sealed explicitly'
    ownership_contract = 'finish moves arenas, drops builder/query mutation; shared source/declaration owners remain immutable'
    growth_contract = 'one seal/integrity pass over stored nodes/edges including unused imported records'
    status = 'draft contract; no execution, conformance or approval asserted'
    inproposal = InProposal[DraftArchitectureOne]
    producer = Producer[ProgramBuilder, Snapshot, Integrity]
    consumer = Consumer[ReadViews, Reports, Encode]
    requires = Requires[FrozenSharing, DeterministicIdentity, UseProvenance]
