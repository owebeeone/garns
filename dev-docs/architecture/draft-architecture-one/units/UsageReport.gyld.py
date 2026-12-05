"""Proposed source-file interface responsibility; no Rust file is created."""
from draft_concepts import SourceFile, AcceptanceCase, InProposal, Uses, Requires, HasQuestion
from draft_proposal import DraftArchitectureOne
from draft_unit_Snapshot import Snapshot
from draft_unit_ReadViews import ReadViews
from draft_req_ConsumerContract import ConsumerContract
from draft_req_BoundedWork import BoundedWork
from draft_req_DeterministicIdentity import DeterministicIdentity
from draft_question_DemandProfiles import DemandProfiles
class UsageReport(SourceFile):
    'Aggregate checked use/read/relationship facts into coverage reports.'
    proposed_path = 'src/report/usage.rs'
    interface_purpose = 'Aggregate checked use/read/relationship facts into coverage reports.'
    conceptual_inputs = 'snapshot use/fact graph and selected roots'
    conceptual_outputs = 'deterministic usage groups and dependency report observations'
    owns = 'derived report values; shares semantic facts'
    lifecycle = 'borrows frozen snapshot; owns derived index/output buffers; cannot mutate semantic product'
    forbidden_work = 'a report-side semantic walker resolving names again'
    acceptance_meaning = 'coverage reflects actual checked reads and selected roots, not every known component'
    complexity_contract = 'indexed/output-proportional work; R1/R2 where linked; explicit bounds for exceptions'
    interface_detail = 'purpose and conceptual data flow only; exact signatures and layouts remain open'
    status = 'draft file boundary; no implementation or passing test claimed'
    inproposal = InProposal[DraftArchitectureOne]
    uses = Uses[Snapshot, ReadViews]
    requires = Requires[ConsumerContract, BoundedWork, DeterministicIdentity]
    hasquestion = HasQuestion[DemandProfiles]
