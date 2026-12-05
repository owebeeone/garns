from draft_concepts import DesignAnalysis, InProposal, Cites
from draft_proposal import DraftArchitectureOne, OwnerClarification
class TautDependency(DesignAnalysis):
    'Explicit proposed Taut generation dependency'
    mechanism = 'Taut supplies generated Rust records/codecs at build time. This does not select the prior lane wire representation or reuse its semantic publisher. The schema follows the revised semantic/use model. Ordinary library use does not invoke a Python compiler.'
    limits = 'Exact Taut pin and wire layouts remain open; this technology choice is still part of an unapproved draft.'
    status = 'concrete draft candidate; not owner approval of architecture'
    inproposal = InProposal[DraftArchitectureOne]
    cites = Cites[OwnerClarification]
