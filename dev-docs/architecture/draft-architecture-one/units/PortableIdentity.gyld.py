"""Proposed source-file interface responsibility; no Rust file is created."""
from draft_concepts import SourceFile, AcceptanceCase, InProposal, Uses, Requires, HasQuestion
from draft_proposal import DraftArchitectureOne
from draft_unit_Snapshot import Snapshot
from draft_unit_WorkCounters import WorkCounters
from draft_req_DeterministicIdentity import DeterministicIdentity
from draft_req_BoundedWork import BoundedWork
from draft_req_UseProvenance import UseProvenance
from draft_question_WireAndIdentity import WireAndIdentity
class PortableIdentity(SourceFile):
    'Assign deterministic portable IDs/order to canonical and use identities.'
    proposed_path = 'src/transport/identity.rs'
    interface_purpose = 'Assign deterministic portable IDs/order to canonical and use identities.'
    conceptual_inputs = 'frozen snapshot and language-defined identity ingredients'
    conceptual_outputs = 'collision-checked portable identifiers and stable record order'
    owns = 'one export-local mapping; canonical/use identity domains separate'
    lifecycle = 'borrows frozen snapshot; owns derived index/output buffers; cannot mutate semantic product'
    forbidden_work = 'hashing entire growing paths repeatedly, allocation IDs or source coordinates as semantic identity'
    acceptance_meaning = 'reversed traversal, unrelated declarations and shifted lines preserve semantic identity'
    complexity_contract = 'indexed/output-proportional work; R1/R2 where linked; explicit bounds for exceptions'
    interface_detail = 'purpose and conceptual data flow only; exact signatures and layouts remain open'
    status = 'draft file boundary; no implementation or passing test claimed'
    inproposal = InProposal[DraftArchitectureOne]
    uses = Uses[Snapshot, WorkCounters]
    requires = Requires[DeterministicIdentity, BoundedWork, UseProvenance]
    hasquestion = HasQuestion[WireAndIdentity]
