"""Proposed source-file interface responsibility; no Rust file is created."""
from draft_concepts import SourceFile, AcceptanceCase, InProposal, Uses, Requires, HasQuestion
from draft_proposal import DraftArchitectureOne
from draft_unit_WireSchema import WireSchema
from draft_req_WireIntegrity import WireIntegrity
from draft_req_ExactValues import ExactValues
from draft_question_WireAndIdentity import WireAndIdentity
class WireRecords(SourceFile):
    'Provide generated Rust wire records and codec hooks.'
    proposed_path = 'src/transport/generated.rs'
    interface_purpose = 'Provide generated Rust wire records and codec hooks.'
    conceptual_inputs = 'released Taut compiler plus selected schema'
    conceptual_outputs = 'versioned wire data types and structural codec support'
    owns = 'generated transport storage only'
    lifecycle = 'build-time/generated immutable data definitions; no semantic-session ownership'
    forbidden_work = 'handwritten semantic rules in generated output'
    acceptance_meaning = 'generation reproducible; no source-checkout requirement or hand-edited output'
    complexity_contract = 'indexed/output-proportional work; R1/R2 where linked; explicit bounds for exceptions'
    interface_detail = 'purpose and conceptual data flow only; exact signatures and layouts remain open'
    status = 'draft file boundary; no implementation or passing test claimed'
    inproposal = InProposal[DraftArchitectureOne]
    uses = Uses[WireSchema]
    requires = Requires[WireIntegrity, ExactValues]
    hasquestion = HasQuestion[WireAndIdentity]
    dependency_policy = 'generated Rust only; released Taut tooling is a build dependency, not a runtime Python semantic dependency'
