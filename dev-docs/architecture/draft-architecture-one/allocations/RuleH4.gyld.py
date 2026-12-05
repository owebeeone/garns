from draft_concepts import RuleAllocation, InProposal, Cites
from draft_proposal import DraftArchitectureOne
from draft_sources import LanguageSource
class RuleH4(RuleAllocation):
    'shared depth budget, flat iterative packs, all recursion paths and R4 policy'
    source_record = 'LanguageH4'
    source_path = '../current/capture/requirements/language_h4.gyld.py'
    allocation_status = 'draft authoritative service assignment, not an implementation/acceptance claim'
    detailed_coverage = 'full source-qualified rule/parts remain controlling; exact acceptance cases must cover all subclauses'
    inproposal = InProposal[DraftArchitectureOne]
    cites = Cites[LanguageSource]
