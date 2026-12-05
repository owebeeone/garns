"""Draft file/interface; rule operations and their ownership, not an implementation."""
from draft_concepts import SourceFile, AcceptanceCase, InProposal, Uses, Requires, HasQuestion
from draft_proposal import DraftArchitectureOne
from draft_unit_QueryProtocol import QueryProtocol
from draft_unit_Evidence import Evidence
from draft_unit_Outcomes import Outcomes
from draft_unit_Types import Types
from draft_req_LanguageContract import LanguageContract
from draft_req_BoundedWork import BoundedWork
from draft_req_UseProvenance import UseProvenance
from draft_req_HonestOutcomes import HonestOutcomes
from draft_question_UseAndBindingInterface import UseAndBindingInterface
from draft_concepts import OwnsRules
from draft_rule_RuleD8 import RuleD8

from draft_rule_RuleH1 import RuleH1

from draft_rule_RuleCausalLedger import RuleCausalLedger

class CausalAdmission(SourceFile):
    'Apply one hard-versus-soft procedure for formed arguments, family admission and candidate/probe boundaries.'
    proposed_path = 'src/semantic/admission.rs'
    interface_purpose = 'Apply one hard-versus-soft procedure for formed arguments, family admission and candidate/probe boundaries.'
    conceptual_inputs = 'decisive property evidence, boundary role, substituted-input ownership and all contradiction facts'
    conceptual_outputs = 'hard failure, admissible rejection or pending with structured proof'
    owns = 'caller-relative proof projection; shared producer results never include caller permission'
    forbidden_work = 'union all causes, retain one zip witness, soften from unused arguments or retry a selected inner family'
    acceptance_meaning = 'independent fixed contradictions, alias transparency, non-alias body barriers, cold/warm query orders'
    complexity_contract = 'indexed and output-sensitive, including shared suffix/proof storage; no growing-history scans'
    interface_detail = 'Kind, nominal constraint and family checks consume existing formed identities. Only a genuine dependency on the current input permits rejection. Unsupported checks stay explicit; selected body barriers and transparent aliases keep their declared roles.'
    status = 'draft; no implementation, accepted signature or executed result'
    inproposal = InProposal[DraftArchitectureOne]
    uses = Uses[QueryProtocol, Evidence, Outcomes, Types]
    requires = Requires[LanguageContract, BoundedWork, UseProvenance, HonestOutcomes]
    hasquestion = HasQuestion[UseAndBindingInterface]
    lifecycle = 'project shared proofs with caller-local permission; never rewrite cached producer evidence'
    owns_rules = OwnsRules[RuleD8, RuleH1, RuleCausalLedger]
