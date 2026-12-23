"""Phase 6 | First remediation after bodies.gyld.py"""
from gyld import Component, model, use


class Findings(Component):
    basis = """Bodies-ReviewCode.md and Bodies-ReviewState.md both reject candidate 21e3e4c7. Seven findings describe five independent failures in strict library checking. Bodies-RemPlan.md pairs each reproduction with its expected control."""
    scope = """Restore the existing type and scope checks for policy overrides, local parameters, template headers, task keys and evidence inside unions. Native library resolution and synthetic controls only. No new execution, grammar or graph requirements. Repeat the paired historical comparisons and independent review."""


@model
class BodiesRepair(Component):
    findings = use(Findings)
