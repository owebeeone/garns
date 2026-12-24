"""Phase 6 | Result metadata after supplementrepair.gyld.py."""
from gyld import Component, model, use


class SelectedMetadata(Component):
    correction = """Supplement-ReviewState-2.md demonstrated a contradictory optional result type on the selected field and workflow local. The publisher emits no independent result type there. Reject one during import. Supplement-RemPlan-2.md identifies replay controls. The native producer and wire schema remain unchanged."""


@model
class SupplementTypes(Component):
    metadata = use(SelectedMetadata)
