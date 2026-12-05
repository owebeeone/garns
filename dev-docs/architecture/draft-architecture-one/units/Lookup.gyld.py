"""Proposed source-file interface responsibility; no Rust file is created."""
from draft_concepts import SourceFile, AcceptanceCase, InProposal, Uses, Requires, HasQuestion
from draft_proposal import DraftArchitectureOne
from draft_unit_QueryProtocol import QueryProtocol
from draft_unit_DeclarationData import DeclarationData
from draft_unit_References import References
from draft_unit_Namespaces import Namespaces
from draft_req_LanguageContract import LanguageContract
from draft_req_OwnerSeparation import OwnerSeparation
from draft_req_HonestOutcomes import HonestOutcomes
from draft_question_NamespaceObservation import NamespaceObservation
class Lookup(SourceFile):
    'Resolve lexical/member names and access in the correct meaningful context.'
    proposed_path = 'src/semantic/lookup.rs'
    interface_purpose = 'Resolve lexical/member names and access in the correct meaningful context.'
    conceptual_inputs = 'query request, definitions, bound namespace and access scope'
    conceptual_outputs = 'typed found/absent/inaccessible/ambiguous/pending outcome'
    owns = 'lookup facts; callers retain occurrence context'
    lifecycle = 'request-local working state over frozen declarations; records typed results by stable handle; no mutable reference escapes request completion'
    forbidden_work = 'visibility bypass by cached success or publisher-side name resolution'
    acceptance_meaning = 'inside/outside private access in both query orders and warm repeats'
    complexity_contract = 'indexed/output-proportional work; R1/R2 where linked; explicit bounds for exceptions'
    interface_detail = 'purpose and conceptual data flow only; exact signatures and layouts remain open'
    status = 'draft file boundary; no implementation or passing test claimed'
    inproposal = InProposal[DraftArchitectureOne]
    uses = Uses[QueryProtocol, DeclarationData, References, Namespaces]
    requires = Requires[LanguageContract, OwnerSeparation, HonestOutcomes]
    hasquestion = HasQuestion[NamespaceObservation]
