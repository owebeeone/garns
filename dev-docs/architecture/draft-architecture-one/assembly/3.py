"""Assembly only; proposed content lives in linked Gyld records."""
from gyld import Component, use
from draft_unit_CheckResources import CheckResources
from draft_unit_Collect import Collect
from draft_unit_CompatibilityTests import CompatibilityTests
from draft_unit_Composition import Composition
from draft_unit_Constants import Constants
from draft_unit_DeclarationChecker import DeclarationChecker
from draft_unit_DeclarationData import DeclarationData
from draft_unit_Decode import Decode
from draft_unit_DemandContractTests import DemandContractTests
from draft_unit_Diagnostics import Diagnostics
from draft_unit_Dispatch import Dispatch
from draft_unit_Driver import Driver
from draft_unit_Encode import Encode
from draft_unit_Evidence import Evidence
from draft_unit_ExpressionChecker import ExpressionChecker
from draft_unit_ExpressionContractTests import ExpressionContractTests
from draft_unit_ExpressionData import ExpressionData
from draft_unit_FamilySignatures import FamilySignatures
class Index3(Component):
    """Draft root slots."""
    checkresources = use(CheckResources)
    collect = use(Collect)
    compatibilitytests = use(CompatibilityTests)
    composition = use(Composition)
    constants = use(Constants)
    declarationchecker = use(DeclarationChecker)
    declarationdata = use(DeclarationData)
    decode = use(Decode)
    demandcontracttests = use(DemandContractTests)
    diagnostics = use(Diagnostics)
    dispatch = use(Dispatch)
    driver = use(Driver)
    encode = use(Encode)
    evidence = use(Evidence)
    expressionchecker = use(ExpressionChecker)
    expressioncontracttests = use(ExpressionContractTests)
    expressiondata = use(ExpressionData)
    familysignatures = use(FamilySignatures)
