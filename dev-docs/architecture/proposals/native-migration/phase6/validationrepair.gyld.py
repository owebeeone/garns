"""Phase 6 | First correction to validation.gyld.py"""
from gyld import Component, model, use


class Correction(Component):
    findings = """Three-ReviewCode.md and Three-ReviewState.md returned NO-GO at 7be756c. Code P2-1 and State P2-2 cover the same early generic rejection for fractional limits. State P2-1 covers exact forwarding of a generic pack. See Three-RemPlan.md for controls and the separate shadowing reproduction."""
    action = """Recognize an unchanged final pack only when the symbols, order, application and bare forwarding agree. Preserve pending changed parameters. Check the live source before classifying an unsupported fractional limit. Reuse selected resolution and avoid a live dependency on a source hidden by a simple local question parameter. This can surface an existing reference coverage failure for an otherwise unused source. Exercise genuine access in a separate query. No change to the grammar or Python implementation."""
    limits = """This scope covers direct generic self-application, concrete source or view question bounds and resolved signature fields. General indirect recursion, new query support, signature methods and other missing obligations require separate disposition. This review does not authorize any new design work from designs.gyld.py."""


@model
class ValidationRepair(Component):
    correction = use(Correction)
