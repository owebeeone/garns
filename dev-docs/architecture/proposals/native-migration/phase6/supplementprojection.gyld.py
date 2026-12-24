"""Phase 6 | Projection metadata following supplementtypes.gyld.py."""
from gyld import Component, model, use


class ProjectionCorrection(Component):
    finding = """Supplement-ReviewCode-3.md identified a further unchecked type on the final-filter projection suffix. The projection result type belongs to the full path. Check the components in the existing projection validator. Supplement-RemPlan-3.md identifies controls for this bounded correction."""


@model
class SupplementProjection(Component):
    correction = use(ProjectionCorrection)
