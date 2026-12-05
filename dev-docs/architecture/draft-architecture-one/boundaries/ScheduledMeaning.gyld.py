"""Draft producer/consumer contract; exact typed signatures are not yet selected."""
from draft_concepts import BoundaryContract, InProposal, Producer, Consumer, Requires
from draft_proposal import DraftArchitectureOne
from draft_unit_QueryProtocol import QueryProtocol
from draft_unit_QueryEngine import QueryEngine
from draft_unit_Dispatch import Dispatch
from draft_unit_Lookup import Lookup
from draft_unit_Binding import Binding
from draft_unit_Selection import Selection
from draft_unit_Composition import Composition
from draft_unit_Constants import Constants
from draft_unit_DeclarationChecker import DeclarationChecker
from draft_unit_TypeChecker import TypeChecker
from draft_unit_ExpressionChecker import ExpressionChecker
from draft_unit_CheckResources import CheckResources
from draft_unit_CheckQueries import CheckQueries
from draft_req_SingleAuthority import SingleAuthority
from draft_req_BoundedWork import BoundedWork
from draft_req_DepthAndRecovery import DepthAndRecovery
from draft_req_UseProvenance import UseProvenance
class ScheduledMeaning(BoundaryContract):
    'one producer per semantic key; explicit dependencies/outcomes; depth and cycles enforced'
    preconditions = 'meaning-changing inputs normalized; caller report context separate'
    postconditions = 'one producer per semantic key; explicit dependencies/outcomes; depth and cycles enforced'
    prohibited = 'direct fallback evaluation or caller provenance multiplying producers'
    outcome_contract = 'one canonical typed outcome, or wait transition distinct from unbound external input'
    ownership_contract = 'engine owns mutable tasks; services hold handles and request-local state only'
    growth_contract = 'one producer per meaningful key plus counted dependency/proof work'
    status = 'draft contract; no execution, conformance or approval asserted'
    inproposal = InProposal[DraftArchitectureOne]
    producer = Producer[QueryProtocol, QueryEngine, Dispatch]
    consumer = Consumer[Lookup, Binding, Selection, Composition, Constants, DeclarationChecker, TypeChecker, ExpressionChecker, CheckResources, CheckQueries]
    requires = Requires[SingleAuthority, BoundedWork, DepthAndRecovery, UseProvenance]
