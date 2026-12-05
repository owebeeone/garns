"""Draft file/interface; rule operations and their ownership, not an implementation."""
from draft_concepts import SourceFile, AcceptanceCase, InProposal, Uses, Requires, HasQuestion
from draft_proposal import DraftArchitectureOne
from draft_unit_PublicApi import PublicApi
from draft_unit_Reports import Reports
from draft_unit_Diagnostics import Diagnostics
from draft_unit_PythonBinding import PythonBinding
from draft_req_LanguageContract import LanguageContract
from draft_req_ConsumerContract import ConsumerContract
from draft_req_AcceptanceBeforeCompletion import AcceptanceBeforeCompletion
from draft_question_LanguageCoverage import LanguageCoverage
from draft_concepts import TestsRules
from draft_rule_RuleDiagnostics import RuleDiagnostics

from draft_req_RustOnlyEvaluation import RustOnlyEvaluation

from draft_concepts import Assesses
from draft_boundary_PublicReports import PublicReports

class CompatibilityTests(AcceptanceCase):
    'Pin required language outcomes, public reports and exact diagnostics without a Python evaluator oracle.'
    proposed_path = 'tests/contracts/compatibility.rs'
    interface_purpose = 'Pin required language outcomes, public reports and exact diagnostics without a Python evaluator oracle.'
    conceptual_inputs = 'versioned synthetic programs and independently adjudicated expected observations'
    conceptual_outputs = 'stable required outcomes, exception ledger and diagnostic code/position/order assertions'
    owns = 'expected contract corpus, not generated current-result truth'
    forbidden_work = 'running or maintaining the Python probe evaluator as reference baseline'
    acceptance_meaning = 'existing admitted language plus owner-approved corrections, including actual required Python access'
    complexity_contract = 'indexed and output-sensitive, including shared suffix/proof storage; no growing-history scans'
    interface_detail = 'R3 semantic preservation remains; its old Python-comparison method is superseded by owner clarification. Changed expectations require rule/owner evidence, never automatic baseline refresh.'
    status = 'draft; no implementation, accepted signature or executed result'
    inproposal = InProposal[DraftArchitectureOne]
    uses = Uses[PublicApi, Reports, Diagnostics, PythonBinding]
    requires = Requires[LanguageContract, ConsumerContract, AcceptanceBeforeCompletion, RustOnlyEvaluation]
    hasquestion = HasQuestion[LanguageCoverage]
    lifecycle = 'test-owned input/expected fixtures; consumes immutable observations and records evidence, not program state'
    tests_rules = TestsRules[RuleDiagnostics]
    assesses = Assesses[PublicReports]
