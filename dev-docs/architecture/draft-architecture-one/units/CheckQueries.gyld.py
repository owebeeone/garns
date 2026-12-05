"""Proposed source-file interface responsibility; no Rust file is created."""
from draft_concepts import SourceFile, AcceptanceCase, InProposal, Uses, Requires, HasQuestion
from draft_proposal import DraftArchitectureOne
from draft_unit_QueryProtocol import QueryProtocol
from draft_unit_ExpressionData import ExpressionData
from draft_unit_Types import Types
from draft_unit_UseRecords import UseRecords
from draft_req_LanguageContract import LanguageContract
from draft_req_SingleAuthority import SingleAuthority
from draft_req_OwnerSeparation import OwnerSeparation
from draft_question_LanguageCoverage import LanguageCoverage
class CheckQueries(SourceFile):
    'Check Source/View/Query bindings, joins, locals and structural projected rows.'
    proposed_path = 'src/check/queries.rs'
    interface_purpose = 'Check Source/View/Query bindings, joins, locals and structural projected rows.'
    conceptual_inputs = 'query syntax, selected resources and defining contexts'
    conceptual_outputs = 'typed query/row/local/read-dependency facts'
    owns = 'query binder identities and structural rows in semantic store'
    lifecycle = 'request-local working state over frozen declarations; records typed results by stable handle; no mutable reference escapes request completion'
    forbidden_work = 'query execution, report-JSON-as-row or losing local ownership'
    acceptance_meaning = 'empty/projected rows, exact local identity, inverse/alias joins and defining-context helpers'
    complexity_contract = 'indexed/output-proportional work; R1/R2 where linked; explicit bounds for exceptions'
    interface_detail = 'purpose and conceptual data flow only; exact signatures and layouts remain open'
    status = 'draft file boundary; no implementation or passing test claimed'
    inproposal = InProposal[DraftArchitectureOne]
    uses = Uses[QueryProtocol, ExpressionData, Types, UseRecords]
    requires = Requires[LanguageContract, SingleAuthority, OwnerSeparation]
    hasquestion = HasQuestion[LanguageCoverage]
