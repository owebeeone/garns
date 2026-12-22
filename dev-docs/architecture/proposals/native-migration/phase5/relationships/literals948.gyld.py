"""Phase 5 | Literals948"""
from gyld import Component, model, use


class Ledger(Component):
    authority = """DRAFT. Fourth implementation increment under owner approval of parity948.gyld.py. See providers948verdict.gyld.py, parity948values.gyld.py A3/C3 and parity948runtime.gyld.py H2. GARNS native resolver, synthetic tests, evidence and managed GWZ lock only. No parser, Python product, application, host, SQL or dependency changes."""
    work = """A3 reuse enum destination checks in construction. C3 admit a nonempty literal for a unique text-keyed map arm with simple labels and type-check the values in caller scope. Object recursion descends a finite value. Preserve exact numeric literals in JSON with ExactNumber as a carrier. No preference for generic objects over record alternatives. The previous E_NAME expectation in test_empty_objects.py recorded missing label support. Preserve the historical test at cd81cf1 and replace that active expectation with positive and negative object checks. H2 check simple conditional guards and both matching branches, including the untaken one, and carry result types through existing expression links. See tests/test_literal_repairs.py."""
    limits = """Keep calls inside derived conditions unsupported until nested typed host calls can be retained. No new conversions, mixed numeric policy, static intent proof or record versus JSON priority. Default and enum graph publication remain unsupported as before. No phase exit."""


@model
class Literals948(Component):
    ledger = use(Ledger)
