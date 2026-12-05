"""Proposed source-file interface responsibility; no Rust file is created."""
from draft_concepts import SourceFile, AcceptanceCase, InProposal, Uses, Requires, HasQuestion
from draft_proposal import DraftArchitectureOne
from draft_unit_References import References
from draft_unit_Values import Values
from draft_unit_Syntax import Syntax
from draft_req_UseProvenance import UseProvenance
from draft_req_BoundedWork import BoundedWork
from draft_req_FrozenSharing import FrozenSharing
from draft_question_UseAndBindingInterface import UseAndBindingInterface
class UseRecords(SourceFile):
    'Store compact per-occurrence argument, default and forwarding receipts.'
    proposed_path = 'src/model/uses.rs'
    interface_purpose = 'Store compact per-occurrence argument, default and forwarding receipts.'
    conceptual_inputs = 'source occurrence, canonical reference, formal associations and child uses'
    conceptual_outputs = 'use handles carrying origin without changing semantic identity'
    owns = 'append-only use arena; explicit parent/child links and shared payload handles'
    lifecycle = 'append exact occurrence associations; canonical payload remains shared; freeze at session finish'
    forbidden_work = 'event-history search or copied declaration metadata as origin storage'
    acceptance_meaning = 'nested equal applications share meaning while origins and formal slots differ'
    complexity_contract = 'indexed/output-proportional work; R1/R2 where linked; explicit bounds for exceptions'
    interface_detail = 'purpose and conceptual data flow only; exact signatures and layouts remain open'
    status = 'draft file boundary; no implementation or passing test claimed'
    inproposal = InProposal[DraftArchitectureOne]
    uses = Uses[References, Values, Syntax]
    requires = Requires[UseProvenance, BoundedWork, FrozenSharing]
    hasquestion = HasQuestion[UseAndBindingInterface]
