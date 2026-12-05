"""Proposed source-file interface responsibility; no Rust file is created."""
from draft_concepts import SourceFile, AcceptanceCase, InProposal, Uses, Requires, HasQuestion
from draft_proposal import DraftArchitectureOne
from draft_unit_Identities import Identities
from draft_unit_Syntax import Syntax
from draft_req_OwnerSeparation import OwnerSeparation
from draft_req_FrozenSharing import FrozenSharing
from draft_req_LanguageContract import LanguageContract
from draft_question_StorageAndBorrowing import StorageAndBorrowing
class DeclarationData(SourceFile):
    'Store authored declarations, lexical scopes, formals, visibility and syntax links.'
    proposed_path = 'src/model/declarations.rs'
    interface_purpose = 'Store authored declarations, lexical scopes, formals, visibility and syntax links.'
    conceptual_inputs = 'collected syntax references and scope edges'
    conceptual_outputs = 'frozen definition inventory and indexed lexical names'
    owns = 'immutable authored declaration/scope store; no application state or synthetic-row insertion after declaration seal'
    lifecycle = 'collection then declaration seal; never mutated by later instantiation'
    forbidden_work = 'application state or per-use declaration clones'
    acceptance_meaning = 'definition identity is unchanged by number/order of applications'
    complexity_contract = 'indexed/output-proportional work; R1/R2 where linked; explicit bounds for exceptions'
    interface_detail = 'purpose and conceptual data flow only; exact signatures and layouts remain open'
    status = 'draft file boundary; no implementation or passing test claimed'
    inproposal = InProposal[DraftArchitectureOne]
    uses = Uses[Identities, Syntax]
    requires = Requires[OwnerSeparation, FrozenSharing, LanguageContract]
    hasquestion = HasQuestion[StorageAndBorrowing]
