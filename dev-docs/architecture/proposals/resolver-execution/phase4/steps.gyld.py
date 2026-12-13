"""Local work through step 4.19, including 4.20. Growth clearance is a separate decision."""
from gyld import Component, model, use
from execution_concepts import Source, Policy, Cites
from execution_baseline import Design, Quality
from mandate import EntryReplay
from approval import OwnerApproval, AcceptedResults, UnionScope, AdditionalPerformance
from review import IntegrationDraft, Replay
from performance import PerformanceDirection
from measurement import GrowthRuns
from verification import VerificationTools, AfterApproval, Followups

class StepHistory(Source):
    """Steps 4.1 and 4.2 are IntegrationDraft.signatures and defaults. Each later row gives workspace, member and added Rust lines."""
    release = '10de347d1f6220d425fccc3cb95a898cd3dac4ed8d6ce49425a62fd7f888b4db'
    tested = '69bce6a63bcaea31b1334edc21de3ca3ba9065aec6760e6c73ee0d4cd22d6d34'
    step3 = '3ddd42d0684ec2245e932a39491eddc1ecd26bcb b77a5238f86b0591e57062b3fc6fc5bffcc638e3 5312'
    step4 = 'b7d38fbada0afd030359be79f88c63051119b2ba a84482bb9817495f4b3c9f91ee6a4ee1f0a4dc1f 264'
    step5 = '479acfca49777964f7e3ba77dd0191566998296f 73a95af7a600e624f04056236ede7c5de1dca2f1 119'
    step6 = 'f9588fa092569c97b4cf841add1b40d12b7388c1 04acd111eedbfa130639d6b2ccab79ae10a3fe52 37'
    step7 = 'e44c26826864ddfa82e7f7874e4a703b8dd85253 ef37e42a7e74b3b4bc02ac553b22dfa9a4754ed2 79'
    step8 = '9e61beef2e7016ef84e0337ae22a106ae3e2ca74 8247aa4610ffff4e6514ea6888c4f64c8f493002 36'
    step9 = '869d88592618c0ac844283f21b7256b4b2b3ee29 7b2e58fb26c1eabca69c60f7e5589649a86a1547 73'
    step10 = '95222df3d4134d3e6ab50dc937834371631a8888 a488998f05985e26b17e7db528e6f22b63ac164f 95'
    step11 = '3b1a2339d265b28bc2d5973fdaa040a6356230ac ab517f435eee37a69b49ac2fdab790fc823bd969 68'
    step12 = '2e9731499a781f39c74f5b432ffc4984d4b6f0f6 ecdc0e1a65fbdd03b7bee918dc62c64554e8381d 288'
    step13 = '51055838caa0b7e5a1092ca5a89e87af55e190fd a0077652336714dfad58f0ab26d918b8aa10b19e 384'
    step14 = '5f211ff78bc43837c9b69131d7357545ceebffe4 416b82215ae1fb3c9ae4b8de685356bd81890a6c 100'
    step15 = '65a0378c84a1a3a1627a6b73a0df4ed0acc75aa9 c92470cb7586349857f4ac25652e686cfdf58f00 157'
    step16 = 'e3d0bb9983e271cdf3d6c96fc5cb6ee13cb0499a f1039b938804832a80b536fb43c1eed40598a751 249'
    step20 = 'ddc8c5467253cea396d36a0c3058672eb90de384 7f2b2a12d716623a87fe732c7e36e48e2f5b293d 118'
    step17 = 'd1f262260bacbb8de5b5b48c7c7a6a260cf313d0 14a968a1d3db0c02747663143ace8ccbd5b4a644 77'
    step18 = '9ba6247508044172a03112911ff70bdc3852d154 e1410b1be7ada00f2e56624d298e4adf438c0fe3 95'
    step19 = 'c16ac26469d2dd77e135c36a4de951961eb4030d bda5dfe308f5029643dde1148443d8c86b9a674c 31'

    landing = 'All engine providers were developed together. The shared implementation and ranking and registration checks land together at 4.3. The later commits separate focused tests and dispositions, with 4.20 before the cross-cutting steps. Counts reflect this distribution and do not measure individual design costs. Five test files were split cumulatively. The intermediate subsets passed 36 checks.'
    staging = 'GWZ recorded dirty true for 4.3 through 4.18 including 4.20 while later step tests remained in the working tree. The intermediate identifiers establish commit ancestry and additions only. The clean 4.19 lock and both committed manifests identify the tested build.'
    figures = 'Rust additions against design figures in step order from 4.1 to 4.20. 289/450, 106/400, 5312/500, 264/450, 119/400, 37/500, 79/450, 36/450, 73/350, 95/450, 68/400, 288/450, 384/450, 100/450, 157/450, 249/400, 77/450, 95/300, 31/300, 118/300.'
    crates = 'Engine 11226/12000, decl 3261/3224, kernel 13483/7000, cases 1439/800, conformance 3983/2000. All within twice target. Conformance has 17 lines of headroom under the owner stop rule.'
    scope = 'The final member changes engine and conformance plus collect.rs and mod.rs in decl/src/declarations. The protected parser, kernel, product resolver, catalogue contract, fixture inputs and frozen oracle are preserved.'

class StepEvidence(Source):
    """December 13. The source and test digests correspond to the trees at StepHistory.step19."""
    comparison = 'All 1152 assigned cases accounted for, compared with 597 initial passes. Direct matches include 140 rows, 26 probes and 959 captures. The 166 authoritative cases include one oracle-derived expectation. The remaining 18 DR-12 and nine owner decisions have closed comparisons. The final differential has the same inventory digest as AfterApproval. All twenty assignment checks pass.'
    checks = 'Locked offline release tests passed for 109 engine and seven declaration cases. The 109 engine tests passed in debug too. All 140 earlier regression files passed six checks each. Selected conformance tests passed 28 with the four slower oracle controls run separately on the unchanged reference. Strict engine Clippy passed and the scope scan covered 53 Rust files. Followups records the separate declaration and values warnings.'
    registration = 'Discover only statically named header targets, then validate indirect paths in the ordered registration query. Preserve the first failure, private member positions, alias target failures and nested header order. A repeated lexical redirect can branch twice per level. Each discovery walk now reuses terminal symbols for completed aliases and recognises active cycles. Access checks stay in Reference.'
    reviewers = 'Independent semantic and safety reviewers cleared the implementation for local step commits. The semantic review covered 312 header observations before the final traversal change, 564 union observations, 114 identity observations and the intended changes. Both checked the final adjustment and the five registration regressions. The repeated alias case checks the selected result at depths 4 and 24. It contains no numeric work assertion.'
    growth = 'A partial run on the preceding source was stopped for the alias correction. Only complete pairs for the corrected release count toward the exit. Completed step comparisons establish no growth verdict.'

class StepBoundary(Policy):
    """Keep the session and product checks distinct."""
    next = 'Require the full registry and apply AdditionalPerformance only to correct measured pairs. Graph-entry probes, goldens and product tests remain required under 5.4.'
    cites = Cites[OwnerApproval, Design, StepHistory, StepEvidence, GrowthRuns]

@model
class PhaseFourSteps(Component):
    owner = use(OwnerApproval)
    initial = use(EntryReplay)
    base = use(IntegrationDraft)
    prior = use(Replay)
    first = use(PerformanceDirection)
    samples = use(GrowthRuns)
    design = use(Design)
    quality = use(Quality)
    changes = use(AcceptedResults)
    union = use(UnionScope)
    scheduled = use(AdditionalPerformance)
    tool = use(VerificationTools)
    earlier = use(AfterApproval)
    findings = use(Followups)
    steps = use(StepHistory)
    evidence = use(StepEvidence)
    boundary = use(StepBoundary)
