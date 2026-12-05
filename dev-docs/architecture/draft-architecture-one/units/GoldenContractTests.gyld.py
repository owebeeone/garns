"""Draft file/interface; rule operations and their ownership, not an implementation."""
from draft_concepts import SourceFile, AcceptanceCase, InProposal, Uses, Requires, HasQuestion
from draft_proposal import DraftArchitectureOne
from draft_unit_Encode import Encode
from draft_unit_Decode import Decode
from draft_unit_PublicApi import PublicApi
from draft_unit_ReadViews import ReadViews
from draft_req_WireIntegrity import WireIntegrity
from draft_req_DeterministicIdentity import DeterministicIdentity
from draft_req_AcceptanceBeforeCompletion import AcceptanceBeforeCompletion
from draft_question_WireAndIdentity import WireAndIdentity
from draft_question_LanguageCoverage import LanguageCoverage
from draft_concepts import Assesses
from draft_boundary_PortableProjection import PortableProjection
from draft_boundary_ValidatedImport import ValidatedImport

class GoldenContractTests(AcceptanceCase):
    'Compare production graph JSON against the 22 required frozen graph fixtures and independent assertions.'
    proposed_path = 'tests/contracts/graph_goldens.rs'
    interface_purpose = 'Compare production graph JSON against the 22 required frozen graph fixtures and independent assertions.'
    conceptual_inputs = 'synthetic fixture sources plus versioned expected JSON and identity/error assertions'
    conceptual_outputs = 'deterministic semantic regression results before and after import'
    owns = 'fixture corpus and expected current-format files'
    forbidden_work = 'parallel legacy format or regeneration as correctness proof'
    acceptance_meaning = 'all 22 source cases retain root outcomes, alias/value sharing, exact integers, stable logical names/order and failure sources'
    complexity_contract = 'indexed and output-sensitive, including shared suffix/proof storage; no growing-history scans'
    interface_detail = 'Expected bytes are generated only after independent semantic assertions are established; no Python evaluator is used to establish truth.'
    status = 'draft; no implementation, accepted signature or executed result'
    inproposal = InProposal[DraftArchitectureOne]
    uses = Uses[Encode, Decode, PublicApi, ReadViews]
    requires = Requires[WireIntegrity, DeterministicIdentity, AcceptanceBeforeCompletion]
    hasquestion = HasQuestion[WireAndIdentity, LanguageCoverage]
    lifecycle = 'test-owned input/expected fixtures; consumes immutable observations and records evidence, not program state'
    assesses = Assesses[PortableProjection, ValidatedImport]
