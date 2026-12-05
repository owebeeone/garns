"""Proposed source-file interface responsibility; no Rust file is created."""
from draft_concepts import SourceFile, AcceptanceCase, InProposal, Uses, Requires, HasQuestion
from draft_proposal import DraftArchitectureOne
from draft_req_DeterministicIdentity import DeterministicIdentity
from draft_req_BoundedWork import BoundedWork
from draft_req_OwnerSeparation import OwnerSeparation
from draft_question_StorageAndBorrowing import StorageAndBorrowing
from draft_question_WireAndIdentity import WireAndIdentity
class Identities(SourceFile):
    'Define distinct internal handles and nominal/structural identity domains.'
    proposed_path = 'src/model/identities.rs'
    interface_purpose = 'Define distinct internal handles and nominal/structural identity domains.'
    conceptual_inputs = 'canonical semantic identity ingredients'
    conceptual_outputs = 'small typed handles and interned semantic equality keys'
    owns = 'interner-owned canonical identity; no per-use source location in semantic equality'
    lifecycle = 'canonical immutable records allocated through ProgramBuilder; indexes mutable only inside the owning session'
    forbidden_work = 'merging owners/roles or calling source coordinates semantic identity'
    acceptance_meaning = 'equal meanings share; distinct nominal owners stay distinct'
    complexity_contract = 'indexed/output-proportional work; R1/R2 where linked; explicit bounds for exceptions'
    interface_detail = 'purpose and conceptual data flow only; exact signatures and layouts remain open'
    status = 'draft file boundary; no implementation or passing test claimed'
    inproposal = InProposal[DraftArchitectureOne]
    requires = Requires[DeterministicIdentity, BoundedWork, OwnerSeparation]
    hasquestion = HasQuestion[StorageAndBorrowing, WireAndIdentity]
