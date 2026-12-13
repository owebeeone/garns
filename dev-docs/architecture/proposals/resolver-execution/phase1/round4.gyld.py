"""Two independent reviews of the first implementation of sibling reuse."""
from gyld import Component, model, use
from execution_concepts import Source, Policy, Cites
from execution_baseline import Design
from composition import CandidateThree
from round3 import ThirdReviews
from reuse import CandidateFour, Reuse, ReuseChecks

class FourthReviews(Source):
    """Both reviews returned NO-GO on CandidateFour.reuse for one remaining cost issue."""
    agreed = 'All earlier counterexamples passed. Both reviewers confirmed the 95 tests, five evidence scripts and authority checks. The safety review also verified structure, freeze, formatting and scope. No derivation mismatch or new decision required.'
    semantic = 'Pass the same index explicitly rather than inheriting it. Bad[k,i] checks n lists at k and a final list at i. The n calls Bad[base,j] share base while changing j. There are 2n final conditions. Visits grew from 579495 to 7426141 at 64 to 256. Projection misses grew from 80896 to 1110016.'
    safety = 'Use n member checks on the same formal and one on a different formal. Rename the first to the same caller at every site and the second to a different caller each time. There are n+1 fault identities and 2n final conditions. Visits at 64, 256 and 1024 were 143258, 962054 and 10127858. Leaving the shared root unchanged passed.'
    observation = 'The generation of partial results at composition/fan.rs lines 106–119 compared every call with the producer. That still repeated a large shared substitution when a separate input varied. The bound applies to this linear input even though the original unchanged case passed.'
    checks = 'The semantic reviewer checked 6500 comparisons and 2585 sibling views in 200 interleaved groups. The safety reviewer checked 16000 operations. Six index and twenty member controls exercised the pattern cold and warm on the frozen engine.'

class RestrictedMaps(Policy):
    """Select work by what each condition reads."""
    constraint = 'Keep the first call for each distinct effective substitution on that condition. A common explicit binding must not add a scan per caller. Returning to a prior image or leaving an input unbound must preserve the first occurrence of every distinct result.'
    scope = 'This is a local representation choice in the standalone model. Retain the existing §2.6 classifications, barriers, order and DR-2 atom. Keep structured equality as the final test for duplicates.'
    cites = Cites[Design, CandidateFour, FourthReviews]

@model
class FourthGate(Component):
    design = use(Design)
    prior = use(CandidateThree)
    earlier = use(ThirdReviews)
    candidate = use(CandidateFour)
    repair = use(Reuse)
    checks = use(ReuseChecks)
    verdict = use(FourthReviews)
    response = use(RestrictedMaps)
