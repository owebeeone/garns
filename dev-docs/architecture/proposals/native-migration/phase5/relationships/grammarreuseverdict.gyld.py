"""Phase 5 | Grammar lookup reuse disposition and test discovery finding"""
from gyld import Component, model, use


class Ledger(Component):
    verdict = """For grammarreuse.gyld.py and mergeprobe.gyld.py at GARNS 1d7644d26babd9ac9f67c28cc4da473d2126dd31 and GWZ b665477e379c75582dbab5cdc0f83b26413b2af8. GrammarReuse-ReviewCode.md and GrammarReuse-ReviewState.md both GO without findings. Retain engine reuse. Dependency merging remains experimental only."""
    results = """709 native tests, 388 installed tests, 22 graph fixtures and 102 growth pairs passed. Growth receipts matched the earlier run byte for byte. Both application checks across 13 applications passed separately. All 26 normalized reports matched prior outputs. No fresh ordering sweep or Phase 5 exit claim."""
    followup = """Outside resolver scope, 1371 of 1372 unit tests passed. The corpus discovery assertion in tests/test_test_groups.py lines 28 to 34 omits ReadEvidenceTests and InventoryGenerators. Reproduced the same failure with 06026a1 sources and the unchanged earlier native build. This blocks a green unit gate independently of lookup reuse. Follow up by checking the explicit corpus membership list against the two new classes and retaining exclusion from default discovery. External primary source roots were unavailable for the optional inventory check."""


@model
class GrammarReuseVerdict(Component):
    ledger = use(Ledger)
