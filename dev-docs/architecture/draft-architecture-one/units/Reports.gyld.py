"""Proposed source-file interface responsibility; no Rust file is created."""
from draft_concepts import SourceFile, AcceptanceCase, InProposal, Uses, Requires, HasQuestion
from draft_proposal import DraftArchitectureOne
from draft_unit_Snapshot import Snapshot
from draft_unit_UsageReport import UsageReport
from draft_unit_NamingReport import NamingReport
from draft_unit_Diagnostics import Diagnostics
from draft_req_ConsumerContract import ConsumerContract
from draft_req_HonestOutcomes import HonestOutcomes
from draft_req_ExactValues import ExactValues
from draft_question_PackagingAndErrors import PackagingAndErrors
class Reports(SourceFile):
    'Format typed outcomes and derived reports without defining semantics.'
    proposed_path = 'src/report.rs'
    interface_purpose = 'Format typed outcomes and derived reports without defining semantics.'
    conceptual_inputs = 'snapshot diagnostics, obligations, selection, usage and naming facts'
    conceptual_outputs = 'public report records with passed and complete kept separate'
    owns = 'report-owned serialization; semantic product independent of report JSON'
    lifecycle = 'borrows frozen snapshot; owns derived index/output buffers; cannot mutate semantic product'
    forbidden_work = 'string-based semantic classification or report JSON as authoritative checker data'
    acceptance_meaning = 'stable diagnostic order, exact numbers, honest unsupported/pending flags'
    complexity_contract = 'indexed/output-proportional work; R1/R2 where linked; explicit bounds for exceptions'
    interface_detail = 'purpose and conceptual data flow only; exact signatures and layouts remain open'
    status = 'draft file boundary; no implementation or passing test claimed'
    inproposal = InProposal[DraftArchitectureOne]
    uses = Uses[Snapshot, UsageReport, NamingReport, Diagnostics]
    requires = Requires[ConsumerContract, HonestOutcomes, ExactValues]
    hasquestion = HasQuestion[PackagingAndErrors]
