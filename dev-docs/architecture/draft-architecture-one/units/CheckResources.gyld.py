"""Proposed source-file interface responsibility; no Rust file is created."""
from draft_concepts import SourceFile, AcceptanceCase, InProposal, Uses, Requires, HasQuestion
from draft_proposal import DraftArchitectureOne
from draft_unit_QueryProtocol import QueryProtocol
from draft_unit_Types import Types
from draft_unit_References import References
from draft_unit_Evidence import Evidence
from draft_req_LanguageContract import LanguageContract
from draft_req_OwnerSeparation import OwnerSeparation
from draft_req_SingleAuthority import SingleAuthority
from draft_question_LanguageCoverage import LanguageCoverage
class CheckResources(SourceFile):
    'Check resources, keys, identity roles, relationships and creation target attachments.'
    proposed_path = 'src/check/resources.rs'
    interface_purpose = 'Check resources, keys, identity roles, relationships and creation target attachments.'
    conceptual_inputs = 'resolved resource/row/member references and selected components'
    conceptual_outputs = 'checked field/key/relationship/attachment facts'
    owns = 'resource-role facts reference actual selected owners'
    lifecycle = 'request-local working state over frozen declarations; records typed results by stable handle; no mutable reference escapes request completion'
    forbidden_work = 'backend placement/SQL or reconstructing identity from names'
    acceptance_meaning = 'rowless implicit key; two owners over one row; contextual fields and target scopes'
    complexity_contract = 'indexed/output-proportional work; R1/R2 where linked; explicit bounds for exceptions'
    interface_detail = 'purpose and conceptual data flow only; exact signatures and layouts remain open'
    status = 'draft file boundary; no implementation or passing test claimed'
    inproposal = InProposal[DraftArchitectureOne]
    uses = Uses[QueryProtocol, Types, References, Evidence]
    requires = Requires[LanguageContract, OwnerSeparation, SingleAuthority]
    hasquestion = HasQuestion[LanguageCoverage]
