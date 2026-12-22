"""One coordinated Phase 5 pass following emptylistsverdict.gyld.py."""
from gyld import Component, model, use


class Scope(Component):
    authority = 'DRAFT. Owner requested one implementation agent manage the shared Phase 5 issues together. Scope covers transaction time defaults and related updates, named derived declarations, derived expressions, predicates and queries. GARNS Rust checker and affected graph handling, synthetic regression tests, review records and managed workspace pins only. Preserve parser, applications, dependencies, historical expectations, SQL and unrelated edits. No phase exit.'
    provenance = 'Use the Python 554569b corpus comparison from parity.gyld.py. Paired synthetic library and selected replays accepted scalar defaults, named sets, optional equality, matches, selection and exists examples, but also wrong arguments and wrong element types. Preserve checked identity, explicit failure and the applied type constraints. Never infer validity from missing diagnostics alone.'
    clock = 'native/decl/src/declarations/collect.rs registers transaction_time as a builtin. Python frontend/semantics.py returns Integer by default for this builtin group. tests/test_protocols.py uses an Integer target. KubeRiva uses a Text intent through a declared alias, sometimes optional. Treat zero-argument use with those carriers as a focused compatibility inference. No reading a clock, choice of units, timestamp validation or new runtime protocol.'


class Baseline(Component):
    source = 'GARNS dbb499d, GWZ 2de99e5. Measure library and selected reports independently on the same thirteen applications as emptylists.gyld.py. Compare source-qualified diagnostics including multiplicity, obligations and exits. Retain every historical capture.'
    groups = 'Of 2461 rows, 1061 fall into the initial groups. There are 150 clock defaults across 75 sites, 31 additional clock lines, 250 simple member errors, 236 invalid derived expressions, 167 invalid predicate expressions, 169 unsupported query bodies and 58 invalid query expressions. These counts are observations, not independent defects or a mandate to accept all forms.'


class Implementation(Component):
    scope = 'Resolve the clock by builtin identity, check its destination and restrict updates to a direct keyed record event. Admit named text sets, scalar forms and applied member aliases, direct typed host calls, membership and selected carrier comparisons. Bind resource selections and nested existence tests locally. Retain links for supported graph forms and validate them on import.'
    limits = 'Partial coverage. External resource type terms, complex derived bodies, multistep navigation, decimal predicates, authority clauses and graph publication for signatures, stored defaults and change handlers remain limited. Report acceptance and graph publication are separate. Preserve unsupported outcomes outside the implemented shapes.'
    tests = 'native/resolver/tests/runtime_parity.rs plus isolated public API probes, installed regression gates, locked resolver and paired application reruns. Record residuals and reviewed disposition in combinedruntimeverdict.gyld.py.'


@model
class CombinedRuntime(Component):
    scope = use(Scope)
    baseline = use(Baseline)
    implementation = use(Implementation)
