"""Proposed source-file interface responsibility; no Rust file is created."""
from draft_concepts import SourceFile, AcceptanceCase, InProposal, Uses, Requires, HasQuestion
from draft_proposal import DraftArchitectureOne
from draft_unit_QueryProtocol import QueryProtocol
from draft_unit_Values import Values
from draft_unit_Evidence import Evidence
from draft_req_LanguageContract import LanguageContract
from draft_req_ExactValues import ExactValues
from draft_req_DepthAndRecovery import DepthAndRecovery
class Constants(SourceFile):
    'Evaluate admitted compile-time expressions under declared semantic context.'
    proposed_path = 'src/semantic/constants.rs'
    interface_purpose = 'Evaluate admitted compile-time expressions under declared semantic context.'
    conceptual_inputs = 'checked constant operations, arguments and budget'
    conceptual_outputs = 'exact constant or dependent/failure/unsupported outcome'
    owns = 'value handles and shared evidence; controlled speculative effects'
    lifecycle = 'request-local working state over frozen declarations; records typed results by stable handle; no mutable reference escapes request completion'
    forbidden_work = 'evaluating runtime queries or fallback computation in serialization'
    acceptance_meaning = 'constant cycles, exact arithmetic, supported pack operations and safe depth limits'
    complexity_contract = 'indexed/output-proportional work; R1/R2 where linked; explicit bounds for exceptions'
    interface_detail = 'Request the same Indexing service in every constant context; no pack-only indexing fork. Exact value operations are not runtime evaluation.'
    status = 'draft file boundary; no implementation or passing test claimed'
    inproposal = InProposal[DraftArchitectureOne]
    uses = Uses[QueryProtocol, Values, Evidence]
    requires = Requires[LanguageContract, ExactValues, DepthAndRecovery]
