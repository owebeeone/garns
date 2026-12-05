"""Proposed source-file interface responsibility; no Rust file is created."""
from draft_concepts import SourceFile, AcceptanceCase, InProposal, Uses, Requires, HasQuestion
from draft_proposal import DraftArchitectureOne
from draft_unit_Identities import Identities
from draft_req_LanguageContract import LanguageContract
from draft_req_BoundedWork import BoundedWork
from draft_req_HonestOutcomes import HonestOutcomes
from draft_question_UseAndBindingInterface import UseAndBindingInterface
class Evidence(SourceFile):
    'Retain structured dependency and failure evidence for caller-relative causal decisions.'
    proposed_path = 'src/model/evidence.rs'
    interface_purpose = 'Retain structured dependency and failure evidence for caller-relative causal decisions.'
    conceptual_inputs = 'semantic proof recipes, input dependencies and contradiction structure'
    conceptual_outputs = 'interned proof/evidence handles and explicit projection result'
    owns = 'shared evidence DAG; caller permission distinct from canonical producer result'
    lifecycle = 'canonical immutable records allocated through ProgramBuilder; indexes mutable only inside the owning session'
    forbidden_work = 'flattening independent contradictions into one pair or expanding entire cause chains per caller'
    acceptance_meaning = 'zip ownership truth table, warm/cold order and shared-body work bounds'
    complexity_contract = 'indexed/output-proportional work; R1/R2 where linked; explicit bounds for exceptions'
    interface_detail = 'purpose and conceptual data flow only; exact signatures and layouts remain open'
    status = 'draft file boundary; no implementation or passing test claimed'
    inproposal = InProposal[DraftArchitectureOne]
    uses = Uses[Identities]
    requires = Requires[LanguageContract, BoundedWork, HonestOutcomes]
    hasquestion = HasQuestion[UseAndBindingInterface]
