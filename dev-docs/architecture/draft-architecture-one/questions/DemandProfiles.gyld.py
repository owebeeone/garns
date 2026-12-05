from draft_concepts import DesignQuestion, InProposal
from draft_proposal import DraftArchitectureOne
class DemandProfiles(DesignQuestion):
    'Specify exactly what check, selected analysis and graph publication demand, including generic-definition checks and pending root closure. No indiscriminate eager evaluation.'
    status = 'open; this file is an explicit definition question, not an approved interface'
    inproposal = InProposal[DraftArchitectureOne]
