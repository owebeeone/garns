"""Draft producer/consumer contract; exact typed signatures are not yet selected."""
from draft_concepts import BoundaryContract, InProposal, Producer, Consumer, Requires
from draft_proposal import DraftArchitectureOne
from draft_unit_CheckResources import CheckResources
from draft_unit_CheckQueries import CheckQueries
from draft_unit_ProgramBuilder import ProgramBuilder
from draft_unit_Snapshot import Snapshot
from draft_unit_ReadViews import ReadViews
from draft_req_OwnerSeparation import OwnerSeparation
from draft_req_SingleAuthority import SingleAuthority
from draft_req_LanguageContract import LanguageContract
class ResourceMeaning(BoundaryContract):
    'identity/key/relationship/attachment/query-row facts reference real semantic owners'
    preconditions = 'selected actual owner and row/type identities established'
    postconditions = 'identity/key/relationship/attachment/query-row facts reference real semantic owners'
    prohibited = 'infer role owner from carrier type or perform backend placement/execution'
    outcome_contract = 'owner-aware typed resource/query facts or explicit failed/dependent result'
    ownership_contract = 'row fields belong to semantic row; resource role owner and identity carrier separate'
    growth_contract = 'index field/local/provider associations; avoid cross-product scans unrelated to demanded output'
    status = 'draft contract; no execution, conformance or approval asserted'
    inproposal = InProposal[DraftArchitectureOne]
    producer = Producer[CheckResources, CheckQueries]
    consumer = Consumer[ProgramBuilder, Snapshot, ReadViews]
    requires = Requires[OwnerSeparation, SingleAuthority, LanguageContract]
