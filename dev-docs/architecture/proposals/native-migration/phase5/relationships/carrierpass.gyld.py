"""Phase 5 | CarrierPass"""
from gyld import Component, model, use


class Ledger(Component):
    authority = """DRAFT. Implementation scope per carrierrules.gyld.py and carrierrulesverdict.gyld.py. G1/D1 and earlier authority unchanged. Rust resolution and analysis only with tests, local records and GWZ lock. No parser, dependencies, applications, Python implementation, SQL or push."""
    coverage = """Integer literals at the stored field entry use predicate proof only for direct integer comparisons and closed conjunctions across intent layers. The existing admission path remains for unsupported requirements, union arms, nonliteral values and dynamic validations. No new constant interpreter or assertion about runtime execution. Outward projection restricted to intent chains ending at a matching bare scalar in pure validation calls or direct query path equality and inequality. Preserve path terms before nominal erasure. Record comparisons allow signed integer literal bounds with exact numbers. No general arithmetic or new precision policy. Test both directions, optional guards, formats, constrained aliases, wrong types and negative bounds. Compare the 26 pairs at required73verdict.gyld.py."""
    limits = """The 26 decimal union defaults with special values and fractional remainder are outside this proof. Unknown dynamic predicates still require the existing runtime contract. No whole phase exit, no graph format change or general field default publication."""


@model
class CarrierPass(Component):
    ledger = use(Ledger)
