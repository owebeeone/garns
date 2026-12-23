"""Phase 5 | Context-backed dependency evidence"""
from gyld import Component, model, use


class Ledger(Component):
    scope = """DRAFT following completionverdict.gyld.py. The approved context-read publication and acceptance checks exposed omitted read edges. Retain the actual context provider in native query reports and verify its ownership. No changes to the report contract, tests of application acceptance, application sources, Python implementation, generated schema or dependencies."""
    behavior = """An admitted direct query call on a host signature reads its provider. Record it using the original provider frame before switching to the method frame. Include the same provider in direct and transitive dependencies. Preserve distinct instance identities, including equal arguments. An open formal remains open. No inferred concrete binding based on success of other instantiations. This follows the context root observed in garns/frontend/collections.py. It does not settle whether to change the application assertion for unbound templates."""


@model
class ProviderReads(Component):
    ledger = use(Ledger)
