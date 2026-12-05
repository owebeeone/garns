"""Proposed source-file interface responsibility; no Rust file is created."""
from draft_concepts import SourceFile, AcceptanceCase, InProposal, Uses, Requires, HasQuestion
from draft_proposal import DraftArchitectureOne
from draft_unit_Identities import Identities
from draft_unit_Types import Types
from draft_req_ExactValues import ExactValues
from draft_req_BoundedWork import BoundedWork
class Values(SourceFile):
    'Represent exact semantic constants independently from raw literal observations.'
    proposed_path = 'src/model/values.rs'
    interface_purpose = 'Represent exact semantic constants independently from raw literal observations.'
    conceptual_inputs = 'admitted typed values and literal payloads'
    conceptual_outputs = 'exact value handles and canonical equality'
    owns = 'value interner; raw spelling remains a source-use observation'
    lifecycle = 'canonical immutable records allocated through ProgramBuilder; indexes mutable only inside the owning session'
    forbidden_work = 'float conversion of exact numbers or invented value kinds'
    acceptance_meaning = 'large integers/decimals, false/zero/null remain precise and distinct'
    complexity_contract = 'indexed/output-proportional work; R1/R2 where linked; explicit bounds for exceptions'
    interface_detail = 'purpose and conceptual data flow only; exact signatures and layouts remain open'
    status = 'draft file boundary; no implementation or passing test claimed'
    inproposal = InProposal[DraftArchitectureOne]
    uses = Uses[Identities, Types]
    requires = Requires[ExactValues, BoundedWork]
