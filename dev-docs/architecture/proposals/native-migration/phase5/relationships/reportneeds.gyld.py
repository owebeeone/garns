"""Consumer evidence for referencesverdict.gyld.py. Pre-decision assessment. Options superseded by reportv2.gyld.py."""
from gyld import Component, model, use


class Authority(Component):
    scope = 'Owner asked which historical report information is really needed. Assessment at GARNS b37fc8a, GWZ dad969e. Read tracked code and committed documentation. Exclude unrelated unpublished guide edits. No production, external dependency or baseline change. Static local reader search cannot inventory unknown external users or rule out dynamic access.'
    contract = 'Current capture requirements QualityR6 names garns.frontend.v1 as an external contract. QualityR3Part1 requires promoted-route comparisons with specified exceptions. QualityR5 requires determinism. The December ruling on wording preserves existing fields and structured positions. See current/capture/products/consumers.gyld.py, native-migration/plan.gyld.py Switch fidelity and README.md lines 79–81, 116 and 143. The parser removal ruling does not retire report fields.'
    comparison = 'tools/report_harness.py lines 255–293 compares the whole result. Seven logs may be compared as deduplicated content sets with reference identity normalization where applicable. These are selection_trace, template_applications, candidate_rejections, external_bindings, relation_checks, read_dependencies and representation_checks. This permits differences in repeated work. It does not permit missing entries, omitted fields or arbitrary ordering of diagnostics, obligations or reference_edges. The harness is historical evidence, not a requirement to keep a Python evaluator.'


class Readers(Component):
    runtime = 'garns/_commands.py, library.py and selected.py use diagnostics, coverage findings, obligations, target and file information, completeness, exit status and proposal write inputs. Preserve separate passed, complete and coverage outcomes. The PostgreSQL probe traverses resolved objects and expressions. No tracked backend or migration reader found for the trace logs or intermediate JSON edges. Public JSON export itself remains an external interface.'
    observed = 'corpus_tests/test_public_applications.py 61–91 reads schema, status, diagnostics, pending obligations, read_dependencies fully_instantiated and selection_trace family versus selected. tests/test_validation_cli.py 35 and 61 checks applications and selections. tests/test_library_predicates.py checks selected application names. tests/test_collections.py 203–220 checks dependency and reference relationships. tests/test_reference_report.py and test_native_selected.py exercise locations, identities, bindings, signatures, coverage and target separation. Preserve these observations in any replacement or give readers a migration path.'
    evidence = 'tests/test_generic_declarations.py 167 and test_representations.py 44 read rejection and representation evidence. tools/template_parity.py also consumes internal decision logs. No separate runtime need found for exposing all these events by default. The historical resolutions statistic counts distinct file and name pairs in garns/frontend/resolver.py 460 and 861. Its standalone field appears in test_report_harness.py 53. No direct production calculation located using it. Keep the underlying semantic checks regardless of presentation.'
    edges = 'No tracked production reader located that needs every intermediate receiver or type hop in referencesverdict. Distinguish an executable dependency from the explanation of how it was reached. Keep exact endpoints and source sites, per-consumer coverage and binding identity. Extra traversed references can explain navigation, but must never independently satisfy executable access.'


class Options(Component):
    recommendation = 'If the owner wants a smaller report, define a versioned public result with actionable outcomes, dependency and selection summaries, stable references and output facts. Offer detailed candidate, representation and intermediate reference evidence on request. Drop the file and name count from the new contract unless a reader is identified. Keep regression evidence for actual checking and selection outcomes. Validate both successful and failing examples, command exits and per-field comparisons. Time the same requested output separately from detailed tracing.'
    decision = 'The existing v1 obligation stands until the owner explicitly amends it. Choose between restoring it in full or approving a versioned replacement and deciding whether v1 remains supported. A replacement alone cannot waive v1 parity. Do not label a partial report v1 or invent empty traces. No change authorized by this assessment.'


@model
class RelationshipReportNeeds(Component):
    authority = use(Authority)
    readers = use(Readers)
    options = use(Options)
