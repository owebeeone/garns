"""Phase 6 | Corrections following gaps.gyld.py and Gaps-RemPlan-1.md."""
from gyld import Component, model, use


class Correction(Component):
    rule = """Preserve detached relation declarations in the lookup inventory and distinguish inverse reads from qualified selection. The first candidate broke 11 unit and installed test cases. Scope remains gaps.gyld.py."""
    identity = """Gaps-ReviewCode.md and Gaps-ReviewState.md together show that the arguments of an applied intent alone cannot establish its base. Retain identity applied to the formal on the open definition, using the existing type and parameter graph nodes. Require the concrete base to agree with that formal's binding. Preserve fixed bases independent of the argument. Recheck both reviews and application contracts."""


@model
class GapRepair(Component):
    correction = use(Correction)
