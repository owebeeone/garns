"""Proposed source-file interface responsibility; no Rust file is created."""
from draft_concepts import SourceFile, AcceptanceCase, InProposal, Uses, Requires, HasQuestion
from draft_proposal import DraftArchitectureOne
from draft_req_BoundedWork import BoundedWork
from draft_req_AcceptanceBeforeCompletion import AcceptanceBeforeCompletion
class WorkCounters(SourceFile):
    'Measure actual semantic and publication work by named dimension.'
    proposed_path = 'src/query/work.rs'
    interface_purpose = 'Measure actual semantic and publication work by named dimension.'
    conceptual_inputs = 'explicit operation increments from every relevant stage'
    conceptual_outputs = 'per-stage and total work observations'
    owns = 'test/diagnostic accounting; not semantic selection state'
    lifecycle = 'request-local working state over frozen declarations; records typed results by stable handle; no mutable reference escapes request completion'
    forbidden_work = 'using wall clock alone or omitting serializer/view/import work'
    acceptance_meaning = '4x size growth by dimension and complete pipeline including shared structures'
    complexity_contract = 'indexed/output-proportional work; R1/R2 where linked; explicit bounds for exceptions'
    interface_detail = 'purpose and conceptual data flow only; exact signatures and layouts remain open'
    status = 'draft file boundary; no implementation or passing test claimed'
    inproposal = InProposal[DraftArchitectureOne]
    requires = Requires[BoundedWork, AcceptanceBeforeCompletion]
