"""Phase 6 | Native migration closeout following retirementverdict.gyld.py and graphcloseverdict.gyld.py."""
from gyld import Component, model, use


class Verdict(Component):
    status = """Accepted at GARNS a386b439c192e312f85beb516f68a315f49de14d and GWZ 7930744f9b91fffcad2b790dc1d8905bd2b5c87f after Captured-ReviewCode-3.md and Captured-ReviewState-3.md both reported GO. This closes the remaining graph ownership finding and completes Phase 6 of native migration. No authorization for separate runtime, formatter or grammar work."""
    closure = """GraphClose P2-1 was reproduced in a fresh cycle. First review found sibling creation, second found shadowing and third verified both fixes. A replacement Code reviewer took over the earlier finding after the original reviewer could not continue. No open findings on either axis. Match the nearest lexical formal and its actual through captures. A sibling creator does not end lexical lookup. No graph schema or dependency change."""
    release = """Clean installed release wheel SHA256 5af2b13ce11b557c9e1de4ab8265e025b78e828577492a12a1b79be845f0c57f passed source and wheel boundary checks. With missing and stale extensions all six parse, check and analyze trials exited 2 as expected. Rust owns language processing. The Python application interface and the separate archived legacy test route remain. Earlier retirement dispositions still apply."""
    results = """Thirteen complete graphs reimported byte-identically. Seven corpus tests passed including all 26 application checks and unchanged selection counts. Native release workspace excluding the separately wheel-built parser extension passed 1262 with zero failures including 15 context graph tests and the structure lint. The default-ignored prefix timing probe passed separately at load 13.83, 30.42, 23.54 with the small case below the 50 ms threshold, so it did not establish a ratio. Unit 1287 and isolated legacy 354 passed. Overlapping installed replays passed 443 and 454 tests."""
    performance = """All 102 growth pairs and ordering results matched retirement byte-for-byte. Local check and analyze cold medians 75.83 and 74.05 ms, repeat medians 2.57 and 2.77 ms, versus retirement 71.15 and 70.42 ms cold and 2.25 and 2.69 ms repeat. Local samples only. Performance policy and cross-host follow-ups unchanged."""


@model
class CapturedVerdict(Component):
    verdict = use(Verdict)
