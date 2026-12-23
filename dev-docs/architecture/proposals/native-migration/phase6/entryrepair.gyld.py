"""Phase 6 | Verify literal loader edges before removal"""
from gyld import Component, model, use


class Decision(Component):
    scope = """DRAFT checkpoint correction for entry.gyld.py. Entry-ReviewCode.md and Entry-ReviewState.md both found that the builtin loader could import a retired module through the child list or relative level. See Entry-RemPlan.md. Correct the scanner and tests only. Retain dynamic checks for computed targets. No runtime, formatter or grammar edits."""
    evidence = """Local source and synthetic wheel controls pass via tools/run_tests.py unit --pattern test_native_boundary.py. Full unit discovery executed 1433 tests successfully in the isolated tree. The original 1429 test IDs remain present. Both artifacts pass the retained consumer scan only. Retirement remains blocked on entry.gyld.py Findings."""
    references = """The adjacent untracked working proposal plan.gyld.py at entry had SHA256 ee66805eaaf45cb44ccde51ad293ee823b75586152894dd6d94eb2d4c457efa7. Authority comes from the owner and the migration Retirement and Review criteria in ../plan.gyld.py. Preserve the legacy assertions until equivalent coverage exists. No proposal text is an independent authorization."""


@model
class RetirementEntryRepair(Component):
    decision = use(Decision)
