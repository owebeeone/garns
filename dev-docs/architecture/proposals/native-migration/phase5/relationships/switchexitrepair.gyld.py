"""Phase 5 | Selected graph publication and import repair"""
from gyld import Component, model, use


class Evidence(Component):
    scope = """DRAFT for SwitchExit review 2. Owner directed remediation and independent re-review of switchexitverdict.gyld.py and SwitchExit-RemPlan.md under the existing Switch contract in ../../plan.gyld.py. Graph construction, retention of checked bindings, native import, regression tests and review records only. Parser, application translations, Python product, SQL, external dependencies and Phase 6 remain outside this repair. Performance acceptance stands."""
    findings = """Replay each original counterexample from SwitchExit-ReviewCode.md and SwitchExit-ReviewState.md. Code 1–2 and State 1 cover documented and modified members through both entry routes in tests/test_switch_fields.py. Code 3 and State 2–4 cover applied rows, provider-owned records and typed identities in native/resolver/tests/selected_record_publication.rs. Keep ordinary fields visible with their declared types. No synthetic identity paths or new default-value API. Validate generic environments, owner edges and identity clauses before imported data becomes visible."""
    applications = """The 13 entry failures also exposed missing inventory categories, predicate argument types, nested query selections, source projections, relationship-key reads and derived expression links. Retain checked context in the native graph, including presence narrowing and sibling references. Test the existing positive and malformed cases plus the changed expectations in test_composed.py, test_operation_effects.py and test_graph_publication.py. The prior rejection expectations for supported publication paths now require round trips. Run resolve_garns on every coverage entry and require a complete graph and equal serialized contents after reimport, separately from report validation and application acceptance."""
    limits = """Graph identity is scoped to a checked graph. Import checks structural evidence and cannot reconstruct original source intent when multiple structurally valid providers exist. Typed identity publication covers static names and qualified paths. Contextual number support here is bounded to the zero fallback used by the application expressions. Other contextual numeric branches can remain unsupported for graph publication. This is not a claim that every checked expression can be published. Assess these boundaries against the actual switch requirements. See switchexit.gyld.py for the route probes and switchexitverdict.gyld.py for existing work counts. Verification is pending until the verdict record."""


@model
class SwitchExitRepair(Component):
    evidence = use(Evidence)
