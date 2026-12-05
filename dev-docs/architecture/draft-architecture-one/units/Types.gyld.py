"""Proposed source-file interface responsibility; no Rust file is created."""
from draft_concepts import SourceFile, AcceptanceCase, InProposal, Uses, Requires, HasQuestion
from draft_proposal import DraftArchitectureOne
from draft_unit_Identities import Identities
from draft_unit_References import References
from draft_req_LanguageContract import LanguageContract
from draft_req_OwnerSeparation import OwnerSeparation
from draft_req_ExactValues import ExactValues
from draft_question_StorageAndBorrowing import StorageAndBorrowing
class Types(SourceFile):
    'Represent semantic types, structural/query rows and purpose-specific wrappers.'
    proposed_path = 'src/model/types.rs'
    interface_purpose = 'Represent semantic types, structural/query rows and purpose-specific wrappers.'
    conceptual_inputs = 'canonical type arguments, field schemas and defining owners'
    conceptual_outputs = 'typed handles with declared equality semantics'
    owns = 'type arena; synthetic semantic rows explicitly marked'
    lifecycle = 'canonical immutable records allocated through ProgramBuilder; indexes mutable only inside the owning session'
    forbidden_work = 'pretending anonymous rows are authored definitions or selecting equality by convenience'
    acceptance_meaning = 'nominal/structural controls; empty and projected row field identities'
    complexity_contract = 'indexed/output-proportional work; R1/R2 where linked; explicit bounds for exceptions'
    interface_detail = 'purpose and conceptual data flow only; exact signatures and layouts remain open'
    status = 'draft file boundary; no implementation or passing test claimed'
    inproposal = InProposal[DraftArchitectureOne]
    uses = Uses[Identities, References]
    requires = Requires[LanguageContract, OwnerSeparation, ExactValues]
    hasquestion = HasQuestion[StorageAndBorrowing]
