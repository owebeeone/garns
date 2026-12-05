"""Proposed source-file interface responsibility; no Rust file is created."""
from draft_concepts import SourceFile, AcceptanceCase, InProposal, Uses, Requires, HasQuestion
from draft_proposal import DraftArchitectureOne
from draft_unit_PublicApi import PublicApi
from draft_unit_ReadViews import ReadViews
from draft_unit_Reports import Reports
from draft_unit_Decode import Decode
from draft_unit_Encode import Encode
from draft_req_ConsumerContract import ConsumerContract
from draft_req_InputOnce import InputOnce
from draft_req_FrozenSharing import FrozenSharing
from draft_question_PackagingAndErrors import PackagingAndErrors
from draft_req_RustOnlyEvaluation import RustOnlyEvaluation

class PythonBinding(SourceFile):
    'Adapt loaded syntax, Rust public operations and frozen views to Python.'
    proposed_path = 'bindings/python/src/lib.rs'
    interface_purpose = 'Provide required Python access to Rust parsing/checking/analysis/snapshots and views.'
    conceptual_inputs = 'Python API arguments or already loaded validated syntax'
    conceptual_outputs = 'Python wrappers/results over the Rust-owned product'
    owns = 'FFI wrappers retain shared snapshot owner and validate argument lifetimes'
    lifecycle = 'required Python wrappers retain snapshot owner; no Python semantic state'
    forbidden_work = 'Python semantic evaluator, fallback resolver, Python-oracle comparison tests or per-wrapper graph copies'
    acceptance_meaning = 'native-unavailable actionable; no panic escape; loaded syntax route works without source files'
    complexity_contract = 'indexed/output-proportional work; R1/R2 where linked; explicit bounds for exceptions'
    interface_detail = 'purpose and conceptual data flow only; exact signatures and layouts remain open'
    status = 'draft file boundary; no implementation or passing test claimed'
    inproposal = InProposal[DraftArchitectureOne]
    uses = Uses[PublicApi, ReadViews, Reports, Decode, Encode]
    requires = Requires[ConsumerContract, InputOnce, FrozenSharing, RustOnlyEvaluation]
    hasquestion = HasQuestion[PackagingAndErrors]
    parse_result_policy = 'required Python API wraps native immutable parsed-document and snapshot owners; no default CST copy into mutable dictionaries/lists'
