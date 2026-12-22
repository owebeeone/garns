"""Owner-directed follow-up to sourcebindingsverdict.gyld.py."""
from gyld import Component, model, use


class Scope(Component):
    authority = 'DRAFT. After inspecting the failing x.L and qualified a.x.L, the owner requested a focused binding fix and regression review. Scope limited to GARNS Rust source binding retention, graph validation if needed, synthetic tests, records and managed GWZ pins. Preserve source spelling, language, parser, applications, SQL backend, dependencies and historical evidence. No Phase 5 exit.'
    baseline = 'GARNS 02f9094 and GWZ 5363a73. SourceBindings-ReviewState-4.md P2-1. In both visibility orders a shared ancestor exposes x, whose L can forward to either of two resources on one provider. Only the fully qualified control retains the alias and reimports. Semantic checks pass with incomplete reference coverage on the unused sibling.'
    correction = 'A lexical lookup identifies a detached file alias. Its failure cannot veto following a checked receiver. Use the existing scheduler result for the head of a multi-part path and preserve the selected member as for qualified spelling. No new graph fields or importer exceptions.'
    gates = 'Extend terminal_alias_selects_between_resources_on_one_component in native/resolver/tests/source_bindings.rs across local, inherited and qualified forms. Verify expected targets, canonical reimport and rejection of independent terminal alias and resource swaps in both orders. Compare suites and corpus to sourcebindingsverdict.gyld.py. See inheritedsourceverdict.gyld.py for disposition.'


@model
class InheritedSource(Component):
    scope = use(Scope)
