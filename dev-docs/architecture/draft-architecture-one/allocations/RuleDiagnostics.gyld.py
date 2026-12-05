from draft_concepts import RuleAllocation, InProposal, Cites
from draft_proposal import DraftArchitectureOne
from draft_sources import LanguageSource
class RuleDiagnostics(RuleAllocation):
    'positioned pack and reused argument/family/selection/cycle diagnostic contracts'
    source_record = 'PackDiagnostics'
    source_path = '../current/capture/requirements/packdiagnostics.gyld.py'
    allocation_status = 'draft authoritative service assignment, not an implementation/acceptance claim'
    detailed_coverage = 'full source-qualified rule/parts remain controlling; exact acceptance cases must cover all subclauses'
    inproposal = InProposal[DraftArchitectureOne]
    cites = Cites[LanguageSource]
