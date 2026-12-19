"""Focused publication redesign following ../verdict.gyld.py and ../../plan.gyld.py Switch."""
from gyld import Component, model, use


class Authority(Component):
    ruling = 'After the Phase 5 NO-GO at GARNS a162bb2 and evidence 164ae88, the owner explicitly authorized focused redesign and implementation of native graph publication. Retain the selected session facts and one live and imported contract. Address all 31 consumer errors. Commit and independently review before advancing.'
    scope = 'GARNS native selected semantic facts, graph arena, transport and bindings including the graph binding file in native/parser, Python graph integration, affected consumer tests and documentation. Parser behavior, external dependencies, SQL backend, unrelated guide edits, Phase 6, push and merge excluded.'


class Publication(Component):
    decision = 'Use the selected walk to retain typed references keyed by declaration and bound environment. Publish owned declarations with their original owners and share providers by instance. Graph handles refer to arena identities. Use the existing generated graph vocabulary for portable edges. Import validates categories, order, owners and dangling edges without performing language work. Consumers read immutable results.'
    gate = 'Reproduce the reviewed query. Check positive and malformed imports, the four historical suites and blocked language paths. Preserve the 22 pinned outcomes. Repeat the Switch tests and performance checks. Independent Code and State review on the exact revision. No parity waiver for unsupported shapes.'


class Contract(Component):
    routes = 'Source selection, native document resolution and checked snapshots use the selected analysis frame. Keep the parser unchanged. Typed runtime predicates and predicate formation under supports are distinct from constant evaluation. Retain selected concept use, dependency and callee edges, inherited environments and naming evidence before publishing. Reuse field, resource and creation observations. Unapplied type guards are authored data. Dependent member obligations still block completion.'
    compatibility = 'Graph binding v3 requires the new native classes. Generated graph v1 adds an optional character start offset and relation details for source and view definitions. Regenerate using tools/generate_resolved_graph.py with pinned Taut 0.11.1 and the existing explicit graph-contract probe. External compiler and probe helpers remain unchanged. Historical JSON is still read and written as supplied. Stale installations must rebuild.'
    deltas = 'All 22 program and outcome pins preserved in tests/switch-goldens.tsv. Compare live and imported outcomes using tests/test_switch_goldens.py. Only resolved_graph/application.resolved.garns.json gains start for multiline selected declarations. Derive each offset from the pinned source, line and column, then compare the entire canonical document. A unique constraint now publishes with its syntax. A missing imported field type now gives E_NAME at the defining file and line instead of a scheduler coverage error. The earlier failures remain in GARNS 164ae88.'
    tests = 'cases.tsv records each previous unit error including distinct subtests, its observed failure and tested behavior. Replay the named unittest methods individually, then repeat with from_documents wrapped before importing the consumer to import live.to_json(). The checks include the original SQL expectations. Historical modules may still import old test fixtures. Six private resolver accesses in test_concepts_graph use native analysis rejection counts, complete state and immutable before and after graph JSON. No Python resolver exposed. These check observable stability, not internal cache contents.'
    installation = 'The blocked clean-install suite includes tests/test_graph_publication.py and tests/test_concepts_graph.py. Cover the reviewed query, checked snapshot and source agreement, dependencies, inherited and external providers, multiline origins, packs, naming, exact SQL lowering and malformed import. Rust owns evaluation. The historical evaluator continues to import the shared immutable value classes and their existing convenience operations until Phase 6.'
    limits = 'Candidate for review only. No completeness claim for every combination of target language forms. Keep the three scheduler_variadics gaps, other conformance gaps and the broader selected-analysis limitations in ../verdict.gyld.py visible. No owner approval of speed thresholds, historical implementation deletion or release. See verdict.gyld.py for current checks and findings.'


@model
class PublicationResult(Component):
    authority = use(Authority)
    publication = use(Publication)
    contract = use(Contract)
