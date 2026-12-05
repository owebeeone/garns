"""Draft producer/consumer contract; exact typed signatures are not yet selected."""
from draft_concepts import BoundaryContract, InProposal, Producer, Consumer, Requires
from draft_proposal import DraftArchitectureOne
from draft_unit_ExpressionChecker import ExpressionChecker
from draft_unit_TypeChecker import TypeChecker
from draft_unit_CheckQueries import CheckQueries
from draft_unit_ExpressionData import ExpressionData
from draft_unit_ProgramBuilder import ProgramBuilder
from draft_unit_Snapshot import Snapshot
from draft_req_SingleAuthority import SingleAuthority
from draft_req_UseProvenance import UseProvenance
from draft_req_ExactValues import ExactValues
class CheckedRuntime(BoundaryContract):
    'actual references/callees/types/locals/read facts retained once with syntax links'
    preconditions = 'defining environment and expression-specific expected-type policy established'
    postconditions = 'actual references/callees/types/locals/read facts retained once with syntax links'
    prohibited = 'rebind helper references under caller or reconstruct from report JSON'
    outcome_contract = 'typed expression fact, dependent obligation or positioned failure'
    ownership_contract = 'checker request owns local binder state; retained nodes reference immutable syntax/types'
    growth_contract = 'one checked meaning per defining context; no caller-side helper recheck'
    status = 'draft contract; no execution, conformance or approval asserted'
    inproposal = InProposal[DraftArchitectureOne]
    producer = Producer[ExpressionChecker, TypeChecker, CheckQueries]
    consumer = Consumer[ExpressionData, ProgramBuilder, Snapshot]
    requires = Requires[SingleAuthority, UseProvenance, ExactValues]
