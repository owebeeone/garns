"""Draft file/interface; rule operations and their ownership, not an implementation."""
from draft_concepts import SourceFile, AcceptanceCase, InProposal, Uses, Requires, HasQuestion
from draft_proposal import DraftArchitectureOne
from draft_unit_Identities import Identities
from draft_unit_References import References
from draft_unit_Evidence import Evidence
from draft_req_LanguageContract import LanguageContract
from draft_req_BoundedWork import BoundedWork
from draft_req_UseProvenance import UseProvenance
from draft_req_HonestOutcomes import HonestOutcomes
from draft_question_UseAndBindingInterface import UseAndBindingInterface
from draft_concepts import OwnsRules
from draft_rule_RuleD6 import RuleD6

class PackData(SourceFile):
    'Represent concrete, dependent-element and unknown-length sequences plus normalized sequence patterns.'
    proposed_path = 'src/model/packs.rs'
    interface_purpose = 'Represent concrete, dependent-element and unknown-length sequences plus normalized sequence patterns.'
    conceptual_inputs = 'formed element handles, fixed pattern prefix and optional trailing capture'
    conceptual_outputs = 'interned pack/sequence handles, shape/length proofs and shared suffix views'
    owns = 'immutable canonical sequences in session arenas; use provenance stored separately'
    forbidden_work = 'unknown length as zero; copied tails; flattening pending elements into concrete values'
    acceptance_meaning = 'empty versus unbound packs, equal repeated captures, shared suffix work and every nested sequence'
    complexity_contract = 'indexed and output-sensitive, including shared suffix/proof storage; no growing-history scans'
    interface_detail = 'One child per primary formal; pack child is one sequence handle. Pattern contains a fixed prefix and at most one tail. Shape facts may be known while element values are pending.'
    status = 'draft; no implementation, accepted signature or executed result'
    inproposal = InProposal[DraftArchitectureOne]
    uses = Uses[Identities, References, Evidence]
    requires = Requires[LanguageContract, BoundedWork, UseProvenance, HonestOutcomes]
    hasquestion = HasQuestion[UseAndBindingInterface]
    lifecycle = 'intern once; suffixes share parent storage; known/pending shape explicit'
    owns_rules = OwnsRules[RuleD6]
