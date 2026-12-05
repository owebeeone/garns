"""Assembly only; proposed content lives in linked Gyld records."""
from gyld import Component, use
from draft_unit_TypeChecker import TypeChecker
from draft_unit_Types import Types
from draft_unit_UsageReport import UsageReport
from draft_unit_UseRecords import UseRecords
from draft_unit_Values import Values
from draft_unit_VariadicRelationTests import VariadicRelationTests
from draft_unit_WireRecords import WireRecords
from draft_unit_WireSchema import WireSchema
from draft_unit_WireValidate import WireValidate
from draft_unit_WorkCounters import WorkCounters
from draft_boundary_AdmittedInput import AdmittedInput
from draft_boundary_BindingAndUses import BindingAndUses
from draft_boundary_CausalFailure import CausalFailure
from draft_boundary_CheckedRuntime import CheckedRuntime
from draft_boundary_DefinitionInventory import DefinitionInventory
from draft_boundary_DemandedProduct import DemandedProduct
from draft_boundary_EndToEndWork import EndToEndWork
from draft_boundary_FamilyCompletion import FamilyCompletion
class Index6(Component):
    """Draft root slots."""
    typechecker = use(TypeChecker)
    types = use(Types)
    usagereport = use(UsageReport)
    userecords = use(UseRecords)
    values = use(Values)
    variadicrelationtests = use(VariadicRelationTests)
    wirerecords = use(WireRecords)
    wireschema = use(WireSchema)
    wirevalidate = use(WireValidate)
    workcounters = use(WorkCounters)
    admittedinput = use(AdmittedInput)
    bindinganduses = use(BindingAndUses)
    causalfailure = use(CausalFailure)
    checkedruntime = use(CheckedRuntime)
    definitioninventory = use(DefinitionInventory)
    demandedproduct = use(DemandedProduct)
    endtoendwork = use(EndToEndWork)
    familycompletion = use(FamilyCompletion)
