"""Proposed source-file interface responsibility; no Rust file is created."""
from draft_concepts import SourceFile, AcceptanceCase, InProposal, Uses, Requires, HasQuestion
from draft_proposal import DraftArchitectureOne
from draft_unit_QueryProtocol import QueryProtocol
from draft_unit_UseRecords import UseRecords
from draft_unit_Evidence import Evidence
from draft_unit_Types import Types
from draft_req_LanguageContract import LanguageContract
from draft_req_UseProvenance import UseProvenance
from draft_req_BoundedWork import BoundedWork
from draft_question_UseAndBindingInterface import UseAndBindingInterface
from draft_concepts import OwnsRules
from draft_rule_RuleD2 import RuleD2

from draft_rule_RuleD7 import RuleD7

class Binding(SourceFile):
    'Associate supplied/defaulted/deduced arguments with actual formal identities.'
    proposed_path = 'src/semantic/binding.rs'
    interface_purpose = 'Bind fixed positional arguments/defaults and one trailing pack; request formation, family satisfaction and causal admission from their sole owners.'
    conceptual_inputs = 'family/formals, argument terms and occurrence associations'
    conceptual_outputs = 'canonical environment/application inputs plus separate binding-use receipt'
    owns = 'interned bindings; source-use record refers to actual supplied/default operation'
    lifecycle = 'query-local formation/receipt state; immutable canonical bindings and per-use receipts recorded separately'
    forbidden_work = 'universal formal/actual zipping or copying an outer environment per use'
    acceptance_meaning = 'positional/defaulted/forwarded packs, equal values in distinct slots, unresolved packs'
    complexity_contract = 'indexed/output-proportional work; R1/R2 where linked; explicit bounds for exceptions'
    interface_detail = 'One binding per primary formal including one PackData entry. Scalar auto-application and consuming already formed pack elements remain distinct H1 operations.'
    status = 'draft file boundary; no implementation or passing test claimed'
    inproposal = InProposal[DraftArchitectureOne]
    uses = Uses[QueryProtocol, UseRecords, Evidence, Types]
    requires = Requires[LanguageContract, UseProvenance, BoundedWork]
    hasquestion = HasQuestion[UseAndBindingInterface]
    owns_rules = OwnsRules[RuleD2, RuleD7]
