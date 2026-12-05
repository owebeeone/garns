"""Draft file/interface; rule operations and their ownership, not an implementation."""
from draft_concepts import SourceFile, AcceptanceCase, InProposal, Uses, Requires, HasQuestion
from draft_proposal import DraftArchitectureOne
from draft_unit_Indexing import Indexing
from draft_unit_Constants import Constants
from draft_unit_PackExpansion import PackExpansion
from draft_req_LanguageContract import LanguageContract
from draft_req_BoundedWork import BoundedWork
from draft_req_UseProvenance import UseProvenance
from draft_req_HonestOutcomes import HonestOutcomes
from draft_req_ExactValues import ExactValues
from draft_question_LanguageCoverage import LanguageCoverage
from draft_concepts import TestsRules
from draft_rule_RuleD5 import RuleD5

from draft_rule_RuleH3 import RuleH3

from draft_rule_RuleH6 import RuleH6

from draft_concepts import Assesses
from draft_boundary_IndexResult import IndexResult
from draft_boundary_SequenceProduction import SequenceProduction

class IndexContractTests(AcceptanceCase):
    'Assert pack indexing, constant-list indexing and receiver classification.'
    proposed_path = 'tests/contracts/indexing.rs'
    interface_purpose = 'Assert pack indexing, constant-list indexing and receiver classification.'
    conceptual_inputs = 'boundary/empty/pending receiver cases in every admitted expression purpose'
    conceptual_outputs = 'independent expected values, references and diagnostic locations'
    owns = 'isolated fixtures'
    forbidden_work = 'testing list indexing only inside packs'
    acceptance_meaning = 'D1/D5/H3/H6 across value arguments, guards, concepts and expansions'
    complexity_contract = 'indexed and output-sensitive, including shared suffix/proof storage; no growing-history scans'
    interface_detail = 'Explicit E_PACK_INDEX versus E_INDEX_TYPE/E_INDEX_EMPTY/E_CONSTANT_INVALID_VALUE controls; no Python evaluator oracle.'
    status = 'draft; no implementation, accepted signature or executed result'
    inproposal = InProposal[DraftArchitectureOne]
    uses = Uses[Indexing, Constants, PackExpansion]
    requires = Requires[LanguageContract, BoundedWork, UseProvenance, HonestOutcomes, ExactValues]
    hasquestion = HasQuestion[LanguageCoverage]
    lifecycle = 'test-owned input/expected fixtures; consumes immutable observations and records evidence, not program state'
    tests_rules = TestsRules[RuleD5, RuleH3, RuleH6]
    assesses = Assesses[IndexResult, SequenceProduction]
