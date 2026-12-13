"""Evidence identifiers resolve through the pinned inputs in evidence.json."""
from execution_concepts import Source, Policy, Cites

class Commission(Source):
    """The owner requested a Gyld plan for parallel execution and reconciliation."""
    date = '2026-12-12'
    provenance = 'Attributed conversation summary. No independently exported transcript.'
    scope = 'Plan only. Staffing, file assignments, lane strategy and integration order below are recommendations.'

class Workspace(Source):
    """Root instructions and adopted capture practice govern how this proposal is maintained."""
    pins = 'instructions gwz practice'
    subjects = 'AGENTS.md, AGENTS_GWZ.md, CapturePurpose, ExplicitPrerequisites, QualifiedEvidence, PreserveReviews'

class CapturedState(Source):
    """The December import preserves a November 3 capture of the resolver transition."""
    pins = 'boundary decisions supersession causal expansion application production goals draft'
    subjects = 'CoverageDeclaration, SingleSchedulerDecision, Supersession, CausalPrinciple, LanguageD3, NativeConsumers, OutputAndPending, PythonProduction, NativeCompletion, ArchitectureOne'
    limit = 'Use the root records for obligations. Observations describe the inspected tree. Draft Architecture One is unapproved.'

class Quality(Source):
    """Operator requirements in the root capture remain subject to explicit amendments."""
    pins = 'r1 r2 r3 r4 r5 r6 r7 r8'
    subjects = 'QualityR1 through QualityR8 including the linked parity passages. Keep resolver R numbers distinct from the redesign rule index.'

class Design(Source):
    """November 15 revision four, read with its verdict and subsequent erratum."""
    pins = 'design verdict'
    identity = 'cc294515924ade6a5220fda958e02c8ac949e48c90f2d0c336e8f4bb82dc3e84'
    scope = 'The root copy records design acceptance, DR-10 through DR-13 and Phase 0 authorisation. Its header alone grants no work.'
    sections = '§0 scope, §2 contracts and decisions, §3 evidence, §4 steps, §5 fallback, §7 working rules'

class PhaseZero(Source):
    """The branch holds additional historical evidence missing from the shorter root verdict."""
    pins = 'exit record ledger assertion lock reviewed_lock'
    branch = 'resolver-redesign'
    reviewed_root = '7f83a995a96ab560be0ac82610fcbeb25d989854'
    reviewed_member = '85ef9c915badf19d09e06470b91f2acb2270e2f7'
    delivery_root = '944c420cae3ce19e7554523037dab95b38baa5c4'
    delivery_member = 'af2e6a4324f7d8d5a6394a643b5a5f6085ef6337'
    frozen_from = 'c9255ad5e2ee0a01e610a49c9dee29b932d5c471'
    qualification = 'The exit records harness acceptance at the reviewed pair. The delivery pair files the verdict. Neither authorises Phase 1.'

class ReviewEvidence(Source):
    """Targeted local review on December 12, with synthetic inputs."""
    pins = 'probes validator rejection setup collector'
    method = 'Local macOS, Rust 1.96.0 and Python 3.13.12. Ran selected suites and compiled the 26 review probes against the delivery resolver and preserved member eb4ef1a7ef1811dbc110b5b011d78ea6a1d96874 with their test support.'
    observed = 'Both failed the same 16 probes. Six binding, six alias admission and four mandatory sibling cases failed. The CLI rejected pack syntax during semantic checking on main and redesign.'
    limit = 'Attributed run summary. Temporary logs were removed. Reproduce on the chosen base before relying on these numbers for a gate. No whole-suite or cross-platform verdict.'

class ExecutionScope(Policy):
    """Plan the template, variadic and concept engine. Keep production acceptance separate."""
    lifecycle = 'proposed, unreviewed'
    implementation_authority = 'none'
    now = 'Only this Gyld proposal, its verification inputs and architecture index link. No workers dispatched or branches changed.'
    later = 'Subject to approval, §0 bounds work inside GARNS to native decl, kernel, engine, resolver, cases, conformance, workspace manifest and lock. Keep oracle frozen through its retirement decision.'
    reference_only = 'Grammar, syntax, parser, values, prototype, Python and its tests, examples, application corpus, Gyld, Taut, external dependencies and other repositories. Synthetic inputs only.'
    exclusions = 'Keep graph v2 and application checker work on preservation. No Python cutover, backend changes, new external packages or implementation of Draft Architecture One.'
    result = 'One native template engine behind the existing facade. NativeCompletion and SchemaUsability still need consumer evidence under separate scope.'
    cites = Cites[Commission, Workspace, CapturedState, Design, PhaseZero]

class StartingPoint(Policy):
    """Use the delivery pair as the proposed common base, after checking both GWZ pins."""
    comparison = 'Main at bb0b1f9 carries December records over November 2 implementation e6f7502. The redesign adds the neutral harness to the resolver from c9255ad. Preserve the alternative working tree as evidence.'
    baseline = 'Phase 0 reports 986 captured cases, 970 independent of query order and 16 order-dependent. Separate the 166 authoritative cases into 165 independent expectations and one oracle-based limit case.'
    interpretation = 'The oracle passes 140/140 rows and 10/26 probes. Its 19 failing cases match OW-01 through OW-19. Ledger closure classifies failures. Replaying these outcomes cannot prove the replacement correct.'
    example = 'The same program can parse and fail semantic checking. A parser parity pass cannot satisfy NativeConsumers.'
    cites = Cites[PhaseZero, ReviewEvidence, CapturedState]
