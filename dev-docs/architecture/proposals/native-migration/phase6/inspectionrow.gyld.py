"""Phase 6 | Local follow-up to inspectionedges.gyld.py."""
from gyld import Component, model, use


class Correction(Component):
    finding = """Inspection-ReviewCode-3.md approved the revision at garns 65d84a2ea3cf3ea7694fb34afd66c15d0686bfae. Inspection-ReviewState-3.md found that P2-4 persisted on resources without an explicit row. See Inspection-RemPlan-3.md. In the repository inspection tool guard only the row check with the presence of a row type. Always inspect the resource fields on a target. Cross both row forms with required and optional links to both owners. No change in architecture, production behavior, runner or retirement terms."""


@model
class InspectionRow(Component):
    correction = use(Correction)
