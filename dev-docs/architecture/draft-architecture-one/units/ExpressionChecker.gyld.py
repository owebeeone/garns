"""Proposed source-file interface responsibility; no Rust file is created."""
from draft_concepts import SourceFile, AcceptanceCase, InProposal, Uses, Requires, HasQuestion
from draft_proposal import DraftArchitectureOne
from draft_unit_QueryProtocol import QueryProtocol
from draft_unit_ExpressionData import ExpressionData
from draft_unit_UseRecords import UseRecords
from draft_req_LanguageContract import LanguageContract
from draft_req_SingleAuthority import SingleAuthority
from draft_req_UseProvenance import UseProvenance
from draft_req_ExactValues import ExactValues
from draft_question_DemandProfiles import DemandProfiles
class ExpressionChecker(SourceFile):
    'Check runtime expressions once and retain actual type/callee/local/use facts.'
    proposed_path = 'src/check/expressions.rs'
    interface_purpose = 'Check runtime expressions once and retain actual type/callee/local/use facts.'
    conceptual_inputs = 'syntax, defining context, expected-type profile and demand'
    conceptual_outputs = 'typed expression graph and precise diagnostics'
    owns = 'one checked expression owner per context; syntax shared'
    lifecycle = 'request-local working state over frozen declarations; records typed results by stable handle; no mutable reference escapes request completion'
    forbidden_work = 're-resolving already checked helpers in caller scope or evaluating runtime bodies'
    acceptance_meaning = 'method receiver/callee, defaults/policies, helper alias shadowing and raw literal controls'
    complexity_contract = 'indexed/output-proportional work; R1/R2 where linked; explicit bounds for exceptions'
    interface_detail = 'purpose and conceptual data flow only; exact signatures and layouts remain open'
    status = 'draft file boundary; no implementation or passing test claimed'
    inproposal = InProposal[DraftArchitectureOne]
    uses = Uses[QueryProtocol, ExpressionData, UseRecords]
    requires = Requires[LanguageContract, SingleAuthority, UseProvenance, ExactValues]
    hasquestion = HasQuestion[DemandProfiles]
