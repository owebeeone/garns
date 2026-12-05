from draft_concepts import RuleAllocation, InProposal, Cites
from draft_proposal import DraftArchitectureOne
from draft_sources import LanguageSource
class RuleD4(RuleAllocation):
    'sequence matching, deduction, repeated captures and subsumption ordering'
    source_record = 'LanguageD4'
    source_path = '../current/capture/requirements/language_d4.gyld.py'
    allocation_status = 'draft authoritative service assignment, not an implementation/acceptance claim'
    detailed_coverage = 'full source-qualified rule/parts remain controlling; exact acceptance cases must cover all subclauses'
    inproposal = InProposal[DraftArchitectureOne]
    cites = Cites[LanguageSource]
