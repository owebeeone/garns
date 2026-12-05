"""Review output is a report with a bounded claim, not production acceptance by itself."""
from garns_state_types import Deliverable
from garns_state_relations import Cites, Serves
from garns_state_purpose_outcomes import NativeCompletion
from garns_state_sources_PhaseThree import PhaseThree

class ConsolidatedReviewRecord(Deliverable):
    """One later implementation review over the integrated source and its evidence."""
    consumer = 'owner deciding implementation acceptance'
    responsible_component = 'later consolidated review, not launched by capture'
    required_content = 'exact source identity, findings, requirement/scope provenance, acceptance coverage and residual unknowns'
    representation = 'file-based review report bound to the inspected revision'
    acceptance_meaning = 'technical and scope findings adjudicated; review is not a replacement for execution evidence'
    definition_status = 'review boundary/models must be disclosed before dispatch'
    acceptance_status = 'not performed for completed phase-three implementation'
    serves = Serves[NativeCompletion]
    cites = Cites[PhaseThree]
