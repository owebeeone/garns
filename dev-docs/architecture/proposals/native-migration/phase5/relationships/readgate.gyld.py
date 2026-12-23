"""Phase 5 | Public application read acceptance"""
from gyld import Component, model, use


class Ledger(Component):
    authority = """DRAFT implementation review following providerreadsverdict.gyld.py. The owner approved distinguishing open generic declarations from concrete reads, requiring a concrete counterpart for each and retaining zero pending checks. Only application acceptance tests, synthetic regression tests and evidence change. Compiler, reports, dependencies, translations and source models remain unchanged."""
    checks = """Within each validated library report, an incomplete read is admissible only as an unbound declaration with empty instance, bindings and arguments and a fully instantiated nonempty instance of the same declaration ID, kind and name. The concrete instance can precede or follow the declaration. Never excuse a failed instance via another creation. Analysis admits only fully instantiated reads. Require complete reports and no pending obligations even for canonical entry points. Preserve coverage status, specialization and CLI outcome checks. The report mechanism and coverage findings stay visible."""


@model
class ReadGate(Component):
    ledger = use(Ledger)
