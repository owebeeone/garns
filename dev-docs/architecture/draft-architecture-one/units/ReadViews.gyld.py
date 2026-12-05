"""Proposed source-file interface responsibility; no Rust file is created."""
from draft_concepts import SourceFile, AcceptanceCase, InProposal, Uses, Requires, HasQuestion
from draft_proposal import DraftArchitectureOne
from draft_unit_Snapshot import Snapshot
from draft_unit_References import References
from draft_unit_UseRecords import UseRecords
from draft_unit_WorkCounters import WorkCounters
from draft_req_ConsumerContract import ConsumerContract
from draft_req_FrozenSharing import FrozenSharing
from draft_req_OwnerSeparation import OwnerSeparation
from draft_question_PackagingAndErrors import PackagingAndErrors
class ReadViews(SourceFile):
    'Expose read-only declaration, type, expression, field and lookup observations.'
    proposed_path = 'src/views.rs'
    interface_purpose = 'Expose read-only declaration, type, expression, field and lookup observations.'
    conceptual_inputs = 'snapshot handle and canonical/context/use handles'
    conceptual_outputs = 'public views and explicit unavailable outcomes'
    owns = 'borrowed/shared snapshot references; optional caches change indexes only'
    lifecycle = 'borrows/retains frozen snapshot owner; cannot access builders or invoke semantics'
    forbidden_work = 'semantic evaluation on getters or per-use copies of declarations'
    acceptance_meaning = 'shared identities with distinct origins; API reads cannot mutate semantic state'
    complexity_contract = 'indexed/output-proportional work; R1/R2 where linked; explicit bounds for exceptions'
    interface_detail = 'purpose and conceptual data flow only; exact signatures and layouts remain open'
    status = 'draft file boundary; no implementation or passing test claimed'
    inproposal = InProposal[DraftArchitectureOne]
    uses = Uses[Snapshot, References, UseRecords, WorkCounters]
    requires = Requires[ConsumerContract, FrozenSharing, OwnerSeparation]
    hasquestion = HasQuestion[PackagingAndErrors]
