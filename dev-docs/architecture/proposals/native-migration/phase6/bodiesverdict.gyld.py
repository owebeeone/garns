"""Phase 6 | Combined library checkpoint following bodiesopen.gyld.py"""
from gyld import Component, model, use


class Verdict(Component):
    approval = """Bodies-ReviewCode-3.md and Bodies-ReviewState-3.md both give GO for GWZ 3f55e7a685aa094e68c90343dfbc368174ebb7c9 and garns d40bc334fe4a4ca2f8dc39f7fcd7a417bbcb07d9. The five original findings and one shared open override regression closed. This accepts the library batch only."""
    tests = """Locked offline release wheel SHA256 10529b97034e31078f93fef80d01f937f22c7bfeff5db41b51288b63a77a1e3b. Passed 855 release Rust tests across syntax, engine, resolver, values and decl, 1448 unit tests, 1429 historical tests, 539 installed tests with legacy imports blocked and seven public corpus tests including all 26 application expectations. Replayed negative mutations across 44 invalid inputs plus 83 independent review probes including 60 direct and transitive override combinations in both library modes."""
    result = """37 of 38 targeted library comparisons now pass with zero pending checks. Case 84.1 retains E_CONSTRAINT. As in 82.1 and 85.1, a supplied runtime value cannot bind a compile-time constant. The predicate now checks and the unsupported diagnostic is gone. No change to language policy."""
    replay = """Across 1457 paired calls, 706 clean on both sides, 538 with identical rejection codes, 159 with distinct rejection codes, 35 with Rust diagnostics alone and 19 with Python diagnostics alone. Presence differences fell from 92 to 54. The extra correction rejects invalid recursive source data. Thirty existing rejection vectors now match. Six other rejection vectors changed but still differ for collection helpers, world boundaries, host inputs or construction and configuration. Audit their diagnostic precision before retiring the historical reference. No previously matching call diverged."""
    inventory = """Of the 54, 38 entries remain marked open across naming (14), representation (13) and collections (11). The remaining classifications include 10 independent D-9 failures, two approved differences, one configured depth change and three host inputs in constant positions. Classification alone is not final acceptance."""


class FollowUp(Component):
    selected = """The 38 comparisons exercise library checking. For 21 additional probes with a synthetic selected world the observed analysis and graph outcomes matched the ownership baseline. 19 still report unsupported constructs and one rejects the runtime predicate with E_TYPE. One has no diagnostics and round-trips identically but returns incomplete analysis. These limit selected use and do not block the scoped library checks. Revisit with exercised entry targets and dedicated selected analysis and graph tests before claiming broader parity. No new runtime execution or list bounds policy. Keep Phase 6 open."""


@model
class BodiesVerdict(Component):
    result = use(Verdict)
    findings = use(FollowUp)
