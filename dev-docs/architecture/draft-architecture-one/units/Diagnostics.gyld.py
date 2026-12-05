"""Proposed source-file interface responsibility; no Rust file is created."""
from draft_concepts import SourceFile, AcceptanceCase, InProposal, Uses, Requires, HasQuestion
from draft_proposal import DraftArchitectureOne
from draft_req_HonestOutcomes import HonestOutcomes
from draft_req_DepthAndRecovery import DepthAndRecovery
from draft_req_DeterministicIdentity import DeterministicIdentity
from draft_question_PackagingAndErrors import PackagingAndErrors
from draft_concepts import OwnsRules
from draft_rule_RuleDiagnostics import RuleDiagnostics

class Diagnostics(SourceFile):
    'Represent positioned diagnostic evidence and format it deterministically at outer boundaries.'
    proposed_path = 'src/diagnostics.rs'
    interface_purpose = 'Represent positioned diagnostic evidence and format it deterministically at outer boundaries.'
    conceptual_inputs = 'typed failure codes, source spans and related evidence'
    conceptual_outputs = 'owned diagnostics with stable ordering and context'
    owns = 'diagnostic records referencing source-map identity'
    lifecycle = 'request-local working state over frozen declarations; records typed results by stable handle; no mutable reference escapes request completion'
    forbidden_work = 'choosing semantic outcomes from formatted messages'
    acceptance_meaning = 'causal permissions, source positions, nested related evidence and stable ordering'
    complexity_contract = 'indexed/output-proportional work; R1/R2 where linked; explicit bounds for exceptions'
    interface_detail = 'purpose and conceptual data flow only; exact signatures and layouts remain open'
    status = 'draft file boundary; no implementation or passing test claimed'
    inproposal = InProposal[DraftArchitectureOne]
    requires = Requires[HonestOutcomes, DepthAndRecovery, DeterministicIdentity]
    hasquestion = HasQuestion[PackagingAndErrors]
    owns_rules = OwnsRules[RuleDiagnostics]
    required_codes = 'E_PACK_POSITION, E_PACK_MULTIPLE, E_PACK_PUBLIC, E_PACK_UNEXPANDED, E_EXPANSION_NOT_PACK, E_PACK_NESTED_EXPANSION, E_PACK_EXPANSION_CONTEXT, E_PACK_PATTERN, E_PACK_LENGTH_MISMATCH, E_PACK_ELEMENT_RUNTIME, E_PACK_ELEMENT_UNTYPED, E_PACK_INDEX, E_INDEX_EMPTY; reused E_ARITY/E_ARGUMENT_KIND/E_CONSTRAINT/E_FAMILY_SIGNATURE/E_NO_SPECIALIZATION/E_SPECIALIZATION_AMBIGUOUS/E_TEMPLATE_REQUIREMENT/E_INDEX_TYPE/E_CONSTANT_INVALID_VALUE and positioned cycle/depth codes'
