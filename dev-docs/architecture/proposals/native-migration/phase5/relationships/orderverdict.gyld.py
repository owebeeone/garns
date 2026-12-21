"""Focused follow-up to order.gyld.py, verdict.gyld.py and lookupverdict.gyld.py."""
from gyld import Component, model, use


class Decision(Component):
    ledger = 'GO at GARNS c8417ac001067664fc7d32ebd09b4a2e0c65f4e1, GWZ 3442da70321cacfbcad98a93789c9668f8306a5d. External replay returned [0,1] twice. Order-ReviewCode-1 and Order-ReviewState-1 on fc642c2 found local recovery P3 and compatibility P2. Order-RemPlan resolved both in one patch. Fresh peer-blind round two after compatibility change closed both with GO from each axis. No known escapes.'
    evidence = 'Graph generation and explicit probe checked. 569 locked offline release Rust engine and resolver tests on fc642c2, unchanged in c8417ac. Corrected version passed 1132 Python unit tests, 834 reviewed variadic cases and 150 tests with Lark, frontend, values and graph adapter blocked in a fresh Python 3.13.12 install. macOS arm64 cp310 abi3 wheel SHA256 469f1ba8e57f581ca1c0ba1bfd88eb6d2ffb1a3a63daea87dde2349d02018691.'
    limits = 'Binding v5 required. Regenerate older tied graphs from source. Import cannot authenticate coherent rank substitution. This closes the external inverse ordering defect only. Switch gates remain under ../switch_checkpoint.gyld.py.'


@model
class RelationshipOrderverdict(Component):
    decision = use(Decision)
