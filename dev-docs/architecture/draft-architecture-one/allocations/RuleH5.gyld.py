from draft_concepts import RuleAllocation, InProposal, Cites
from draft_proposal import DraftArchitectureOne
from draft_sources import LanguageSource
class RuleH5(RuleAllocation):
    'every templatable kind and admitted site routes through shared owners; unsupported is not a skip'
    source_record = 'LanguageH5'
    source_path = '../current/capture/requirements/language_h5.gyld.py'
    allocation_status = 'draft authoritative service assignment, not an implementation/acceptance claim'
    detailed_coverage = 'full source-qualified rule/parts remain controlling; exact acceptance cases must cover all subclauses'
    inproposal = InProposal[DraftArchitectureOne]
    cites = Cites[LanguageSource]
