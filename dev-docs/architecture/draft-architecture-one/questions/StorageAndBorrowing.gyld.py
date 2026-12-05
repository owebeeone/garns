from draft_concepts import DesignQuestion, InProposal
from draft_proposal import DraftArchitectureOne
class StorageAndBorrowing(DesignQuestion):
    'Choose arena/handle layouts and builder lifetimes that allow incremental production without escaping mutable borrows. Immutable publication may share stable storage but must not expose mutation.'
    status = 'candidate protocol specified in FrozenHandleProtocol; exact branding, arenas and Rust signatures remain open'
    inproposal = InProposal[DraftArchitectureOne]
