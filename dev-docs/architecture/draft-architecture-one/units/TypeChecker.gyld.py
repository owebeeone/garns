"""Proposed source-file interface responsibility; no Rust file is created."""
from draft_concepts import SourceFile, AcceptanceCase, InProposal, Uses, Requires, HasQuestion
from draft_proposal import DraftArchitectureOne
from draft_unit_QueryProtocol import QueryProtocol
from draft_unit_Types import Types
from draft_unit_Evidence import Evidence
from draft_req_LanguageContract import LanguageContract
from draft_req_SingleAuthority import SingleAuthority
from draft_req_OwnerSeparation import OwnerSeparation
from draft_question_LanguageCoverage import LanguageCoverage
class TypeChecker(SourceFile):
    'Check type formation, declared constraints, conformance and callable signatures.'
    proposed_path = 'src/check/types.rs'
    interface_purpose = 'Check type formation, declared constraints, conformance and callable signatures.'
    conceptual_inputs = 'resolved type/reference requests and declarations'
    conceptual_outputs = 'canonical type facts plus conformance evidence'
    owns = 'type facts in semantic store'
    lifecycle = 'request-local working state over frozen declarations; records typed results by stable handle; no mutable reference escapes request completion'
    forbidden_work = 'unproved semantic equivalence inferred from spellings or report text'
    acceptance_meaning = 'nominal/structural/identity-role controls and purpose-specific optional/null rules'
    complexity_contract = 'indexed/output-proportional work; R1/R2 where linked; explicit bounds for exceptions'
    interface_detail = 'purpose and conceptual data flow only; exact signatures and layouts remain open'
    status = 'draft file boundary; no implementation or passing test claimed'
    inproposal = InProposal[DraftArchitectureOne]
    uses = Uses[QueryProtocol, Types, Evidence]
    requires = Requires[LanguageContract, SingleAuthority, OwnerSeparation]
    hasquestion = HasQuestion[LanguageCoverage]
