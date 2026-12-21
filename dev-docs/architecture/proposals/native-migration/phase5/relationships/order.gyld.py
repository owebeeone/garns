"""Switch correction after verdict.gyld.py. See lookupverdict.gyld.py for independent lookup acceptance."""
from gyld import Component, model, use


class Order(Component):
    authority = 'Owner requested finishing Phase 5 including ambiguity and reviewer findings before Phase 6. Correct Relationship-External-Replay.md within GARNS graph production, transport, import, tests and documentation. External tools are reference only. See current/capture/requirements/application_2.gyld.py Identity and the inverse_fields public contract.'
    decision = 'Retain logical path and first world inventory precedence. For tied external fields pointing at the same resource, rank by the selected component definition with its outer-to-inner creation file and token headers. Reject indistinguishable keys. Neither source coordinates nor opaque wire identifiers supply order. Never use enumeration to resolve an ambiguous name.'
    transport = 'Creation context is unavailable on import. Carry inverse_order only on such ties, contiguous zero-based ranks in the tied group. Older untied JSON keeps its shape. Regenerate previously ambiguous tied exports from source and rebuild bindings. Older strict readers cannot accept the added key. Import checks rank consistency, not authenticity of a coherent reordered document.'
    test = 'tests/test_graph_publication.py test_external_provider_order exercises live and imported order, both input orders, bijective ID reversal, generated records and malformed ranks. See orderverdict.gyld.py after review. No Phase 6 authorization from this result alone.'


@model
class RelationshipOrder(Component):
    order = use(Order)
