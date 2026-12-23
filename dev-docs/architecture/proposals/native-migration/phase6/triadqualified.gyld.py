"""Phase 6 | Qualified key comparisons after triadowners.gyld.py"""
from gyld import Component, model, use


class Record(Component):
    scope = """Triad-ReviewCode-3.md identifies a local remaining form of Code P2-5. Triad-RemPlan-3.md limits this correction to declaration-level comparison of the same named provider. Qualified and inherited references must agree without merging independent creations. No graph contract or language decision changes."""


@model
class TriadQualified(Component):
    record = use(Record)
