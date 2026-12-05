"""Draft file/interface; rule operations and their ownership, not an implementation."""
from draft_concepts import SourceFile, AcceptanceCase, InProposal, Uses, Requires, HasQuestion
from draft_proposal import DraftArchitectureOne
from draft_unit_QueryProtocol import QueryProtocol
from draft_unit_PackData import PackData
from draft_unit_Types import Types
from draft_unit_Evidence import Evidence
from draft_req_LanguageContract import LanguageContract
from draft_req_BoundedWork import BoundedWork
from draft_req_UseProvenance import UseProvenance
from draft_req_HonestOutcomes import HonestOutcomes
from draft_question_UseAndBindingInterface import UseAndBindingInterface
from draft_concepts import OwnsRules
from draft_rule_RuleD4 import RuleD4

class PatternRelations(SourceFile):
    'Match normalized scalar/sequence patterns, deduce captures and compute subsumption relations.'
    proposed_path = 'src/semantic/patterns.rs'
    interface_purpose = 'Match normalized scalar/sequence patterns, deduce captures and compute subsumption relations.'
    conceptual_inputs = 'candidate pattern, actual sequence, kind domains and deferred value-expression obligations'
    conceptual_outputs = 'capture bindings or mismatch/pending proof; pairwise subsumption result'
    owns = 'candidate-local capture map with rollback; interned patterns and shared sequence views'
    forbidden_work = 'split guessing, declaration-order ranking, guard-strength ranking or capture leakage between candidates'
    acceptance_meaning = 'D4 fixed/tail relation cases, repeated captures, independent tails in nested sequences and mutual ties'
    complexity_contract = 'indexed and output-sensitive, including shared suffix/proof storage; no growing-history scans'
    interface_detail = 'Matching: exact fixed length without a tail; minimum prefix length with a tail. Subsumption follows fixed-prefix/tail inclusion per sequence. Value-expression positions replay after deduction. Duplicate registration and selection equivalence remain separate.'
    status = 'draft; no implementation, accepted signature or executed result'
    inproposal = InProposal[DraftArchitectureOne]
    uses = Uses[QueryProtocol, PackData, Types, Evidence]
    requires = Requires[LanguageContract, BoundedWork, UseProvenance, HonestOutcomes]
    hasquestion = HasQuestion[UseAndBindingInterface]
    lifecycle = 'temporary captures rolled back on failure; successful handles refer to interned sequence terms'
    owns_rules = OwnsRules[RuleD4]
