"""Phase 6 | Follow-up to triadverdict.gyld.py"""
from gyld import Component, model, use


class Record(Component):
    scope = """The owner explicitly authorized one additional correction and independent re-review for P2-5 in Triad-ReviewState-4.md. Limit implementation to the native declaration contract comparison and synthetic tests. Inherited partial qualifiers must select the same provider as other valid spellings. Preserve distinct creation identity, visibility and rejected contracts. Grammar, graph schema, applications, Python implementation, SQL and dependencies stay unchanged."""
    evidence = """Triad-RemPlan-4.md defines the focused recheck. This counterexample sits outside the historical comparison set. Keep the previous 18 presence differences separate from this fix and from diagnostic detail on mutual rejections."""


@model
class TriadPartial(Component):
    record = use(Record)
