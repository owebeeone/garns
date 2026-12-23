"""Phase 5 | Owner disposition of resolver and cross-platform timing work"""
from gyld import Component, model, use


class Decision(Component):
    ruling = """After corpusdiscovery.gyld.py the owner explicitly deferred further work on the two resolver slowdowns and cross-platform speed comparisons. Track both after Phase 5. Neither blocks switch acceptance. Retain the measured tradeoffs in grammarreuse.gyld.py and mergeprobe.gyld.py."""
    acceptance = """The owner accepts the observed local performance for Phase 5 and directs moving on. The reported roughly 67 ms cold commands, 2 ms repeated commands and earlier roughly one second large application preview are acceptable for this switch. See readgateverdict.gyld.py for command context and grammarreuseverdict.gyld.py for the 102 passing growth pairs. Further speed optimization is deferred. No additional timing comparison or proposed percentage threshold is required for Phase 5. Retain correctness and scaling checks. This is a disposition of existing evidence without a new cross-host claim or permanent timing guarantee."""
    boundary = """No new numeric threshold approved. Keep local timing and scaling evidence available for review. The production route, consumer fidelity and independent acceptance requirements of phase5/switch_checkpoint.gyld.py and native-migration/plan.gyld.py remain. This ruling does not authorize deletion or Phase 6."""


@model
class PerformanceFollowup(Component):
    decision = use(Decision)
