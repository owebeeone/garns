"""Phase 6 | Local name corrections after supplement.gyld.py."""
from gyld import Component, model, use


class LocalNames(Component):
    finding = """Supplement-ReviewCode.md and Supplement-ReviewState.md show that the original pass allowed outer lookup before local resolution and accepted fabricated edges on lexical paths. Supplement-RemPlan.md records individual verification targets."""
    repair = """Classify selected fields and local-only paths before recursive expression publication. Apply the same syntactic scopes during import. Reject invented names under structural binding heads. This refines the existing ownership checks within the same native publisher and importer. It leaves the language and graph schema unchanged."""


@model
class SupplementRepair(Component):
    names = use(LocalNames)
