"""Proposed source-file interface responsibility; no Rust file is created."""
from draft_concepts import SourceFile, AcceptanceCase, InProposal, Uses, Requires, HasQuestion
from draft_proposal import DraftArchitectureOne
from draft_unit_WireValidate import WireValidate
from draft_unit_Snapshot import Snapshot
from draft_unit_WireRecords import WireRecords
from draft_req_WireIntegrity import WireIntegrity
from draft_req_FrozenSharing import FrozenSharing
from draft_req_SingleAuthority import SingleAuthority
from draft_question_WireAndIdentity import WireAndIdentity
from draft_question_StorageAndBorrowing import StorageAndBorrowing
class Decode(SourceFile):
    'Build the same immutable read model from validated portable records.'
    proposed_path = 'src/transport/decode.rs'
    interface_purpose = 'Build the same immutable read model from validated portable records.'
    conceptual_inputs = 'one-format bytes/records with validated linking plan'
    conceptual_outputs = 'owned snapshot supporting identical public views'
    owns = 'import-owned frozen arenas, linked once by IDs'
    lifecycle = 'construct private linked candidate, run shared Integrity, seal before returning any handle'
    forbidden_work = 'a parallel view hierarchy or permissive fallback for old formats'
    acceptance_meaning = 'live/imported identities, contexts, origins and completion outcomes agree'
    complexity_contract = 'indexed/output-proportional work; R1/R2 where linked; explicit bounds for exceptions'
    interface_detail = 'purpose and conceptual data flow only; exact signatures and layouts remain open'
    status = 'draft file boundary; no implementation or passing test claimed'
    inproposal = InProposal[DraftArchitectureOne]
    uses = Uses[WireValidate, Snapshot, WireRecords]
    requires = Requires[WireIntegrity, FrozenSharing, SingleAuthority]
    hasquestion = HasQuestion[WireAndIdentity, StorageAndBorrowing]
