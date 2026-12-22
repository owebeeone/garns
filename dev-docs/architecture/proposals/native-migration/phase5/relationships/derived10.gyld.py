"""Phase 5 | Named same-row calculations in resource uniqueness"""
from gyld import Component, model, use


class Ledger(Component):
    authority = """The owner explicitly approved deterministic named calculations over the same row for uniqueness after the open proposal in formatobjectverdict.gyld.py. This supersedes the earlier stored-only choice for uniqueness in keyless.gyld.py. Identity, source and view keys retain their existing checks. No new proof of join uniqueness follows from a calculation."""
    scope = """The five Open edX declarations accounted for ten E_MEMBER diagnostics across check and analyze. Each calls a pure host function over a stored field. The Rust resolver admits a direct named member with an explicit scalar key type and one direct pure host function call taking one or more positional stored field names from that record. Existing host checking verifies arguments and result. Compound keys preserve the other paths. Resource constraint syntax and the separate derived declaration survive graph publication without creating a stored field."""
    limits = """This is a conservative implementation choice. Nested calculations, chains, projections, context reads, clock access and calls without row inputs have no proof here. A pure host declaration is a contract. The resolver does not execute the host, certify collation behavior or enforce uniqueness in SQL. No grammar, application, Python or dependency changes."""
    evidence = """native/resolver/tests/derived_unique.rs exercises both modes, graph JSON round trips for single and composite keys, duplicate paths, identity, source keys, join rejection, cycles, external inputs, type mismatches and non-scalar results. The combined workspace passed native check and analyze on the Open edX documents with no diagnostics. Predicate and query fixes are separate contributions. This focused evidence grants no phase exit."""


@model
class Derived10(Component):
    ledger = use(Ledger)
