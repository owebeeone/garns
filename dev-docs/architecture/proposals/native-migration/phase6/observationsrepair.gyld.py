"""Phase 6 | Supplemental observations following observations.gyld.py."""
from gyld import Component, model, use


class Repair(Component):
    scope = """Original test-only mandate. Observations-ReviewCode.md and Observations-ReviewState.md approved the initial subset at 825af242244d30c1e53ffa68d4f22d05caeeb859. Address all five P3 findings in Observations-RemPlan.md before final review. Preserve the full legacy suite and all retirement holds in observations.gyld.py."""
    code = """Assert concrete creation paths paired with selected source positions including the recursive child, check opposite captured Boolean values in App, and distinguish both the identity and path of each owned Row type for Link.row."""
    state = """With other.garns supplied, require clean collector resolution, then E_NAME for a leaked field reference. Require all template application paths with and without a real additional Name creation. These tests inspect published behavior without making claims about private allocation."""


@model
class ObservationsRepair(Component):
    findings = use(Repair)
