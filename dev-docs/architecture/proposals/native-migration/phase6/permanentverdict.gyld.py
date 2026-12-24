"""Phase 6 | Historical test migration verdict following permanent.gyld.py."""
from gyld import Component, model, use


class Acceptance(Component):
    review = """Permanent-ReviewCode.md and Permanent-ReviewState.md independently returned GO with zero findings on GWZ 75d51eed1a9994396a35c6bd12d1cfe1be81a9a1 and garns 95184927fc14afeae8b677d448f8f6cae8007d2d. Both requested confirmation of the finished native run. Confirmed 1001 tests passed, zero failures across syntax, resolver, engine, values and decl including all 37 historical tests. Accept the compiler call matrix only."""
    evidence = """Fresh archive with scoped test files verified against the candidate. Locked offline release build, isolated CPython 3.13 wheel SHA256 fe1bacc7aab65cb323944aa240166ac7d73ff63f453766d9183e72d1db2292aa. Passed 1448 unit, 1429 historical, 539 installed and seven public tests covering 26 application checks. All 21 selected controls round-tripped identically. Replayed 141 diagnostic controls and all 18 acceptance changes in both modes. No changed vectors across the 1457 comparisons against inputverdict.gyld.py. Both reviewers independently confirmed 2765 native calls per wheel, including reversed input order in State review."""
    followup = """An initial exploratory test used 65536 instead of the bridge default 128. Two growing generic suites were still running at one minute and the process exceeded 3 GB resident memory before termination. The correct default completed the entire focused matrix in under a second. Consider separate resource profiling at explicitly raised limits. This observation does not establish a compiler regression or block default-depth coverage."""
    next_step = """Retain the old compiler and tests. Audit remaining private inspection, report, CLI and graph consumers and migrate any outstanding assertions before deletion under entry.gyld.py. The compiler contract matrix is independent of Python. This verdict does not authorize removal or Phase 6 exit."""


@model
class PermanentVerdict(Component):
    acceptance = use(Acceptance)
