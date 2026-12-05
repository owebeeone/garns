"""Proposed source-file interface responsibility; no Rust file is created."""
from draft_concepts import SourceFile, AcceptanceCase, InProposal, Uses, Requires, HasQuestion
from draft_proposal import DraftArchitectureOne
from draft_unit_ExpressionChecker import ExpressionChecker
from draft_unit_TypeChecker import TypeChecker
from draft_unit_Constants import Constants
from draft_req_LanguageContract import LanguageContract
from draft_req_ExactValues import ExactValues
from draft_req_SingleAuthority import SingleAuthority
from draft_question_LanguageCoverage import LanguageCoverage
from draft_concepts import Assesses
from draft_boundary_CheckedRuntime import CheckedRuntime
from draft_boundary_CausalFailure import CausalFailure

class ExpressionContractTests(AcceptanceCase):
    'Execute contract assertions: types, methods, helpers, raw/exact literals and no-value observations'
    proposed_path = 'tests/contracts/expressions.rs'
    interface_purpose = 'Execute contract assertions: types, methods, helpers, raw/exact literals and no-value observations'
    conceptual_inputs = 'synthetic source/supplied syntax plus required boundary scenarios'
    conceptual_outputs = 'independent assertions and attributed pass/fail evidence'
    owns = 'isolated test fixtures and measured work observations'
    lifecycle = 'test-owned input/expected fixtures; consumes immutable observations and records evidence, not program state'
    forbidden_work = 'regeneration as semantic acceptance, private examples or passing claims without execution'
    acceptance_meaning = 'types, methods, helpers, raw/exact literals and no-value observations'
    complexity_contract = 'indexed/output-proportional work; R1/R2 where linked; explicit bounds for exceptions'
    interface_detail = 'purpose and conceptual data flow only; exact signatures and layouts remain open'
    status = 'draft file boundary; no implementation or passing test claimed'
    inproposal = InProposal[DraftArchitectureOne]
    uses = Uses[ExpressionChecker, TypeChecker, Constants]
    requires = Requires[LanguageContract, ExactValues, SingleAuthority]
    hasquestion = HasQuestion[LanguageCoverage]
    assesses = Assesses[CheckedRuntime, CausalFailure]
