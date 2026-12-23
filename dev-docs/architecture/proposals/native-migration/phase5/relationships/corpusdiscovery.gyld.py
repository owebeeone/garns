"""Phase 5 | Explicit test discovery follow-up"""
from gyld import Component, model, use


class Evidence(Component):
    scope = """Owner requested the test repair after the grammarreuseverdict.gyld.py checkpoint. InventoryGenerators and ReadEvidenceTests are intentional explicit corpus cases alongside RelationshipTranslations and PublicApplicationCorpusTests. Share the exact expected class set across inclusion and exclusion assertions. Leave test selection, compiler, application models and dependencies unchanged."""
    result = """The previously reproduced corpus discovery mismatch is resolved. All five test selection tests and all 1372 unit tests passed against the checkpoint release in isolation. The optional 164 external primary source roots remained unavailable. No database or full phase acceptance claim."""
    open = """The proposal in phase1/inventory.gyld.py requires owner disposition. Variation over ten percent within a side calls for a controlled rerun, not permission to accept a regression. Separate resolver comparison and matched command results as described in switch_checkpoint.gyld.py. No new limits adopted."""


@model
class CorpusDiscovery(Component):
    evidence = use(Evidence)
