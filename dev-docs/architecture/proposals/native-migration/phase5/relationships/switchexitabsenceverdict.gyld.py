"""Phase 5 | Disposition of optional and collection proof repairs"""
from gyld import Component, model, use


class Decision(Component):
    result = """NO-GO. See switchexitabsence.gyld.py, SwitchExit-RemPlan-9.md A through E, SwitchExit-RemPlan-10.md and SwitchExit-ReviewCode-11.md and SwitchExit-ReviewState-11.md including addenda. Independent reviewers verified the four repair areas on GARNS 39e0e8c / GWZ 7c3f6ae and rechecked the test-only correction on 9984068 / 0355bec. Nested optional promotion, conditional absence, empty carrier proofs and external resource operands in supports passed the requested replays. Two additional P2 findings block E."""
    verification = """All 26 application results retained zero diagnostics and pending obligations across both scans. Normalized reports identical to the prior build. All 13 graphs round-tripped with and without Python frontend access. The separate coverage exit remains unchanged. 485 blocked-route tests, six invalid installation controls, 394 installed tests, 1415 unit tests and two reader tests passed. Initial native run had one conflicting expectation for a record-owned optional[T] default null. No payload conversion is needed. Now assert live and imported T and exact serialization, with default 1 and unresolved member controls still incomplete. Rerun passed all 733 native tests."""
    disposition = """Both new findings reproduce on the previous and current builds. Code 1 needs symbolic parameterized alias identity and supplied arguments preserved during publication while checking the substituted target. State 1 concerns list policies containing null or empty lists beneath sets. Resolve the explicit negative in tests/test_nullable_defaults.py and the homogeneous constant boundary in nullabledefaults.gyld.py and constantplan.gyld.py before admitting [null]. Recommend destination-aware field policy proof for optional elements, retaining rejection of nonnullable elements and untyped absence. Recurse through set elements with the declared item type. Return both to the owner under ../../plan.gyld.py Review and the review-loop limit. No waiver or Phase 6 action."""


@model
class SwitchExitAbsenceVerdict(Component):
    decision = use(Decision)
