from draft_concepts import DesignQuestion, InProposal
from draft_proposal import DraftArchitectureOne
class LanguageCoverage(DesignQuestion):
    'Map every applicable D/H/causal and public API obligation to a producer, boundary and acceptance case; this draft has not completed that adjudication.'
    status = 'open; this file is an explicit definition question, not an approved interface'
    inproposal = InProposal[DraftArchitectureOne]
