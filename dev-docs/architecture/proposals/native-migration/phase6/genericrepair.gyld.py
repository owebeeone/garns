"""Phase 6 | Correct generic checking under generic.gyld.py"""
from gyld import Component, model, use


class Repair(Component):
    scope = """Generic-ReviewCode.md and Generic-ReviewState.md found three issues on 2565b93. Preserve operand category and test callable compatibility, retain reached body errors before member projection, and require all fields when checking an external key against a signature. Generic-RemPlan.md maps the original findings to the regression controls. Corrections are internal to the approved native semantic checking boundary. No dependencies, grammar changes or public APIs required."""


@model
class GenericRepair(Component):
    repair = use(Repair)
