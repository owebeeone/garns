"""Publication checkpoint under result.gyld.py Authority and ../../plan.gyld.py Switch.
Read the verbatim Publication-ReviewCode and Publication-ReviewState reports
(unnumbered, -2, -3, -4) and Publication-RemPlan, -2 and -3 in this directory.
"""
from gyld import Component, model, use


class Disposition(Component):
    status = 'NO-GO at GWZ b5427c487e529d2578ffdd7afe965210c94e58ac and GARNS f2e7604951253271d984185255195c3407085cd6. Both final reviews block on the same importer defect. No acceptance advance. The previous Phase 5 query and consumer reproductions now pass. Hold Switch and Phase 6.'
    blocker = 'Code P2-4 and State P2-6. In tests/test_graph_publication.py test_callable_local_edges use text=="xyz" for IsLong. Both intact views lower to the same SQL. In graph JSON delete literal from the string expression and set view to structural. With its type intact this raises E_GRAPH_FORMAT. Also clear result_type and import succeeds, then PostgreSQL lowering raises ProbeUnsupported for string. Independently repeated in the installed wheel.'
    action = 'The review-loop local exception is exhausted. Request owner disposition for a focused correction. In native/resolver/src/resolved_graph/import.rs validate required runtime text edges independently of optional type outside raw binding heads. Check the other literal categories systematically with missing, wrong and intact links. Recheck SQL, template captures and malformed imports and obtain independent review. No changes to parser, external systems or SQL backend required by this finding.'


class Reviews(Component):
    first = 'dc9bc70 at 80d9750. Four P2 reports. Code P2-1 external view closure architectural, State P2-1 runtime defaults local, shared P2-2 validation owner local. A fresh pair replayed these after the provider change.'
    second = '501d2ce at fd9445e. All first-round reproductions closed. Three local P2 reports. Shared P2-3 foreign callable references and State P2-4 missing input edge.'
    third = '9b6b861 at b3d801d. Prior defects closed. Code GO. State found two local P2s for orphaned parameters and omitted numeric literals. One final local correction under step 5.6.'
    fourth = 'Disposition tuple. Orphan and integer cases closed. Two local P2 reports on one open string variant. Four review rounds, eleven P2 reports counting duplicates and recurrences, zero P0, P1 or P3. No known release escape. No push, merge or phase advance.'


class Verification(Component):
    consumers = 'cases.tsv lists 17 concept, 3 target naming, 2 template and 9 PostgreSQL errors. Individually replayed on the final build, including named subtests. Live and imported results matched all 31 rows. The four consumer modules passed 53 tests on both runs. Full unit passed 1099. Under concurrent builds at 501d2ce the flat list parser timing ratio reached 10.2867 against 8.0. Later full runs passed unchanged. No parser edits or threshold adjustments.'
    blocked = 'Installed offline release abi3 wheel for macOS arm64 in fresh CPython 3.13, SHA256 83d1e3ead9ce0191ca101d57e2d3b1dee270d1dea561b937b267ad6d56e67e61. Passed 118 tests with lark, garns.frontend, garns.values and garns.resolved_graph.adapter blocked, including loaded snapshots, installation failures, selected analysis, publication, concepts, parser, pack syntax and golden matrix. CLI parsed 144 nodes, analyzed both targets completely and checked the expected two errors and four dependent obligations.'
    isolation = 'Also replayed the 27 distinct methods covering the 31 rows in each mode with those imports blocked from startup in the clean install. A temporary harness omitted historical fixture imports, legacy class setup and only the Python Symbol identity prelude of the large integer case. It used garns.parser directly and garns.constant_types for DTOs. JSON mode wrapped both from_documents and resolve_garns with to_json and from_graph_json. Kept graph and output assertions including expected.sql. The unadapted historical suites still require Python fixture support.'
    corpus = 'All 22 pinned graphs import and reserialize unchanged. 21 live outcomes byte-identical. One additive multiline start delta independently checked against source as recorded in result.gyld.py Contract. Both graph code generation checks passed. The locked offline release engine and resolver test run passed 566 tests against the final product snapshot. The temporary build also supplied the historical causal contract at its old include path. No historical pins changed.'
    scheduler = 'Conformance replay on 9b6b861 passed 831 reviewed cases. The only subsequent native diff is importer validation. 155 GAP captures including 27 superseded remain distinct from passes. No historical Python variadics oracle. For scheduler_variadics row 884 A fails E_ALIAS_LIMIT at 1:132 and Good completes. Independent depth-five justification remains open. Rows 886 and 887 in opposite orders fail D alone at 1:219 with E_ARGUMENT_KIND without related notes. Reconcile D-23 at 1:348 and forwarding provenance before sign-off.'
    limits = 'Carry the other limits of ../verdict.gyld.py Verification forward. A synthetic identity field with inverse children deletion cascade still reaches E_GRAPH_UNSUPPORTED. Full inverse, mutation, runtime predicate and deployment coverage, proposal fingerprints, generic transport and diagnostic parity need separate proof. Extend the relevant native checks and independent fixtures before Switch sign-off. No broader authorization inferred.'


class Performance(Component):
    growth = 'Registry 2377e8f3517c1bfdb2a334881151d945dc4f57ddf389a3f710452926a6d95b63, six exclusions preserved. All 102 pairs matched all 60 work counters within existing limits. Work digest 3f69da0b707a9b8935be7dd966698cdf226e49a5fa33d02901a6ead6dc8a5b85. Recombined 1224 order checks, digest 24bf4e194123a88151d1f73454ce36b24cc3f5f8e218144209cd76058d0779ca. Used publication development builds before the importer remedies. These checks exercise the scheduler. Eight independent cross-host controls were not repeated.'
    method = 'Combined first 40 and remaining 60 unsplit pairs with two supports pairs. For supports/positive and supports/work:consumers used whole Recorded and Reverse, contiguous blocks of up to 128 for OneSessionPerQuery at 513 and 2049 with the 300-second guards and final/orders.py combine. Redundant exploratory run stopped. Shared constructor A and B returned Integer in both directions on final archive.'
    comparison = 'resolver-samples.txt gives round, workload, size, old Boolean and microseconds. Same temporary archive recipe and da8c30ea comparison as ../verdict.gyld.py Performance, with the guard pinned to f2e7604. Exclude warmup. At 64 and 256 the median ms for scheduler/work:peel were 4.224 and 15.790 historical versus 28.902 and 147.415 candidate. For scheduler/causal_work:x14_projected they were 10.433 and 43.092 versus 41.953 and 197.026. Both resolver-only slowdowns persist.'
    end_to_end = 'samples.txt uses the columns and commands in ../verdict.gyld.py Performance. Nanoseconds. Three batches alternating historical 554569bd and native for each workload, same host and synthetic main.garns. One excluded warmup process then five cold process totals and nine repeated commands after warmup per side. Includes parsing and conversion. Key results checked, including expected check failures. Reports and publication coverage differ. No general speedup or owner agreement on a threshold inferred.'
    elapsed = 'Median of batch medians in ms for cold process and repeat command. Batches 1 to 3 selected analysis historical 1153.279 and 252.435, native 82.444 and 1.432. Whole check historical 1172.643 and 250.526, native 83.335 and 1.456. Mark this initial check comparison inconclusive because the second native repeat batch median of 1.307 departed over ten percent from 1.456. Keep all samples and repeat the matched check batches.'
    repeat = 'Whole check controlled rerun, batches 4 to 6. Historical 1152.705 and 244.602 ms. Native 81.282 and 1.306 ms. All four batch series within ten percent of their respective medians.'


@model
class PublicationVerdict(Component):
    disposition = use(Disposition)
    reviews = use(Reviews)
    verification = use(Verification)
    performance = use(Performance)
