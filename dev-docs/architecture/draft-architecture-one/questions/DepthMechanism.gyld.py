from draft_concepts import DesignQuestion, InProposal
from draft_proposal import DraftArchitectureOne
class DepthMechanism(DesignQuestion):
    'Preserve R4 policy unless owner explicitly amends it. Decide exact worker stack sizing, explicit work-frame use, budget counting and recovery at each recursion path.'
    status = 'open; this file is an explicit definition question, not an approved interface'
    inproposal = InProposal[DraftArchitectureOne]
