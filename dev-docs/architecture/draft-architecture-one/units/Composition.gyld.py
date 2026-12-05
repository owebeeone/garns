"""Proposed source-file interface responsibility; no Rust file is created."""
from draft_concepts import SourceFile, AcceptanceCase, InProposal, Uses, Requires, HasQuestion
from draft_proposal import DraftArchitectureOne
from draft_unit_QueryProtocol import QueryProtocol
from draft_unit_References import References
from draft_unit_DeclarationData import DeclarationData
from draft_unit_Namespaces import Namespaces
from draft_req_LanguageContract import LanguageContract
from draft_req_OwnerSeparation import OwnerSeparation
from draft_req_HonestOutcomes import HonestOutcomes
from draft_question_NamespaceObservation import NamespaceObservation
class Composition(SourceFile):
    'Form component instances, bound bases, shared providers and namespace views.'
    proposed_path = 'src/semantic/composition.rs'
    interface_purpose = 'Form component instances, bound bases, shared providers and namespace views.'
    conceptual_inputs = 'selected application, instance parent and composition clauses'
    conceptual_outputs = 'actual instance/provider edges, contextual member facts and namespace status'
    owns = 'instance arena; declaration owner/provider/role remain separate'
    lifecycle = 'request-local working state over frozen declarations; records typed results by stable handle; no mutable reference escapes request completion'
    forbidden_work = 'copying member declarations into every instance or guessing owners from paths'
    acceptance_meaning = 'same-provider diamond, distinct providers, named bases, protected/private pending edges'
    complexity_contract = 'indexed/output-proportional work; R1/R2 where linked; explicit bounds for exceptions'
    interface_detail = 'purpose and conceptual data flow only; exact signatures and layouts remain open'
    status = 'draft file boundary; no implementation or passing test claimed'
    inproposal = InProposal[DraftArchitectureOne]
    uses = Uses[QueryProtocol, References, DeclarationData, Namespaces]
    requires = Requires[LanguageContract, OwnerSeparation, HonestOutcomes]
    hasquestion = HasQuestion[NamespaceObservation]
