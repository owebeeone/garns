from draft_concepts import DesignAnalysis, InProposal, Cites
from draft_proposal import DraftArchitectureOne, OwnerClarification
class FrozenHandleProtocol(DesignAnalysis):
    'Candidate construction, sealing and handle-lifetime design'
    mechanism = 'Definition collection freezes authored source/scopes first. Semantic Session then exclusively owns append-only arenas/interner indexes. Existing records are immutable; insertions return typed IDs, not references retained across vector growth. Finish consumes Session/ProgramBuilder and transfers arenas to Snapshot, dropping mutation capabilities. Frozen views retain one shared owner. Pending outcomes can be sealed if explicit; getters cannot resume evaluation. Import constructs an unpublished candidate and passes the same integrity gate.'
    limits = 'Exact arena representation, session branding and physical sharing granularity remain open; no implicit incremental Session after finish is promised.'
    status = 'concrete draft candidate; not owner approval of architecture'
    inproposal = InProposal[DraftArchitectureOne]
    cites = Cites[OwnerClarification]
