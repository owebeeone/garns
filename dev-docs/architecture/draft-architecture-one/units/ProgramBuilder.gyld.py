"""Proposed source-file interface responsibility; no Rust file is created."""
from draft_concepts import SourceFile, AcceptanceCase, InProposal, Uses, Requires, HasQuestion
from draft_proposal import DraftArchitectureOne
from draft_unit_DeclarationData import DeclarationData
from draft_unit_Types import Types
from draft_unit_Values import Values
from draft_unit_UseRecords import UseRecords
from draft_unit_Evidence import Evidence
from draft_unit_ExpressionData import ExpressionData
from draft_unit_Namespaces import Namespaces
from draft_unit_WorkCounters import WorkCounters
from draft_req_FrozenSharing import FrozenSharing
from draft_req_BoundedWork import BoundedWork
from draft_req_SingleAuthority import SingleAuthority
from draft_question_StorageAndBorrowing import StorageAndBorrowing
class ProgramBuilder(SourceFile):
    'Own the developing semantic product and expose controlled insert/intern/finalize operations.'
    proposed_path = 'src/model/builder.rs'
    interface_purpose = 'Own the developing semantic product and expose controlled insert/intern/finalize operations.'
    conceptual_inputs = 'frozen syntax/definitions, canonical facts and receipts'
    conceptual_outputs = 'consistent semantic store and an explicitly sealed data owner'
    owns = 'exclusive semantic-session arenas and interning indexes; frozen declaration/source owners shared, not mutated'
    lifecycle = 'exclusive owner of semantic arenas; finish consumes the builder and drops all mutable capabilities'
    forbidden_work = 'per-consumer semantic copies or mutable semantic state behind published views'
    acceptance_meaning = 'no handle escape across snapshots; sealed object cannot be changed through public API'
    complexity_contract = 'indexed/output-proportional work; R1/R2 where linked; explicit bounds for exceptions'
    interface_detail = 'purpose and conceptual data flow only; exact signatures and layouts remain open'
    status = 'draft file boundary; no implementation or passing test claimed'
    inproposal = InProposal[DraftArchitectureOne]
    uses = Uses[DeclarationData, Types, Values, UseRecords, Evidence, ExpressionData, Namespaces, WorkCounters]
    requires = Requires[FrozenSharing, BoundedWork, SingleAuthority]
    hasquestion = HasQuestion[StorageAndBorrowing]
