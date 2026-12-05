"""Proposed source-file interface responsibility; no Rust file is created."""
from draft_concepts import SourceFile, AcceptanceCase, InProposal, Uses, Requires, HasQuestion
from draft_proposal import DraftArchitectureOne
from draft_unit_QueryProtocol import QueryProtocol
from draft_unit_DeclarationData import DeclarationData
from draft_unit_Outcomes import Outcomes
from draft_req_LanguageContract import LanguageContract
from draft_req_SingleAuthority import SingleAuthority
from draft_req_HonestOutcomes import HonestOutcomes
from draft_question_DemandProfiles import DemandProfiles
from draft_question_LanguageCoverage import LanguageCoverage
class DeclarationChecker(SourceFile):
    'Check generic headers, declared contracts and deferred obligations without inventing instantiations.'
    proposed_path = 'src/check/definitions.rs'
    interface_purpose = 'Check generic headers, declared contracts and deferred obligations without inventing instantiations.'
    conceptual_inputs = 'authored declaration, bindings and demand profile'
    conceptual_outputs = 'checked declaration facts and explicit dependent obligations'
    owns = 'one authoritative fact set per semantic context'
    lifecycle = 'request-local working state over frozen declarations; records typed results by stable handle; no mutable reference escapes request completion'
    forbidden_work = 'declaring complete merely because no diagnostics or skipping generic bodies indiscriminately'
    acceptance_meaning = 'generic signatures/requirements, symbolic inputs and honest partial completion'
    complexity_contract = 'indexed/output-proportional work; R1/R2 where linked; explicit bounds for exceptions'
    interface_detail = 'purpose and conceptual data flow only; exact signatures and layouts remain open'
    status = 'draft file boundary; no implementation or passing test claimed'
    inproposal = InProposal[DraftArchitectureOne]
    uses = Uses[QueryProtocol, DeclarationData, Outcomes]
    requires = Requires[LanguageContract, SingleAuthority, HonestOutcomes]
    hasquestion = HasQuestion[DemandProfiles, LanguageCoverage]
