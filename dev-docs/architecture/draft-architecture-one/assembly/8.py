"""Assembly only; proposed content lives in linked Gyld records."""
from gyld import Component, use
from draft_rule_RuleD7 import RuleD7
from draft_rule_RuleD8 import RuleD8
from draft_rule_RuleDiagnostics import RuleDiagnostics
from draft_rule_RuleH1 import RuleH1
from draft_rule_RuleH2 import RuleH2
from draft_rule_RuleH3 import RuleH3
from draft_rule_RuleH4 import RuleH4
from draft_rule_RuleH5 import RuleH5
from draft_rule_RuleH6 import RuleH6
from draft_analysis_FrozenHandleProtocol import FrozenHandleProtocol
from draft_analysis_IndependentAcceptance import IndependentAcceptance
from draft_analysis_NativeParserDependency import NativeParserDependency
from draft_analysis_ReviewResponse import ReviewResponse
from draft_analysis_TautDependency import TautDependency
class Index8(Component):
    """Draft root slots."""
    ruled7 = use(RuleD7)
    ruled8 = use(RuleD8)
    rulediagnostics = use(RuleDiagnostics)
    ruleh1 = use(RuleH1)
    ruleh2 = use(RuleH2)
    ruleh3 = use(RuleH3)
    ruleh4 = use(RuleH4)
    ruleh5 = use(RuleH5)
    ruleh6 = use(RuleH6)
    frozenhandleprotocol = use(FrozenHandleProtocol)
    independentacceptance = use(IndependentAcceptance)
    nativeparserdependency = use(NativeParserDependency)
    reviewresponse = use(ReviewResponse)
    tautdependency = use(TautDependency)
