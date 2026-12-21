"""Switch implementation for reportv2.gyld.py and reportv2verdict.gyld.py."""
from gyld import Component, model, use


class Delivery(Component):
    scope = 'DRAFT. Owner instructed continuation on 22 December 2026 after the accepted contract and the explanation of compiler output, consumers and tests. GARNS Rust reporting, necessary retention of receiver choices, Python integration, harness, consumer assertions, documentation and review evidence. No change to language rules, scheduler policy, parser, graph format, external dependencies, SQL, user guide, separate compatibility defects or phase authority.'
    rationale = 'Before this revision neither snapshot identified its schema. A selected application could disappear when a member reduced to its carrier. For example Wrap[Text].Item can leave only Text. Retain an applied receiver by syntax site and environment on successful member access in library sessions. Only project from checked expressions and published choices. Keep creation sites, primary frames and selected frames distinct. Walk already observed view inputs to close reads. Readers validate before writing. FRONTEND_REPORT_V2.md documents the layout and field mapping. Preserve historical controls and exercise native routes with tools/report_harness.py.'
    limits = 'Selection summaries cover observed and published applications. No tracing of speculative candidates. Nested arguments summarize by enclosing use, repeated identical observations can coalesce. Keep the existing selected component rejected_candidates scalar used by test_concepts_graph, distinct from the removed rejection log. Existing unsupported constructs remain errors. No equal-output timing claim, full compatibility claim, phase acceptance or retirement.'


class Evidence(Component):
    tests = 'Synthetic tests/test_report_v2.py covers both consumers separately and together, repeated and fresh snapshot results, specialization, implicit defaults, nested and receiver selections, rejected candidates, invalid inputs, identity, read closure, open inputs, strict check and blocked coverage. tests/test_report_harness.py checks removal and ordering mutations. Existing reference, CLI and graph gates remain. Historical inputs unchanged.'
    outside = 'Both migrated public reader tests still fail on all 13 applications. On identical paths the 26 native reports from the previous release build and this implementation match exactly on diagnostics, exit_code, passed, complete, dependent_obligations and declarations, with 27910 diagnostics total. Examples include collection types, runtime constants and unsupported bodies. tests/test_representations.py range case reduced to primitive Instant and Physical with minimum -1000 versus -999 and catalogue mapping still reports unsupported bodies in native check. These are semantic parity blockers for Switch. Separate language work and outcome verification needed. No relaxation of expectations. The separate untracked guide and check_guide.py still mention v1 and need migration by their author before release.'


@model
class FrontendImplementation(Component):
    delivery = use(Delivery)
    evidence = use(Evidence)
