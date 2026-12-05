"""Draft file/interface; rule operations and their ownership, not an implementation."""
from draft_concepts import SourceFile, AcceptanceCase, InProposal, Uses, Requires, HasQuestion
from draft_proposal import DraftArchitectureOne
from draft_unit_QueryProtocol import QueryProtocol
from draft_unit_PackData import PackData
from draft_unit_Values import Values
from draft_unit_UseRecords import UseRecords
from draft_req_LanguageContract import LanguageContract
from draft_req_BoundedWork import BoundedWork
from draft_req_UseProvenance import UseProvenance
from draft_req_HonestOutcomes import HonestOutcomes
from draft_req_ExactValues import ExactValues
from draft_concepts import OwnsRules
from draft_rule_RuleD5 import RuleD5

from draft_rule_RuleH6 import RuleH6

class Indexing(SourceFile):
    'Dispatch bracket/index operations by receiver kind and preserve pack versus constant-list rules.'
    proposed_path = 'src/semantic/indexing.rs'
    interface_purpose = 'Dispatch bracket/index operations by receiver kind and preserve pack versus constant-list rules.'
    conceptual_inputs = 'formed receiver and index under argument/constant context'
    conceptual_outputs = 'selected existing element/use handle or exact dependent/typed error'
    owns = 'query result and evidence; sequence/value storage remains canonical'
    forbidden_work = 'one pack-only constant evaluator, negative indexing shortcuts or runtime execution during argument classification'
    acceptance_meaning = 'D5 pack and H6 list boundaries, empty bracket error, pending receiver and language-wide constant contexts'
    complexity_contract = 'indexed and output-sensitive, including shared suffix/proof storage; no growing-history scans'
    interface_detail = 'Families route to application; packs use pack-index semantics; constant lists use constant indexing; runtime indexable values remain runtime. Noninteger/out-of-range/empty errors retain their distinct codes and positions.'
    status = 'draft; no implementation, accepted signature or executed result'
    inproposal = InProposal[DraftArchitectureOne]
    uses = Uses[QueryProtocol, PackData, Values, UseRecords]
    requires = Requires[LanguageContract, BoundedWork, UseProvenance, HonestOutcomes, ExactValues]
    lifecycle = 'request-local working state over frozen declarations; records typed results by stable handle; no mutable reference escapes request completion'
    owns_rules = OwnsRules[RuleD5, RuleH6]
