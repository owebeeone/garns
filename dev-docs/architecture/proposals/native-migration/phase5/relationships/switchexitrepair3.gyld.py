"""Phase 5 | Owner-authorized SwitchExit third local remediation"""
from gyld import Component, model, use


class Scope(Component):
    authority = """DRAFT. Following the two-round stop in switchexitrepairverdict.gyld.py the owner directed one additional combined pass across the eight gaps including the two checker cases. See SwitchExit-RemPlan-3.md, SwitchExit-ReviewCode-3.md and SwitchExit-ReviewState-3.md for the concrete cases. Keep ../../plan.gyld.py Switch and Review, ../result.gyld.py Authority and the accepted performance disposition. GARNS native resolver, graph publication/import, tests, review evidence and workspace lock only. No change to the parser, application translations, Python product, dependencies, SQL backend or Phase 6."""
    members = """Code 1–2 and State 3–6. Reuse checked field types, declared origins and relationship targets for use fields and modified identities. Treat resource members as ordered syntax on the resource, without adding synthetic fields to its row. Check resource use members in the target frame. Check plain trait fields in their own frame and publish them in the trait and world inventories. No new trait inheritance or execution semantics. Check valid and missing types, invalid defaults, suffixes, and round trips in test_switch_fields.py, test_runtime_repairs.py and native/resolver/tests/trait_use_and_open_fields.rs."""
    generic = """Code 3. Preserve the open record formal and fixed unary constructors in the declaration graph. Require the existing proof for symbolic admission and keep selected substitutions separate. Exercise list, set and optional, verify concrete argument identity, and retain rejection of genuine unresolved member and default obligations. This does not waive the zero-pending requirement."""
    expressions = """State 1–2. Retain admitted union, defaulted and literal arguments on typed identity clauses. Validate structure on import. Preserve the existing checker proof for exact-union integer fallbacks without using zero as an admission condition. Check malformed separator and literal controls and compare accepted 1 with constrained-out 10. This does not make the graph importer a second evaluator. No change to the version or numeric conversion policy."""
    review = """One local patch against GARNS 6b97b58. Require independent Code and State replay, including all eight examples, negative controls and broader switch fidelity. Confirm full installed and blocked routes, application and native regression evidence in the merged verdict. Any remaining blocking findings return for owner disposition."""


@model
class SwitchExitRepairThree(Component):
    scope = use(Scope)
