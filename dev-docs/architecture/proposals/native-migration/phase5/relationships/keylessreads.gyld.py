"""Phase 5 | Keyless row checks and occurrence mutations"""
from gyld import Component, model, use


class Ledger(Component):
    scope = """Resolver correction after afterdefaultsverdict.gyld.py. The owner's later rulings approve the explicit keyless resource prefix and supersede the read-only proposal in keyless.gyld.py. Permit repeated appends, updates with explicit WHERE and removals with explicit WHERE. The application supplies the criterion. This subject covers Rust library checking and selected analysis. See keylessdispatch.gyld.py for target and identity admission. No storage execution or new application policy."""
    reads = """Both modes require a declared record row. An empty ordinary resource body does not declare a keyless resource. Reject identity and unique clauses on the explicit form. Other keyless body members and conformance remain unsupported in this increment. Keep endpoint identity types, nullability and deletion modifiers. Reject incoming identities and inverse roles yielding identities of occurrences. A bare occurrence cannot be used as an identity operand or supply a unique right join key. Scans, projected fields and correlated reads retain the selected resource and row."""
    writes = """A new effect appends one occurrence, even when an earlier effect supplied identical fields. Require direct field assignments and check omissions against optional or defaulted fields. Set with an object patch and remove require one keyless resource and an explicit Boolean filter evaluated with row and operation parameters. The filter describes every matching occurrence, including duplicates. An explicit true condition is allowed. No implied single-row address, preservation clause, implicit deduplication or uniqueness rule. Keep the effective resource and checked source bindings for publication."""
    evidence = """native/resolver/tests/keyless_reads.rs exercises both modes on declared scans, correlated reads, key rejection, invalid rows, incoming and inverse identities, duplicate appends, missing and conflicting fields, typed updates and removals, nullable predicates, wrong members and missing filters. The query_clauses and runtime_parity suites provide compatibility cases. These checks do not execute mutations. Publication of filters using extra relationship traversals, nested sources or called slots is explicitly unsupported until the importer can verify those bindings."""
    follow_up = """An existing mode difference remains outside this correction. Before these changes, CAPE library checking permitted ordinary resources with no identity, whereas selected analysis required exactly one. See afterdefaultsverdict.gyld.py results and the selected traversal in library/analysis.rs. Consider separate review of when ordinary declarations must supply identity evidence, including associated declarations. This does not block explicit keyless resource checking."""


@model
class KeylessReads(Component):
    ledger = use(Ledger)
