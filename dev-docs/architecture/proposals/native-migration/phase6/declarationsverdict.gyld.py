"""Phase 6 | Declaration checking verdict following declarationsrepair.gyld.py"""
from gyld import Component, model, use


class Verdict(Component):
    result = """Accept the declaration checkpoint only at GARNS 6ad51889c66146b22792a6385b3d0c162789fcd7 and GWZ 563d786908f2008e6b5aadb5a4c31f371b6540c6. Declarations-ReviewCode-2.md and Declarations-ReviewState-2.md returned GO after one correction round. Both distinct P2 findings closed. The first review caught unchecked field tokens and lost trait guard obligations. Both now have regression tests."""
    scope = """All 61 historical non-strict library comparisons match on diagnostic absence, covering 17 read recipes, 15 mutate recipes, 16 profiles and 13 traits. Matched the expected selection in 21 primary, 24 partial and 12 full applications. Four definitions were unused. Twelve guard rejection controls matched. In additional selected-world probes 57 completed and the same four as before retained open trait guards with no diagnostics. Graph probes kept applied trait publication unsupported and round-tripped unused trait fields. Broader bodies and publication of these applications remain separate."""
    evidence = """Locked offline release build from 47e2890 with the five native files compared against the revised checkout. Wheel SHA256 d0be6e9312281f11c6ed6979f0d8bcedc92a0032494aeb3c9edfb2ce1148cfde. Passed 760 native tests across five crates, 1448 unit, 539 installed with legacy imports blocked, seven public corpus tests including all 26 application expectations and the original 1429 tests under the entry.gyld.py differential procedure."""
    differential = """Across 1457 paired calls, 583 now agree on absence including all 522 previously clean. Of 76 changed vectors, 61 cleared, one previously missed invalid application now fails its guard, 11 others now match the exact expected rejection and three adoption context cases have fewer unsupported diagnostics but remain unresolved. Presence differences fell from 264 to 202, including 158 Rust-only and 44 Python-only. Two approved exceptions from designs.gyld.py remain in the latter set. A separate 227 calls still differ in diagnostic vectors where both report errors. Keep the Python oracle and Phase 6 open."""


@model
class DeclarationVerdict(Component):
    verdict = use(Verdict)
