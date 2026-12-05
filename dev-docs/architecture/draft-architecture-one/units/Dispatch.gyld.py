"""Proposed source-file interface responsibility; no Rust file is created."""
from draft_concepts import SourceFile, AcceptanceCase, InProposal, Uses, Requires, HasQuestion
from draft_proposal import DraftArchitectureOne
from draft_unit_QueryEngine import QueryEngine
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
from draft_question_PackagingAndErrors import PackagingAndErrors
from draft_unit_PackExpansion import PackExpansion
from draft_unit_PatternRelations import PatternRelations
from draft_unit_FamilySignatures import FamilySignatures
from draft_unit_Indexing import Indexing
from draft_unit_CausalAdmission import CausalAdmission

from draft_concepts import OwnsRules
from draft_rule_RuleH5 import RuleH5

class Dispatch(SourceFile):
    'Route each typed semantic request to its sole authoritative rule service.'
    proposed_path = 'src/dispatch.rs'
    interface_purpose = 'Route each typed semantic request to its sole authoritative rule service.'
    conceptual_inputs = 'scheduled query and shared production context'
    conceptual_outputs = 'rule step requesting dependencies or completing a typed outcome'
    owns = 'dispatch table; no semantic result cache independent of engine'
    lifecycle = 'request-local working state over frozen declarations; records typed results by stable handle; no mutable reference escapes request completion'
    forbidden_work = 'a second resolver or duplicate per-consumer rule implementation'
    acceptance_meaning = 'all semantic routes go through same dependency scheduling and result protocol'
    complexity_contract = 'indexed/output-proportional work; R1/R2 where linked; explicit bounds for exceptions'
    interface_detail = 'purpose and conceptual data flow only; exact signatures and layouts remain open'
    status = 'draft file boundary; no implementation or passing test claimed'
    inproposal = InProposal[DraftArchitectureOne]
    uses = Uses[QueryEngine, Lookup, Binding, Selection, Composition, Constants, DeclarationChecker, TypeChecker, ExpressionChecker, CheckResources, CheckQueries, PackExpansion, PatternRelations, FamilySignatures, Indexing, CausalAdmission]
    requires = Requires[SingleAuthority, BoundedWork]
    hasquestion = HasQuestion[PackagingAndErrors]
    owns_rules = OwnsRules[RuleH5]
