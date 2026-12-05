from draft_concepts import DesignQuestion, InProposal
from draft_proposal import DraftArchitectureOne
class UseAndBindingInterface(DesignQuestion):
    'Specify canonical argument equality, per-use receipt associations, defaults/deductions and pending use edges. Do not put one caller receipt into a shared semantic result.'
    status = 'open; this file is an explicit definition question, not an approved interface'
    inproposal = InProposal[DraftArchitectureOne]
