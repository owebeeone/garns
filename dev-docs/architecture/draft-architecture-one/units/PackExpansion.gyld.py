"""Draft file/interface; rule operations and their ownership, not an implementation."""
from draft_concepts import SourceFile, AcceptanceCase, InProposal, Uses, Requires, HasQuestion
from draft_proposal import DraftArchitectureOne
from draft_unit_QueryProtocol import QueryProtocol
from draft_unit_PackData import PackData
from draft_unit_UseRecords import UseRecords
from draft_unit_Evidence import Evidence
from draft_req_LanguageContract import LanguageContract
from draft_req_BoundedWork import BoundedWork
from draft_req_UseProvenance import UseProvenance
from draft_req_HonestOutcomes import HonestOutcomes
from draft_question_UseAndBindingInterface import UseAndBindingInterface
from draft_concepts import OwnsRules
from draft_rule_RuleD3 import RuleD3

from draft_rule_RuleH3 import RuleH3

class PackExpansion(SourceFile):
    'Form/classify pack actuals and perform forwarding, elementwise substitution, zip and concatenation.'
    proposed_path = 'src/semantic/expansion.rs'
    interface_purpose = 'Form/classify pack actuals and perform forwarding, elementwise substitution, zip and concatenation.'
    conceptual_inputs = 'receiver category, argument-purpose syntax and already formed pack/use handles'
    conceptual_outputs = 'ordered actual sequence or dependent/failure outcome with all decisive length proofs'
    owns = 'expansion request state; canonical elements reused with per-use receipts'
    forbidden_work = 'reparse names; execute runtime expressions; auto-apply captured families; wait when known lengths already contradict'
    acceptance_meaning = 'D3 zip mismatch with unknown sibling; no inner/outer double expansion; every H5 entry kind'
    complexity_contract = 'indexed and output-sensitive, including shared suffix/proof storage; no growing-history scans'
    interface_detail = 'Receiver dispatch determines application versus indexing. Capture classifies once; consuming a pack element never re-forms it. Several expansions concatenate; nested sequence matching is not elementwise expansion.'
    status = 'draft; no implementation, accepted signature or executed result'
    inproposal = InProposal[DraftArchitectureOne]
    uses = Uses[QueryProtocol, PackData, UseRecords, Evidence]
    requires = Requires[LanguageContract, BoundedWork, UseProvenance, HonestOutcomes]
    hasquestion = HasQuestion[UseAndBindingInterface]
    lifecycle = 'request-local working state over frozen declarations; records typed results by stable handle; no mutable reference escapes request completion'
    owns_rules = OwnsRules[RuleD3, RuleH3]
