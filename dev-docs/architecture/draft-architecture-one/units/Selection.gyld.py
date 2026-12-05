"""Proposed source-file interface responsibility; no Rust file is created."""
from draft_concepts import SourceFile, AcceptanceCase, InProposal, Uses, Requires, HasQuestion
from draft_proposal import DraftArchitectureOne
from draft_unit_QueryProtocol import QueryProtocol
from draft_unit_Evidence import Evidence
from draft_unit_Outcomes import Outcomes
from draft_req_LanguageContract import LanguageContract
from draft_req_BoundedWork import BoundedWork
from draft_req_HonestOutcomes import HonestOutcomes
from draft_question_UseAndBindingInterface import UseAndBindingInterface
class Selection(SourceFile):
    'Select eligible specializations with dependent guards and causal rejection rules.'
    proposed_path = 'src/semantic/selection.rs'
    interface_purpose = 'Coordinate candidate eligibility and select the unique undominated specialization using PatternRelations, FamilySignatures and CausalAdmission outcomes.'
    conceptual_inputs = 'canonical applications, candidates and requested dependent proofs'
    conceptual_outputs = 'selected definition, honest pending or structured failure'
    owns = 'candidate-local controlled effects and shared proof recipes'
    lifecycle = 'request-local working state over frozen declarations; records typed results by stable handle; no mutable reference escapes request completion'
    forbidden_work = 'unknown guard exposing a primary body or treating all dependent errors as rejection'
    acceptance_meaning = 'closed/dependent controls, ambiguity, duplicate patterns and zip contradiction ownership'
    complexity_contract = 'indexed/output-proportional work; R1/R2 where linked; explicit bounds for exceptions'
    interface_detail = 'No local matcher, subsumption algorithm or alternate hard/soft rule; unknown selection-changing guards keep the application pending.'
    status = 'draft file boundary; no implementation or passing test claimed'
    inproposal = InProposal[DraftArchitectureOne]
    uses = Uses[QueryProtocol, Evidence, Outcomes]
    requires = Requires[LanguageContract, BoundedWork, HonestOutcomes]
    hasquestion = HasQuestion[UseAndBindingInterface]
