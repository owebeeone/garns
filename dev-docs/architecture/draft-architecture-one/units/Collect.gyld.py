"""Proposed source-file interface responsibility; no Rust file is created."""
from draft_concepts import SourceFile, AcceptanceCase, InProposal, Uses, Requires, HasQuestion
from draft_proposal import DraftArchitectureOne
from draft_unit_Imports import Imports
from draft_unit_DeclarationData import DeclarationData
from draft_unit_Diagnostics import Diagnostics
from draft_req_LanguageContract import LanguageContract
from draft_req_InputOnce import InputOnce
from draft_req_OwnerSeparation import OwnerSeparation
class Collect(SourceFile):
    'Collect declarations/scopes/formals and implicit language-defined members.'
    proposed_path = 'src/collect.rs'
    interface_purpose = 'Collect declarations/scopes/formals and implicit language-defined members.'
    conceptual_inputs = 'admitted syntax and linked imports'
    conceptual_outputs = 'indexed definition inventory and collection diagnostics'
    owns = 'exclusive definition builder before semantic queries'
    lifecycle = 'request-local working state over frozen declarations; records typed results by stable handle; no mutable reference escapes request completion'
    forbidden_work = 'binding applications or evaluating runtime expressions'
    acceptance_meaning = 'duplicate declarations/imported names and implicit resource keys are explicit'
    complexity_contract = 'indexed/output-proportional work; R1/R2 where linked; explicit bounds for exceptions'
    interface_detail = 'purpose and conceptual data flow only; exact signatures and layouts remain open'
    status = 'draft file boundary; no implementation or passing test claimed'
    inproposal = InProposal[DraftArchitectureOne]
    uses = Uses[Imports, DeclarationData, Diagnostics]
    requires = Requires[LanguageContract, InputOnce, OwnerSeparation]
