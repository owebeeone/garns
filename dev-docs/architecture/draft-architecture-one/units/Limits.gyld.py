"""Proposed source-file interface responsibility; no Rust file is created."""
from draft_concepts import SourceFile, AcceptanceCase, InProposal, Uses, Requires, HasQuestion
from draft_proposal import DraftArchitectureOne
from draft_unit_Diagnostics import Diagnostics
from draft_req_DepthAndRecovery import DepthAndRecovery
from draft_question_DepthMechanism import DepthMechanism
from draft_concepts import OwnsRules
from draft_rule_RuleH4 import RuleH4

class Limits(SourceFile):
    'Apply validated depth/resource policy and safe execution boundaries.'
    proposed_path = 'src/query/limits.rs'
    interface_purpose = 'Apply validated depth/resource policy and safe execution boundaries.'
    conceptual_inputs = 'user limits, semantic depth transitions and platform execution capability'
    conceptual_outputs = 'budget diagnostics or safe execution permit'
    owns = 'per-session counters and scoped worker resources'
    lifecycle = 'request-local working state over frozen declarations; records typed results by stable handle; no mutable reference escapes request completion'
    forbidden_work = 'silently reducing required depth, unchecked recursion or panics escaping FFI'
    acceptance_meaning = 'all recursion paths, sibling recovery and worker-spawn failure controls'
    complexity_contract = 'indexed/output-proportional work; R1/R2 where linked; explicit bounds for exceptions'
    interface_detail = 'purpose and conceptual data flow only; exact signatures and layouts remain open'
    status = 'draft file boundary; no implementation or passing test claimed'
    inproposal = InProposal[DraftArchitectureOne]
    uses = Uses[Diagnostics]
    requires = Requires[DepthAndRecovery]
    hasquestion = HasQuestion[DepthMechanism]
    owns_rules = OwnsRules[RuleH4]
