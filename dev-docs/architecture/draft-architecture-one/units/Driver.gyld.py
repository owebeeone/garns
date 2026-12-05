"""Proposed source-file interface responsibility; no Rust file is created."""
from draft_concepts import SourceFile, AcceptanceCase, InProposal, Uses, Requires, HasQuestion
from draft_proposal import DraftArchitectureOne
from draft_unit_Collect import Collect
from draft_unit_Dispatch import Dispatch
from draft_unit_ProgramBuilder import ProgramBuilder
from draft_unit_Snapshot import Snapshot
from draft_req_HonestOutcomes import HonestOutcomes
from draft_req_SingleAuthority import SingleAuthority
from draft_req_InputOnce import InputOnce
from draft_question_DemandProfiles import DemandProfiles
from draft_question_StorageAndBorrowing import StorageAndBorrowing
from draft_req_RustOnlyEvaluation import RustOnlyEvaluation

class Driver(SourceFile):
    'Apply explicit parse/check/analyze/publish demand profiles and assemble required closure.'
    proposed_path = 'src/driver.rs'
    interface_purpose = 'Apply explicit parse/check/analyze/publish demand profiles and assemble required closure.'
    conceptual_inputs = 'loaded input, root demands, options and requested observations'
    conceptual_outputs = 'checked program with per-root completion/failure and required observations'
    owns = 'semantic session and query engine lifecycle'
    lifecycle = 'request-local working state over frozen declarations; records typed results by stable handle; no mutable reference escapes request completion'
    forbidden_work = 'serializer-selected roots, full language eager expansion or per-root state losing selection context'
    acceptance_meaning = 'mixed success/failure/pending roots; selected inheritance facts; no invented worlds'
    complexity_contract = 'indexed/output-proportional work; R1/R2 where linked; explicit bounds for exceptions'
    interface_detail = 'purpose and conceptual data flow only; exact signatures and layouts remain open'
    status = 'draft file boundary; no implementation or passing test claimed'
    inproposal = InProposal[DraftArchitectureOne]
    uses = Uses[Collect, Dispatch, ProgramBuilder, Snapshot]
    requires = Requires[HonestOutcomes, SingleAuthority, InputOnce, RustOnlyEvaluation]
    hasquestion = HasQuestion[DemandProfiles, StorageAndBorrowing]
