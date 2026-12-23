"""Phase 6 | Validation checkpoint verdict following validationrepair.gyld.py"""
from gyld import Component, model, use


class Verdict(Component):
    result = """Accept the three scoped corrections at GARNS 2ec254aaa698fc32e26fa0c4ab9101cafff92947 and GWZ ca7872fde2e7710d25c712691269d3b8c687ec7b. Three-ReviewCode-2.md and Three-ReviewState-2.md returned GO. Both fractional-bound findings and the forwarded-pack finding closed. A shadowed local parameter no longer contributes a dependency. If nothing else reads that source the ordinary selected coverage check still reports E_REFERENCE_RELATION. No unresolved findings on this checkpoint."""
    evidence = """Archive of 69aaf8c with the six affected resolver files and phase6_validation.rs compared to the accepted revision. Release offline locked wheel b5bcbca42120b1c1fdaa0a5ae2a8283496393c81cee30d5096bd8801c82e9ae4. Passed 753 native tests across syntax, resolver, engine, values and decl including 11 focused cases, 1448 unit tests, 539 installed tests blocking legacy imports, seven public corpus tests including all 26 application expectations. Replayed the original 1429 tests as in entry.gyld.py Findings.differential. Across 1457 paired calls only five Rust diagnostic vectors changed. Four presence differences closed at IDs 8, 76 and 99. A union live question now reports the expected specific rejection. All 522 previously clean pairs stayed clean."""
    remaining = """264 presence differences remain. Of 219 Rust-only and 45 Python-only cases, the 45 split into 38 strict successes, six incomplete and one coverage failure. Two successes are the approved 3.16 and 3.20 exceptions in designs.gyld.py. Retain the other 262 for individual disposition. The 238 other calls where both report different code vectors require separate checks of meaning. Recheck changed and guarded generic completion independently. Phase 6 remains open under ../plan.gyld.py Retirement. No authorization to retire the oracle or change public graph transport."""


@model
class ValidationVerdict(Component):
    verdict = use(Verdict)
