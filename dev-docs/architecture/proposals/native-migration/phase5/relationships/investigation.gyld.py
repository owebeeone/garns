"""Investigation following verdict.gyld.py and Relationship-External-Replay.md. No implementation authority."""
from gyld import Component, model, use


class Evidence(Component):
    scope = 'Owner asked what is needed after the relationship NO-GO. Inspection and synthetic probes only at GARNS eeded967335f91e5c75cd8f698896b5fc6f69930, using the wheel from verdict.gyld.py. Product, parser, dependencies, backend and other projects remain unchanged.'
    publication = 'Resource.inverse_fields in garns/resolved_graph/api.py promises logical path order. Repository search found bindings and tests but no production consumer choosing a match from this sequence. Current capture requirements/application_2.gyld.py Identity excludes allocation history, incidental traversal and source coordinates. The shared target and two parent field identities survive transport. The reverse list is derived in resolved_graph/mod.rs index_inverses. Ties outside inventories remain unresolved.'
    comparison = 'Ran tests/test_frontend.py FrontendTests.resolve with retained Python semantics and native parsing against native snapshot check and analyze. Add import "shared.garns" as S and query q(){select {S.d.Rows.kids}} inside App with the import at file scope in the external replay. Declarations alone pass both. Lookup produces E_INVERSE_AMBIGUOUS in Python and E_MEMBER in Rust.'
    controls = 'For a world with public R and Rows and zero, one or two distinct public child resources with parent:identity[Rows] inverse kids, query q(){select {Rows.kids}} gives Python E_MEMBER, success, E_INVERSE_AMBIGUOUS respectively. Rust gives E_MEMBER throughout. Ordinary Rows.id succeeds in Python and gives E_MEMBER in Rust. Parameter control query q(p:identity[Rows]) {select {p.id}} gives native E_NAME for p. The from Rows as p show id=p.id control hits E_NATIVE_REPORT_UNSUPPORTED. These controls isolate broader query coverage gaps.'


class Recommendation(Component):
    index = 'Retain ordered enumeration separately from lookup. Keep logical path first. Replace coordinate and arena ties with deterministic positions from explicit ordered roots and declaration inventories, extending to external owners through ordered references with cycle and alias handling. Prove coverage for every tied field before assuming existing transport suffices. Test the prior world and external replays, renamed node IDs, permuted object keys and source layout. Do not choose a semantic winner by position.'
    lookup = 'Follow ../../../phase1/routes.tsv row R, garns/frontend/resolver.py and associations.py and tests/test_relationship_instances.py as historical evidence. Restore ordinary resource row members first. On a miss resolve inverse names in Rust at the use site, filtering accessible selected providers by exact endpoint and deduplicating aliases by source resource identity and field. Require E_MEMBER for no match, list of identities of the selected child resource plus a read dependency for one and E_INVERSE_AMBIGUOUS with sites for multiple. Do not reject declarations alone. Retain the checked result for publication. No repeated semantic lookup on import.'
    gates = 'Separate focused ordering review from semantic parity. Test hidden providers, distinct creations, reexports, declaration order, real field precedence, independent library and selected diagnostics, and live and restored dependency links. Track parameter binding, component constraint and broader query forms separately. No change to the NO-GO or Switch HOLD.'


@model
class RelationshipInvestigation(Component):
    evidence = use(Evidence)
    recommendation = use(Recommendation)
