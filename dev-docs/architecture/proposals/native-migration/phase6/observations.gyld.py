"""Phase 6 | Observable checks following inspectionverdict.gyld.py."""
from gyld import Component, model, use


class Migration(Component):
    mandate = """The owner requested an audit of all 354 legacy tests, migration of missing observable assertions to Rust and two independent reviews. Preserve Python-specific checks in the active legacy group. Baseline garns 4c9d8350c5656d46059be58861a2dae270a794b1. Only native and native-backed tests, test audit tooling, review records and pin may change. No compiler, product API, dependency, grammar, application or retirement changes."""
    audit = """Run tools/run_tests.py legacy --list and unit --list separately. Supply their outputs to tools/legacy_observations.py in that order. Compare legacy IDs against the baseline and retained IDs with the removal rehearsal. Links include named counterparts, fixture numbers, historical vectors, direct resolver inspections and related tests. A matching name or related suite is a navigation aid only. Context entries describe low-level tests of separately constructed Python objects, injected collaborators, callback causality or evaluator internals. The index is not a count of equivalent assertions."""
    method = """Review the methods and shared helpers, including 39 inherited tests. Compare original synthetic inputs against candidate_carryover.json and Rust historical cases. Probe full native checks for candidate-only programs. When stages disagreed, compare the full Python resolver and reviewed exceptions in acceptance18.gyld.py. Empty implementation families and malformed integer operands follow those decisions. A predicate body using Unknown fails both full checks, so isolate named binding with a valid body as well. Tests prefixed outcome_for preserve legacy case names for fixture traceability and assert the promoted outcome only. Compiler-internal rejection objects and speculative usage callbacks remain in legacy."""
    selected = """Use selected analysis for the six concept boundary cases that need world context. The receiver control with a method call in operation returns reports unchecked operation result in library mode, but succeeds in selected analysis. Verify each receiver by swapping the call, checking the signed reference target and reading both bound Boolean values through the graph. Test selection sites, constant bindings, owner-sensitive read dependencies, graph visitors and static error positions separately from success codes. Direct Rust tests compare target terms through bundles, shared inheritance, projection, and aliases with distinct-owner controls."""


class Limits(Component):
    evidence = """The Rehearsal uses the inspectionrepair.gyld.py omissions. Retain legacy until disposition of nonportable evidence. The native report omits both individual rejection reasons for the two failed candidates, omits some creation sites and uses a generic predicate message. Preserve and review these differences before deletion. The original representation and backend checks also assert explicit non-proof flags not present on the native check route. Native tests check acceptance, ranges, decoded literals and rejections. Do not infer codec or version proof."""
    remaining = """Reference accounting in standalone InstantiationContext, private callbacks, speculative caches and Python identity and freezing checks remain active. The native report lacks Python's complete relation_checks query tree, including join uniqueness annotations and helper bodies. Tests cover native rejection, selected dependency links and owners, not the same serialized details. Determine whether those observations are required outputs, or migrate the missing evidence through a separately authorized producer change. This limits retirement, not test-only landing. Keep earlier historical tooling and prototype holds."""


@model
class Observations(Component):
    migration = use(Migration)
    limits = use(Limits)
