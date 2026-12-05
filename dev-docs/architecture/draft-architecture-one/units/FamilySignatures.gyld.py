"""Draft file/interface; rule operations and their ownership, not an implementation."""
from draft_concepts import SourceFile, AcceptanceCase, InProposal, Uses, Requires, HasQuestion
from draft_proposal import DraftArchitectureOne
from draft_unit_QueryProtocol import QueryProtocol
from draft_unit_PackData import PackData
from draft_unit_PatternRelations import PatternRelations
from draft_unit_Evidence import Evidence
from draft_req_LanguageContract import LanguageContract
from draft_req_BoundedWork import BoundedWork
from draft_req_UseProvenance import UseProvenance
from draft_req_HonestOutcomes import HonestOutcomes
from draft_question_UseAndBindingInterface import UseAndBindingInterface
from draft_concepts import OwnsRules
from draft_rule_RuleH2 import RuleH2

class FamilySignatures(SourceFile):
    'Check family satisfies signature, complete formal-family applications and order family patterns.'
    proposed_path = 'src/semantic/families.rs'
    interface_purpose = 'Check family satisfies signature, complete formal-family applications and order family patterns.'
    conceptual_inputs = 'supplied family/signature, formal signature, positional arguments and actual dependency facts'
    conceptual_outputs = 'satisfaction witness or precise failed/dependent rule; formal-default completed arguments'
    owns = 'signature proof cache keyed by canonical signatures; occurrence completion receipt separate'
    forbidden_work = 'supplied-family defaults replacing formal defaults; unconstrained logical-equivalence invention or runtime probing'
    acceptance_meaning = 'H2 length/default/kind/constraint table, reversed nested signatures, family-pattern order and equivalent-signature ties'
    complexity_contract = 'indexed and output-sensitive, including shared suffix/proof storage; no growing-history scans'
    interface_detail = 'Satisfaction checks accepted argument-list inclusion: length domains, kinds, conservative constraint identity and reversed nested-family relation. Completion uses formal signature defaults before applying supplied family; pending shape delays only genuinely undecidable checks.'
    status = 'draft; no implementation, accepted signature or executed result'
    inproposal = InProposal[DraftArchitectureOne]
    uses = Uses[QueryProtocol, PackData, PatternRelations, Evidence]
    requires = Requires[LanguageContract, BoundedWork, UseProvenance, HonestOutcomes]
    hasquestion = HasQuestion[UseAndBindingInterface]
    lifecycle = 'request-local working state over frozen declarations; records typed results by stable handle; no mutable reference escapes request completion'
    owns_rules = OwnsRules[RuleH2]
