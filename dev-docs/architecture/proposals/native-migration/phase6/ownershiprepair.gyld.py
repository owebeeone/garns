"""Phase 6 | Corrections following ownership.gyld.py"""
from gyld import Component, model, use


class Review(Component):
    evidence = """Ownership-ReviewCode.md and Ownership-ReviewState.md identify five distinct problems in b285bfa. The release suite also exposed a direct inspection regression in selected_audit_subjects. Ownership-RemPlan.md maps both reviews and this regression to controls. All 22 target diagnostic vectors already agreed in that candidate, demonstrating why acceptance also requires checking strict exit status and preserving prior behavior."""
    boundary = """Apply the existing selected owner requirement to parameters and inherited declarations. Carry the consumer restriction through forwarded names without changing raw inspection. Enforce external key categories through transparent types. Prove the role header from the target kind while checking actual role admission per instance. No changes to language syntax, historical expectations, application sources or dependencies."""


@model
class OwnershipRepair(Component):
    review = use(Review)
