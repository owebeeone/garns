"""Proposed source-file interface responsibility; no Rust file is created."""
from draft_concepts import SourceFile, AcceptanceCase, InProposal, Uses, Requires, HasQuestion
from draft_proposal import DraftArchitectureOne
from draft_unit_Driver import Driver
from draft_unit_ReadViews import ReadViews
from draft_unit_Diagnostics import Diagnostics
from draft_req_ConsumerContract import ConsumerContract
from draft_req_HonestOutcomes import HonestOutcomes
from draft_question_PackagingAndErrors import PackagingAndErrors
from draft_req_RustOnlyEvaluation import RustOnlyEvaluation

class PublicApi(SourceFile):
    'Expose Rust parse/check/analyze/snapshot operations and read-only handles.'
    proposed_path = 'src/lib.rs'
    interface_purpose = 'Expose Rust parse/check/analyze/snapshot operations and read-only handles.'
    conceptual_inputs = 'owned sources or validated syntax plus options'
    conceptual_outputs = 'explicit result, diagnostics and optional frozen snapshot'
    owns = 'public result lifetimes; caller owns returned snapshot'
    lifecycle = 'request-local working state over frozen declarations; records typed results by stable handle; no mutable reference escapes request completion'
    forbidden_work = 'semantic rules, implicit filesystem rereads and hidden Python fallback'
    acceptance_meaning = 'public Rust calls exercise same contract as driver'
    complexity_contract = 'indexed/output-proportional work; R1/R2 where linked; explicit bounds for exceptions'
    interface_detail = 'purpose and conceptual data flow only; exact signatures and layouts remain open'
    status = 'draft file boundary; no implementation or passing test claimed'
    inproposal = InProposal[DraftArchitectureOne]
    uses = Uses[Driver, ReadViews, Diagnostics]
    requires = Requires[ConsumerContract, HonestOutcomes, RustOnlyEvaluation]
    hasquestion = HasQuestion[PackagingAndErrors]
