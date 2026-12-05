from draft_concepts import RuleAllocation, InProposal, Cites
from draft_proposal import DraftArchitectureOne
from draft_sources import LanguageSource
class RuleH2(RuleAllocation):
    'satisfies relation, reversed nested signatures, formal-default completion and family-pattern ordering'
    source_record = 'LanguageH2'
    source_path = '../current/capture/requirements/language_h2.gyld.py'
    allocation_status = 'draft authoritative service assignment, not an implementation/acceptance claim'
    detailed_coverage = 'full source-qualified rule/parts remain controlling; exact acceptance cases must cover all subclauses'
    inproposal = InProposal[DraftArchitectureOne]
    cites = Cites[LanguageSource]
