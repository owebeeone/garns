"""EngineGate review of an uncommitted integration candidate. December 13, 2026."""
from gyld import Component, model, use
from execution_concepts import Source, Policy, Question, Cites, Raises
from execution_baseline import Design, Workspace, Quality
from mandate import Continuation, RemainingWork, EntryReplay
from performance import PerformanceDirection, Deferral
from measurement import GrowthRuns

class IntegrationDraft(Source):
    """Local GWZ workspace and member pairs. Check their parent and lock links."""
    signatures = '862aad7562a8ad765bab37ac92b2c3c49558ca70 58ccdd0db7ad884f2a0c13bb4e267320b12a43e8'
    defaults = '58864f4268351e50c4537d463e89658ea63a721f dbd574a798b6c05efb32299d67c64c385c741c1e'
    implementation = '4.1 passed its 27 assignments and 4.2 its 26. The combined local draft above 4.2 covers work from 4.3 through 4.20. It includes patterns, requirements and concepts, scalars, lists, variadics, member and application contexts, creation, cycles, limits and rendering. Individual acceptance and commit boundaries remain pending.'
    sources = '2d31dbd129619cb8234f8d9c7bc186b0e367b570bc50163ffe4bcded93ccbeda'
    with_tests = 'fe6b3c5f6ce8d5068c1b951ac6fe8026f24941038d43d814c2985680ef37c47e'
    scope = 'Only native/engine and native/conformance in the implementation lane. Root Gyld evidence and standalone verification tools. No changes to declaration, kernel, case library, original inventory, public product, reference engine or external dependencies.'
    sizes = 'Rust lines from size_report at this draft, including uncommitted source. Engine 10509 of 12000, conformance 3983 of 2000, cases 1439 of 800, kernel 13483 of 7000, decl 3231 of 3224. Conformance has only 17 lines left before twice its target.'

class Replay(Source):
    """Frozen reference and candidate on Apple Silicon macOS. Preserve the failing exit."""
    recipe = 'In garns/native set GARNS_ORACLE_REPLAY to the pinned executable. Build resolver_slice with cargo build --locked --offline --release -p garns_conformance --bin resolver_slice. Run python3 -B conformance/phase4/differential.py against that binary. Exit 1 with nine OPEN lines. Run the binary with corpus separately.'
    cases = '1125 direct matches out of 1152, up from 597 at entry. All 166 authoritative files matched, covering 140 rows and 26 probes. Of 986 captures, 959 matched directly, 18 have closed DR-12 differences and nine remain open. Respect the pass set of each case. Graph entry through the product remains a Phase 5 check.'
    rows = 'fc523232a19ee2cacc1c88c7d07570579b0ce0789f72467801cd81409ed97ec4'
    slice = 'The separate 140-file Phase 3 regression set passed all six replay passes per file.'
    corpus = '741c6686c0fe55d491a29eada19394faf7e76d16208101182b5fc90561d20a7e'
    assignment = 'Run phase4/check.py LANE --draft --rows FILE on the differential stdout to repeat the 20 assignment checks. Open by capture assignment are one in 4.14, four in 4.15 and four in 4.18. The 18 closures belong to 4.6 and 4.14 by capture, with companions under DR-12 in 4.6 and 4.13. Overlapping assignments do not increase the file count.'
    ledger = '15d8157b626ff30c1aa5a8af433df3b94413d3f85084918c08df1c895ba34a04'
    disposition = 'Independent semantic review closed OW-20 through OW-37 under DR-12 and section 3.5. The phase4/dr12 supplement preserves the original captures and maps each to a companion. Of 147 positions, 35 changed as required and 112 stayed the same in every pass. All 210 changes across 882 observations per engine were accounted for.'
    tests = '98 engine tests passed in both debug and release. 15 release structure, tripwire and replay-control tests passed. A separate run passed 13 authoritative, driver and growth harness controls. Four historical oracle tests were filtered from that run. The focused oracle comparisons are reported separately. Engine Clippy with --no-deps and -D warnings passed. Existing warnings in values remain outside scope. The conditional-scope scanner passed 39 controls and checked 47 changed Rust files including two guarded modules. This does not claim a repository-wide migration.'
    review = 'Safety review reproduced a creation panic, imported-context order dependence and inconsistent pack index diagnostics. Focused rechecks passed after the repairs. Semantic review found ordinary failures mistaken for sealed failures after projection onto a literal. The repair preserves explicit closure through projection. All 174 focused checks passed. Neither reviewer approved an overall gate pass.'

class DiagnosticDifferences(Question):
    """Proposals only. Each would change an observable covered by DR-8."""
    cycles = 'Four g6au_nested_supports_resources captures, self_and_mutual_cycles_are_hard_and_leave_healthy_queries_usable 2 and 3 and structured_edge_keeps_the_whole_cyclic_dependency_closure 0 and 1. The reference shares a first-visited anchor between entries. The candidate keeps E_ALIAS_CYCLE and locates re-entry per application under section 2.8. Recommend accepting the latter positions.'
    anchors = 'Frozen replays on asserted passes confirm 32 changed cycle positions. In the first pair line 2 column 78 and line 3 column 62 move to line 4 column 110. In the second pair the first script changes line 2 to 4 and the reversed script changes 4 to 2, all at column 67. The latter two cases assert only recorded cold and warm passes.'
    width = 'g6au_retained_supports_edges early_child_resource_failure_keeps_its_code_and_reuses_the_record 0. At max_depth 64 the reference reports E_ALIAS_LIMIT at 4:69 for 96 siblings. The candidate succeeds with peak depth four, also at width 128. Recommend allowing the shallow calculation to finish.'
    reuse = 'retained_formal_members signature_sites_and_depth_limits_follow_the_contract 2 through 5. Cold recorded and isolated queries agree. Reuse after B changes the Walk limit position in reverse and warm passes, for example 19:28 to 19:96. Recommend keeping completed answers free and accepting the measured positions. Preserve the default of 65536 and cycle protection.'
    limits = 'The wide case changes two observations on each of six passes. The four reuse cases change one position each on three passes. At max_depth 16, 20, 24 and 28, respectively, the old to new locations are 19:28 to 19:96, 19:101 to 19:96, 19:101 to 19:112 and 19:28 to 2:30. The 56 changed observations include repeats of the same query.'
    alternative = 'If exact legacy results are required, resolve the conflict with entry-specific anchors and free reuse first. Keep all nine open until an owner ruling and exact companion checks. Do not weaken the comparator.'
    cites = Cites[Design, Replay]

class UnionIdentity(Question):
    """An independent DR-9 formation probe outside the frozen inventory."""
    observation = '17 of 18 focused DR-9 probes passed. H3 T-L114 requires Bag[Integer|Text] to preserve both alternatives. The candidate reports E_CONSTANT_RUNTIME at 1:47.'
    evidence = 'native/decl/src/declarations/collect.rs registers optional but no union constructor. Sequence denotes a pattern, transparent aliases collapse and member terms imply dependence. The Python frontend retains union identity in garns/frontend/templates.py lines 43–46 and resolver.py lines 542–546 and 698–703. A substitute would conflate distinct types during lookup.'
    request = 'Allow a narrowly scoped native/decl addition for an internal union identity that cannot be spelled in source. Preserve alternative identity and test lookup, substitution, inequality and rendering. No grammar, kernel or public name change is proposed. If that proves insufficient, return for a query or kernel decision under section 4.'
    cites = Cites[Design, IntegrationDraft]

class GrowthDecision(Question):
    """A wider deferral needs an explicit scope decision."""
    options = 'Keep the two named exceptions and repair other excesses before Phase 5, or extend the final performance task to additional verified growth-only excesses with correct answers. The earlier instruction to move performance work to the end supports the latter recommendation. No new exemption has been applied.'
    limits = 'Missing measurements, memory failures, crashes and wrong answers cannot demonstrate a growth-only failure. Rerun incomplete pairs in a suitable environment. Keep the original bounds and all correctness checks.'
    cites = Cites[PerformanceDirection, GrowthRuns]

class Hold(Policy):
    """Current evidence is insufficient for EngineGate."""
    status = 'HOLD'
    basis = 'Sections 3.5 and 4 and the Phase 4 exit require closed discrepancies and measured growth. The scope boundary also prevents an unapproved declaration change. The owner instruction to continue as written preserves those conditions.'
    next = 'After the rulings, add exact regression evidence, resolve formation, repeat the complete growth and replay checks, review each step and obtain independent gate review. No Phase 5 switch, Phase 6 retirement or final performance closure has occurred.'
    raises = Raises[DiagnosticDifferences, UnionIdentity, GrowthDecision]
    cites = Cites[Continuation, Design, Quality, EntryReplay, IntegrationDraft, Replay, GrowthRuns]

@model
class PhaseFourReview(Component):
    start = use(Continuation)
    scope = use(RemainingWork)
    entry = use(EntryReplay)
    owner = use(PerformanceDirection)
    exceptions = use(Deferral)
    design = use(Design)
    workspace = use(Workspace)
    quality = use(Quality)
    candidate = use(IntegrationDraft)
    checks = use(Replay)
    costs = use(GrowthRuns)
    differences = use(DiagnosticDifferences)
    formation = use(UnionIdentity)
    deferral = use(GrowthDecision)
    gate = use(Hold)
