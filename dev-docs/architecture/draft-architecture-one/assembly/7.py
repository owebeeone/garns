"""Assembly only; proposed content lives in linked Gyld records."""
from gyld import Component, use
from draft_boundary_FreezeAndShare import FreezeAndShare
from draft_boundary_IndexResult import IndexResult
from draft_boundary_PatternEvidence import PatternEvidence
from draft_boundary_PortableProjection import PortableProjection
from draft_boundary_PublicReports import PublicReports
from draft_boundary_PythonAccess import PythonAccess
from draft_boundary_ResolvedNamespace import ResolvedNamespace
from draft_boundary_ResourceMeaning import ResourceMeaning
from draft_boundary_ScheduledMeaning import ScheduledMeaning
from draft_boundary_SequenceProduction import SequenceProduction
from draft_boundary_ValidatedImport import ValidatedImport
from draft_rule_RuleCausalLedger import RuleCausalLedger
from draft_rule_RuleD1 import RuleD1
from draft_rule_RuleD2 import RuleD2
from draft_rule_RuleD3 import RuleD3
from draft_rule_RuleD4 import RuleD4
from draft_rule_RuleD5 import RuleD5
from draft_rule_RuleD6 import RuleD6
class Index7(Component):
    """Draft root slots."""
    freezeandshare = use(FreezeAndShare)
    indexresult = use(IndexResult)
    patternevidence = use(PatternEvidence)
    portableprojection = use(PortableProjection)
    publicreports = use(PublicReports)
    pythonaccess = use(PythonAccess)
    resolvednamespace = use(ResolvedNamespace)
    resourcemeaning = use(ResourceMeaning)
    scheduledmeaning = use(ScheduledMeaning)
    sequenceproduction = use(SequenceProduction)
    validatedimport = use(ValidatedImport)
    rulecausalledger = use(RuleCausalLedger)
    ruled1 = use(RuleD1)
    ruled2 = use(RuleD2)
    ruled3 = use(RuleD3)
    ruled4 = use(RuleD4)
    ruled5 = use(RuleD5)
    ruled6 = use(RuleD6)
