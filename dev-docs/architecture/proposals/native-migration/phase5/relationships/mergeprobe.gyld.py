"""Phase 5 | Resolver dependency merge experiment"""
from gyld import Component, model, use


class Ledger(Component):
    scope = """Follow-up to profile.gyld.py and indexverdict.gyld.py. Owner requested a performance probe only. Scratch comparison against 06026a13a without grammar reuse. For normalized pairs use the larger dependency ID to index a single cached first partner and result. Retain hash fallback on collision. No production change."""
    observations = """Local synthetic release medians over eight paired rounds after warmup, varying order. Peel at 64 and 256 took 12.26 to 8.11 and 55.87 to 35.10 ms. Projected took 20.47 to 19.33 and 92.48 to 85.38 ms. At 256 peel won eight pairs and projected six. Measured work counters matched. Two kernel tests and a synthetic 512-merge collision probe passed. Limited evidence without full conformance."""
    tradeoff = """Projected 256 used 3.15 MiB more live allocations in the separate allocation probe and median process peak RSS grew 4.69 MiB. A late merge can require eight bytes per slot through the largest ID. The branch-heavy control slowed from 31.73 to 32.87 ms, losing seven pairs. Retain the current merge implementation. Consider sparse or bounded storage and repeat the controls before any adoption. This opportunity does not block grammar reuse."""


@model
class MergeProbe(Component):
    ledger = use(Ledger)
