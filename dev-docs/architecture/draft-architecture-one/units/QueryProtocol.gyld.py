"""Proposed source-file interface responsibility; no Rust file is created."""
from draft_concepts import SourceFile, AcceptanceCase, InProposal, Uses, Requires, HasQuestion
from draft_proposal import DraftArchitectureOne
from draft_unit_References import References
from draft_unit_Outcomes import Outcomes
from draft_unit_UseRecords import UseRecords
from draft_unit_WorkCounters import WorkCounters
from draft_req_UseProvenance import UseProvenance
from draft_req_HonestOutcomes import HonestOutcomes
from draft_req_SingleAuthority import SingleAuthority
from draft_question_UseAndBindingInterface import UseAndBindingInterface
from draft_question_PackagingAndErrors import PackagingAndErrors
class QueryProtocol(SourceFile):
    'Define semantic request identity and the dependency-request interface used by rule services.'
    proposed_path = 'src/query/protocol.rs'
    interface_purpose = 'Define semantic request identity and the dependency-request interface used by rule services.'
    conceptual_inputs = 'typed query kind, meaning-changing inputs and request-site context'
    conceptual_outputs = 'canonical producer key plus separate occurrence/diagnostic context'
    owns = 'protocol contract, not query execution state'
    lifecycle = 'request-local working state over frozen declarations; records typed results by stable handle; no mutable reference escapes request completion'
    forbidden_work = 'keying by incidental caller or returning caller-specific receipts as shared meaning'
    acceptance_meaning = 'same meaningful request joins one producer; changed bindings stay distinct'
    complexity_contract = 'indexed/output-proportional work; R1/R2 where linked; explicit bounds for exceptions'
    interface_detail = 'purpose and conceptual data flow only; exact signatures and layouts remain open'
    status = 'draft file boundary; no implementation or passing test claimed'
    inproposal = InProposal[DraftArchitectureOne]
    uses = Uses[References, Outcomes, UseRecords, WorkCounters]
    requires = Requires[UseProvenance, HonestOutcomes, SingleAuthority]
    hasquestion = HasQuestion[UseAndBindingInterface, PackagingAndErrors]
