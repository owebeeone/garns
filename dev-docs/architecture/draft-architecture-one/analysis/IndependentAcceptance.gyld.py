from draft_concepts import DesignAnalysis, InProposal, Cites
from draft_proposal import DraftArchitectureOne, OwnerClarification
class IndependentAcceptance(DesignAnalysis):
    'Requirements-derived compatibility and golden evidence'
    mechanism = 'Python is required access, never a semantic oracle. Preserve required admitted behavior and explicitly approved corrections with independently adjudicated expected results. CompatibilityTests owns code/message/position/order checks; GoldenContractTests owns the 22 current-format source fixtures and semantic assertions. Historical Python-comparison wording does not re-authorise running that evaluator.'
    limits = 'Complete baseline inventory, every causal row and public API observation still require adjudication; do not declare completeness from aggregate pass counts.'
    status = 'concrete draft candidate; not owner approval of architecture'
    inproposal = InProposal[DraftArchitectureOne]
    cites = Cites[OwnerClarification]
