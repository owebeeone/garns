"""Focused follow-up to ../verdict.gyld.py Disposition and ../../../plan.gyld.py Switch."""
from gyld import Component, model, use


class Authority(Component):
    decision = 'After the NO-GO filed at GARNS c0f3c49 the owner authorized a separate correction of Publication-ReviewCode-4 P2-4 and Publication-ReviewState-4 P2-6 and explicitly requested the dual review loop. Modify only the Rust graph importer, tests and review records. Parser, SQL backend, dependencies and other parity work are reference-only. No Phase 6, push or merge.'
    boundary = 'Require a typed value edge for runtime literal syntax even without a result type. Keep binding heads raw, preserve empty text and accept omitted optional types. Reject incompatible scalar categories and conflicting supplied builtin types. This structural check does not establish source truth or require language evaluation.'


class Evidence(Component):
    reproduction = 'In tests/test_graph_publication.py use text=="xyz" in IsLong and remove the string expression literal, setting view to structural and result_type to null. Original import succeeded and PostgreSQL lowering raised ProbeUnsupported. The new suite produced ten failed assertions before correction, including the empty string and redirected type variants.'
    gate = 'Check intact SQL against fixed expectations for live, reimported and type-omitted graphs. Reject missing and mismatched edges at import with E_GRAPH_FORMAT. Check the publication, golden, concept, template, naming and PostgreSQL suites and obtain independent Code and State reviews. See verdict.gyld.py for the disposition. This checkpoint alone cannot approve Switch.'


@model
class LiteralResult(Component):
    authority = use(Authority)
    evidence = use(Evidence)
