"""Phase 5 | ExternalTypesVerdict"""
from gyld import Component, model, use


class Ledger(Component):
    decision = """GO on externaltypes.gyld.py at GARNS 8d1c7c61874de85d3505a3c1b171fb47f66b124f and GWZ 91d77c85b39b33218d1b77ab6b398d1a10079ded. ExternalTypes-ReviewCode.md and ExternalTypes-ReviewState.md independently reported GO in one round. No findings or known review escape on this scope."""
    checks = """Release locked offline tests passed 623 across resolver, engine, values and decl. Installed 259 with retired paths blocked and unit 1239 passed. Full v2 comparison on 13 application pairs preserved exits, 2289 obligations, coverage and read dependencies. Both application readers still fail 26 assertions. Repeated diagnostic extracts match."""
    delta = """All 173 OSF type sites resolved, removing exactly 281 unsupported diagnostics. A dependent check of referent != null now has a known optional carrier and passes. Two relation references added in each OSF mode. No new diagnostic even comparing full notes. OSF now 38 check and 34 analysis errors. Total 1140 including 228 constant rows. Documenso differs only by a consistent +1 shift in late symbol IDs, checked recursively across declaration, owner, id, formal and symbol. Other eleven report pairs unchanged. TenantMind runtime argument remains rejected in both modes as required."""
    followup = """Separate structural signature probes rejected a public extern X for an associated target. Check historical identity and scheduler support before assigning a disposition. Selected contextual declaration graph publication also fails with ordinary Text. Neither prevents external field graph reimport or the targeted checks. Retain both for Switch."""


@model
class ExternalTypesVerdict(Component):
    ledger = use(Ledger)
