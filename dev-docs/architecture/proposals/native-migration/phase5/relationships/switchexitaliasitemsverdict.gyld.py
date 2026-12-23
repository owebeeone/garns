"""Phase 5 | Applied aliases and contextual collection item disposition"""
from gyld import Component, model, use


class Decision(Component):
    result = """NO-GO on GARNS 81ef4d9792942d130b1421cafdd79ce4da54c630 and GWZ e2421f01c871b5e65cdb0ae9d514684172ac9df2. See switchexitaliasitems.gyld.py and SwitchExit-ReviewCode-12.md and SwitchExit-ReviewState-12.md. Both reviewers confirmed both round 11 replays under SwitchExit-RemPlan-9.md A through E with round 10 controls retained. Code 1 and State 1 coincide. Five distinct P2s block E."""
    regression = """D verified on the committed sources. Offline locked release native tests (syntax, resolver, engine, values, decl) passed 733, installed tests 394, unit 1418, focused 46, public corpus reader 2, Python frontend blocked 488. Six missing or stale installation probes returned status 2 without fallback. Both scans of 26 application reports retained zero diagnostics and obligations and normalized results matched a7ce7a5. Separate coverage exit unchanged. All 13 graphs completed with exact JSON reimport under both installations. Unchanged 76 route probes and 153 positive and 144 negative synthetic controls."""
    comparison = """The lane owner ran the reports' synthetic cases on both installed revisions. Same[T], Const[list[T]], grouped L[T] and repeated L[T] previously stopped at E_INCOMPLETE. These now reach import rejection, unsupported publication, lost alias name and inconsistent sharing respectively. L[T] in either union order already failed publication. The incorrect concrete alias-first union and inconsistent sharing of repeated L[Integer] reproduce on both revisions. No evidence of an application regression."""
    disposition = """Return to the owner under ../../plan.gyld.py Review and the review-loop architecture cap. Recommend redesign of applied alias publication. Carry resolved declaration and provider, ordered actuals and target independently. Traverse all actuals and union packs, including unused arguments (Code 2 and 4). Use resolved outer identity regardless of grouping or arm order (Code 3). Share repeated applications in the same owner context while separating differing arguments (State 2). Validate type formal targets against the same graph roles at publication and import (Code 1 and State 1). Verify strict negative controls and both open and applied observations. No acceptance waiver or Phase 6 advancement."""


@model
class SwitchExitAliasItemsVerdict(Component):
    decision = use(Decision)
