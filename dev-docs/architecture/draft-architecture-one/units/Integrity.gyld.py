"""Shared structural invariants for live and imported semantic products."""
from draft_concepts import SourceFile, InProposal, Uses, Requires
from draft_proposal import DraftArchitectureOne
from draft_unit_ProgramBuilder import ProgramBuilder
from draft_unit_Diagnostics import Diagnostics
from draft_req_WireIntegrity import WireIntegrity
from draft_req_FrozenSharing import FrozenSharing
from draft_req_OwnerSeparation import OwnerSeparation
class Integrity(SourceFile):
    """Validate linked semantic structure once under the same contract for live and imported candidates."""
    proposed_path = 'src/model/integrity.rs'
    interface_purpose = 'check ownership, reference/category consistency, use associations, cycles and coverage assertions on a linked candidate'
    conceptual_inputs = 'unpublished linked semantic candidate including unused imported records'
    conceptual_outputs = 'validated candidate or structured integrity errors before any public view escapes'
    owns = 'temporary validation indexes; no semantic Session, name lookup or evaluation'
    lifecycle = 'read-only candidate checks before exposure, shared by live and imported paths'
    forbidden_work = 'prove compiler claims against original source, re-resolve, copy canonical declarations or create divergent live/import rules'
    acceptance_meaning = 'same malformed relationship rejected for live and imported data; all unused records checked'
    complexity_contract = 'indexed linear/output-sensitive checks; no full clone-equivalence proof'
    interface_detail = 'exact candidate accessor and validated capability types remain open'
    status = 'draft file boundary; no implementation or conformance claimed'
    inproposal = InProposal[DraftArchitectureOne]
    uses = Uses[ProgramBuilder, Diagnostics]
    requires = Requires[WireIntegrity, FrozenSharing, OwnerSeparation]
