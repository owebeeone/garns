"""Phase 6 | Follow policies.gyld.py and Policies-RemPlan-1.md."""
from gyld import Component, model, use


class Correction(Component):
    scope = """Retain the policies.gyld.py boundary. Address Policies-ReviewCode.md and Policies-ReviewState.md together. Require an unshadowed enum path. Preserve dependency-only clauses and distinguish query aliases from providers. Bind unqualified sources to the selected scope and reject redirection through a sibling copy of a provider type."""
    coverage = """Python exposes required context providers as callable inventory. Recover selected read edges from checked executable paths. Declaring dependencies alone cannot consume providers. Regress active and unused forms of 13.1 and 73.1, including signature labels. Keep scalar data slots separate."""


@model
class PolicyRepair(Component):
    correction = use(Correction)
