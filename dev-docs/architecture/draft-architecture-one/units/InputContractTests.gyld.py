"""Proposed source-file interface responsibility; no Rust file is created."""
from draft_concepts import SourceFile, AcceptanceCase, InProposal, Uses, Requires, HasQuestion
from draft_proposal import DraftArchitectureOne
from draft_unit_Sources import Sources
from draft_unit_Syntax import Syntax
from draft_unit_Imports import Imports
from draft_req_InputOnce import InputOnce
from draft_req_DepthAndRecovery import DepthAndRecovery
from draft_question_LanguageCoverage import LanguageCoverage
from draft_concepts import Assesses
from draft_boundary_AdmittedInput import AdmittedInput
from draft_boundary_DefinitionInventory import DefinitionInventory

class InputContractTests(AcceptanceCase):
    'Execute contract assertions: parsed/supplied syntax, import path and duplicate-file controls'
    proposed_path = 'tests/contracts/input.rs'
    interface_purpose = 'Execute contract assertions: parsed/supplied syntax, import path and duplicate-file controls'
    conceptual_inputs = 'synthetic source/supplied syntax plus required boundary scenarios'
    conceptual_outputs = 'independent assertions and attributed pass/fail evidence'
    owns = 'isolated test fixtures and measured work observations'
    lifecycle = 'test-owned input/expected fixtures; consumes immutable observations and records evidence, not program state'
    forbidden_work = 'regeneration as semantic acceptance, private examples or passing claims without execution'
    acceptance_meaning = 'parsed/supplied syntax, import path and duplicate-file controls'
    complexity_contract = 'indexed/output-proportional work; R1/R2 where linked; explicit bounds for exceptions'
    interface_detail = 'purpose and conceptual data flow only; exact signatures and layouts remain open'
    status = 'draft file boundary; no implementation or passing test claimed'
    inproposal = InProposal[DraftArchitectureOne]
    uses = Uses[Sources, Syntax, Imports]
    requires = Requires[InputOnce, DepthAndRecovery]
    hasquestion = HasQuestion[LanguageCoverage]
    assesses = Assesses[AdmittedInput, DefinitionInventory]
