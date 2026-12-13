"""Scoped decisions on alias comparison and empirical timing, December 12."""
from gyld import Component, model, use
from execution_concepts import Source, Policy, Cites, Raises
from execution_baseline import Design, Quality, PhaseZero, ReviewEvidence
from execution_decisions import CostEvidence, Equivalence
from december import Decision, Resolves

class ComparisonReview(Source):
    """Attributed owner voice review on 2026-12-12. No independent transcript."""
    alias = 'A transparent alias is another name for its target, analogous to a C++ type alias. The extra wrapper makes no difference to equivalence.'
    timing = 'Generate expensive examples and measure elapsed resolution time on a benchmark machine. The pilot machine and sample sizes were chosen by the assistant.'

class AliasEquivalence(Decision):
    """An extra transparent alias wrapper is representation only."""
    status = 'owner decision for step 1.5 and differential review'
    example = 'For alias Label = Text, the result through Label compares equal to Text. Preserve the original observation for explanation.'
    comparison = 'Compare underlying targets after removing transparent alias wrappers on either side. Extend §3.5 representation-only treatment to this case. A wrapper alone needs no intended-change ruling.'
    boundary = 'Keep nominal types distinct. Check identity relationships, dependence, selection and DR-8 diagnostics separately. A changed answer depending on query order, E_INTERNAL or a lost failure remains a defect.'
    evidence_due = 'Use direct, chained, member and template aliases. Test both query orders and fresh sessions. Retain a genuinely distinct type as a negative control.'
    resolves = Resolves[Equivalence]
    cites = Cites[ComparisonReview, Design, PhaseZero, ReviewEvidence]

class MacTiming(Source):
    """Provisional elapsed times on the existing resolver, not a replacement-engine result."""
    revision = 'af2e6a4324f7d8d5a6394a643b5a5f6085ef6337'
    machine = 'Apple M3 Pro, 36 GiB, macOS 26.6.2, rustc 1.96.0, release build, shared machine, 2026-12-12'
    probe = 'benchmarks/resolve.rs'
    sha256 = '058f7e58097a24bf6ccd3d9cfb37d28b7a8d098789785f2b262c766e4be4b381'
    method = 'One excluded round then 12 rounds in rotating order. Time resolve_scheduled on Test.A in fresh sessions at depth limit 65536. Exclude generation, parsing, linking, session construction, checking and reporting. Verify every cold result and its cached repeat.'
    units = 'Milliseconds, minimum / median / maximum. Ratio of unrounded medians.'
    peel = 'Drop one type per specialisation until Integer. 256 items 14.19 / 14.39 / 19.37. 1024 items 60.51 / 61.34 / 104.57. Growth 4.262x.'
    length = 'Rebuild tuple tails and count integers recursively. 256 items 27.46 / 27.53 / 33.92. 1024 items 116.29 / 116.84 / 129.61. Growth 4.244x.'
    zip = 'Pair distinct module keys with Text in order. 100 pairs 3.49 / 3.54 / 6.20. 400 pairs 13.54 / 13.61 / 15.51. Growth 3.849x.'
    limits = 'Single host, background activity uncontrolled. Timings cover selected synthetic queries. They establish neither a formal performance budget nor full complexity compliance.'

class WallTime(Policy):
    """Use timed examples alongside counter evidence."""
    status = 'owner requested timings, specific procedure proposed'
    repeat = 'From benchmarks run python3 -B run.py /path/to/garns-wz-resolver-redesign/garns with the pinned clean member and cached dependencies. Compare on the same machine and toolchain with other builds idle.'
    interpretation = 'Measure resolution separately from parsing and report generation. Check answers before counting times. Report distributions and fourfold growth. Preserve R2 checks and identify unmeasured declaration and pack costs separately.'
    remaining = 'The owner has not designated a permanent machine or withdrawn the work counter requirements. No compiler, production dependency or threshold change.'
    cites = Cites[ComparisonReview, MacTiming, Quality, Design, PhaseZero]
    raises = Raises[CostEvidence]

@model
class ComparisonReviewRecord(Component):
    owner = use(ComparisonReview)
    design = use(Design)
    quality = use(Quality)
    baseline = use(PhaseZero)
    review = use(ReviewEvidence)
    question = use(Equivalence)
    cost = use(CostEvidence)
    alias = use(AliasEquivalence)
    observations = use(MacTiming)
    policy = use(WallTime)
