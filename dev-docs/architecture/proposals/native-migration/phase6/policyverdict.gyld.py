"""Phase 6 | Policy and execution context checkpoint following policyrepair.gyld.py."""
from gyld import Component, model, use


class Verdict(Component):
    scope = """Policies-ReviewCode-2.md and Policies-ReviewState-2.md both approve GWZ 9dec25fe2831ee3c9e68eba8e72d4548edd549bf and garns 139cf0a24857dfab29f093ed3f57523758de97cf. All five initial review findings closed after one combined repair. Retain the scope of policies.gyld.py. No retirement or runtime implementation decision."""
    selected = """All six exercised controls 4.1, 13.1, 46.1, 69.1, 73.1 and 78.1 pass strict checking and selected analysis. Native and public Python graph reimports reproduce identical JSON. The first two require a view consumer and 73.1 requires an operation invoking the predicate for complete coverage. Bare forms round-trip and still report unused references. Both exercised required contexts have their host read edges. The Rust report does not enumerate every intermediate Python reference."""
    replay = """All 1457 historical comparisons retain their diagnostic vectors against inputverdict.gyld.py. Both clean 728, identical rejection vectors 615, different rejection vectors 96, reviewed acceptance differences 18. Rechecked all 18 in both modes and replayed the 141 diagnostic controls."""
    tests = """Locked offline release wheel SHA256 0dade98fa0913b23d91d72c54bd106fd3edf832192fb315edf0d86391382b3f0. Passed 949 Rust tests across syntax, resolver, engine, values and decl, 1448 unit tests, 1429 historical tests, 539 isolated installed tests and seven public corpus tests including 26 application checks."""


class Remaining(Component):
    selected = """Eleven of the original 17 remain unsupported. See policies.gyld.py for identifiers. Keep the separate generic identity wrapper and the Python reference implementation pending further parity work."""
    followup = """Policies-ReviewState-2.md reports that a two-instance graph can still redirect the relation row of R or the outer query's app.V to a sibling instance on import. This can associate a query or row with the wrong owner. Assess qualified query paths and row provenance alongside projection, union and final filtering. Include valid explicit cross-instance uses and tampered graphs. Outside this provider repair and no demonstrated blocker to the six selected controls."""


@model
class PolicyVerdict(Component):
    verdict = use(Verdict)
    remaining = use(Remaining)
