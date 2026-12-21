"""Review ledger under resources.gyld.py. See both Resources-Review reports."""
from gyld import Component, model, use


class Resolution(Component):
    ledger = 'Focused GO at GARNS 0252e61af5b9956be14b13c1880cc8e9fa5fea47, GWZ 5f901d09f67032b97fcaaae6cc1a6db2536afb77. Both peer-blind axes GO in round one, no P0 to P2. Code P3-1 addressed in the verdict commit by documenting terminal alias_target in api.py and rerunning test_path_alias_uses_external_creation. No runtime edits after review or known escapes.'
    verification = '99 focused tests per axis. Locked offline release engine and resolver suites passed 569 tests. 1138 Python unit tests passed. 834 reviewed conformance cases passed. Fresh arm64 macOS Python 3.13.12 installation of cp310 abi3 wheel SHA256 d248a8ac867bb973232303169dcc6d7d534697201ec46f332cbf5063d5d271f9 passed 156 tests blocking Lark, Python frontend, values and graph adapter. All 22 pinned outcomes matched, zero deltas. Counts overlap.'
    controls = 'Both historical 31-row consumer probes passed again across 27 methods each live and imported. In the wider adapted test set described in providersverdict.gyld.py, 100 of 101 passed. All renamer mapping methods passed. The backend fixture test now passes foreign-key and atomic-writes but stops at derived-scalar.garns line 5 column 9. Keep this open for Switch, together with the reference edge shape discrepancy under resources.gyld.py.'


@model
class RelationshipResourcesverdict(Component):
    resolution = use(Resolution)
