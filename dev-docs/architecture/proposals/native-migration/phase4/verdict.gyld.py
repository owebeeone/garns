"""Phase 4 ledger. Read result.gyld.py, ../plan.gyld.py Targets and the
numbered Phase4-ReviewCode, Phase4-ReviewState and Phase4-RemPlan evidence.
"""
from gyld import Component, model, use


class Disposition(Component):
    status = 'Status: **accepted at GWZ f75e1f385e16e0f087f2b9d8852c3f6be4fbe1e5 and GARNS c1e0141439a60b28a740ef423aa5fc3c3be1f781 after Phase4-ReviewCode-4.md and Phase4-ReviewState-4.md reported GO; this accepts the Phase 4 selected analysis checkpoint and both generic-base corrections only**.'
    scope = 'Owner direction in result.gyld.py. No advancement to Switch, public route change, deployment, push or merge. The existing Python entry points remain in place. Invoke python -m garns.selected with a matching native build for the opt-in selected report.'
    limitations = 'Read result.gyld.py Evidence. Static uniqueness is checked. Guarded uniqueness, resource rules, filtered or joined views and other uncovered forms require more native work and are rejected where unsupported. Direct projection and callback coverage do not establish general runtime semantics. Do not infer public report, fingerprint, graph or backend parity. The 22-fixture gate and parser compatibility decisions remain separate.'


class Review(Component):
    first = 'GARNS bd21a9c at GWZ ca97512. Code and State NO-GO. Eight local P2 reports covering six defects. Independent agreement on privacy and incomplete view validation. Owner also reproduced external dependency loss and found inherited resource identity collapse. One combined patch and fresh reviewers because the member key changed.'
    second = 'GARNS 8b0e2ce at GWZ a437091. Both NO-GO. Four local P2 reports covering three defects. Both found cyclic views. Also identity removals and uniqueness. Corrected within the selected walk.'
    third = 'GARNS 7675a97 at GWZ ac82224. State GO. Code NO-GO on one local P2 regression in queue depth. Independent reproduction failed the new 18-relation test before correction. Review-loop step 5.6 allowed only a non-architectural third correction.'
    fourth = 'Both focused reviews GO on the disposition tuple. Low depth fails identically around high-depth success. Four review rounds with thirteen P2 reports across ten distinct reviewer findings. No P0, P1, P3, unresolved review blocker or known production escape. The private scope probe also confirms E_VISIBILITY on both generic bases.'


class Validation(Component):
    rust = 'cargo test --release --locked --offline -p garns_engine -p garns_resolver --tests --no-fail-fast passed 566 tests. Temporary build sources compared byte for byte with the member. Initial temporary test setup omitted example files and a Python fixture generator. Restored them in the temporary tree from the committed member before final runs.'
    python = 'tools/run_tests.py unit passed 1077 tests. All 18 selected tests passed in isolated discovery. An additional temporary adapter ran 61 historical test methods against native reports for selected analysis, references and mapping. It substituted native parsing for proposal syntax checks and excluded production command tests and a Python fixture-specific callable probe. The latter has a direct native negative test.'
    snapshot = 'Repeated analysis of the two-target snapshot with Python parser and semantic imports blocked matched JSON from the isolated opt-in CLI. Native proposal writing confirmed explicit no-clobber output. Conditional uniqueness is exercised as blocked coverage and no proposal.'
    replay = 'All 831 reviewed conformance cases passed. The 155 gaps remain open. Replay used a temporary archive of the disposition tuple and the Phase 1 archived include workaround. No source or pin changes for replay.'


@model
class TargetVerdict(Component):
    decision = use(Disposition)
    review = use(Review)
    validation = use(Validation)
