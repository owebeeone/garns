"""Proposed source-file interface responsibility; no Rust file is created."""
from draft_concepts import SourceFile, AcceptanceCase, InProposal, Uses, Requires, HasQuestion
from draft_proposal import DraftArchitectureOne
from draft_unit_Types import Types
from draft_unit_Values import Values
from draft_unit_UseRecords import UseRecords
from draft_unit_Outcomes import Outcomes
from draft_req_SingleAuthority import SingleAuthority
from draft_req_ExactValues import ExactValues
from draft_req_UseProvenance import UseProvenance
from draft_question_StorageAndBorrowing import StorageAndBorrowing
class ExpressionData(SourceFile):
    'Retain checked runtime expressions and queries with syntax, type and reference links.'
    proposed_path = 'src/model/expressions.rs'
    interface_purpose = 'Retain checked runtime expressions and queries with syntax, type and reference links.'
    conceptual_inputs = 'checked operations, child expressions, locals, effects and optional observations'
    conceptual_outputs = 'typed expression handles with real binding/callee/query relationships'
    owns = 'expression arena; shares syntax/types/references/use records'
    lifecycle = 'append checked nodes under a request, freeze with semantic session'
    forbidden_work = 'backend SQL or reinterpreting helper bodies under caller context'
    acceptance_meaning = 'runtime named arguments, locals, helpers and no-value body observations'
    complexity_contract = 'indexed/output-proportional work; R1/R2 where linked; explicit bounds for exceptions'
    interface_detail = 'purpose and conceptual data flow only; exact signatures and layouts remain open'
    status = 'draft file boundary; no implementation or passing test claimed'
    inproposal = InProposal[DraftArchitectureOne]
    uses = Uses[Types, Values, UseRecords, Outcomes]
    requires = Requires[SingleAuthority, ExactValues, UseProvenance]
    hasquestion = HasQuestion[StorageAndBorrowing]
