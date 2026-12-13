"""Phase 1 gate for the GARNS resolver. The earlier reviews remain attached to their inputs."""
from gyld import Component, model, use
from execution_concepts import Source, Policy, Cites
from execution_baseline import Design, Quality
from candidates import CandidateOne
from repairs import CandidateTwo
from round2 import SecondReviews, FourOperands
from baseline_runs import Conformance, Repetition
from regressions import ThirdControls, AdversarialGrowth, ProjectionChecks

from composition import CandidateThree, SharedProjection, ThirdChecks

class ThirdReviews(Source):
    """Two independent NO-GO decisions on CandidateThree.composition."""
    scope = 'Both reviewers checked the pins and scope, 86 passing tests, the five evidence scripts and earlier counterexamples. The semantic reviewer checked 6500 additional comparisons. The safety reviewer checked 16000 operations against a flat reference.'
    semantic = 'Build one indexed producer with n conditions, then combine n uses. With one site and one changed index, visits grew from 405340 to 5896540. With a different index per site and just the last condition changed, 460577 to 6115105. The final groups have n and 2n rows respectively.'
    safety = 'One inherited failure over one atom is hard at each inner candidate but soft at the outer owner. Rechecking at each boundary took 600003 to 9108451 visits. Checking only the final boundary took 47909 to 191333. Repeated projections of one changed Member at one site took 56199 to 567495 visits.'
    cause = 'At 7c91afb8 groups.rs lines 55–65 ignore an already observed view on composition. Lines 164–180 and 265–271 give changed projections distinct identities and fully expand each sibling. All three failures concern §3.7 costs. No §2.7 answer failed.'
    reach = 'The reviewers and lead ran small synthetic sources on the frozen resolver. Cold and warm observations agreed for 12 list-index scripts at widths 2, 4 and 8, ten member scripts up to width 8, and 18 nested specialization scripts up to depth 8. These temporary checks establish source reachability only.'
    nested = 'Stage zero compares M.Key with a string. Each enclosing stage consults the previous result under a fresh candidate. With a type key, direct resolution reports E_CONSTANT_RUNTIME. An outer supports probe selects Text for the type key and Integer for the matching value key.'

class ReuseCriteria(Policy):
    """No change to the accepted dependence unit or ownership rules."""
    identity = 'Equivalent uses may share ordered conditions. A different projected row, fault, position or shape must survive. The aggregate dependency set alone cannot distinguish a swap. Always classify for the current owner.'
    sparse = 'When several calls to one producer change different positions, preserve the first occurrence of every original and every changed condition. Verify both a fixed changing position and a rotating one.'
    boundaries = 'When a caller has already forced the view, subsequent composition can start from those exact rows. Preserve duplicates created by projection until a later conjunction.'
    cites = Cites[Design, Quality, CandidateThree, ThirdReviews]
@model
class ThirdGate(Component):
    design = use(Design)
    quality = use(Quality)
    original = use(CandidateOne)
    second = use(CandidateTwo)
    findings = use(SecondReviews)
    boolean = use(FourOperands)
    replay = use(Conformance)
    repeats = use(Repetition)
    controls = use(ThirdControls)
    challenges = use(AdversarialGrowth)
    obligations = use(ProjectionChecks)
    receipt = use(CandidateThree)
    approach = use(SharedProjection)
    results = use(ThirdChecks)
    verdict = use(ThirdReviews)
    response = use(ReuseCriteria)
