"""evidence/review_tests: scoped records; follow typed links for supporting context."""
from garns_state_types import Evidence
from garns_state_relations import Cites
from garns_state_sources_ArchitectureReview import (
    ArchitectureReview,
)

from garns_state_relations import Assesses
from garns_state_checks_consumer import SnapshotIntegrityCheck

class ReviewTest8(Evidence):
    """
    6.19 seconds execution; not a publisher growth gate
    """
    suite = 'scheduler_growth'
    passed = 10
    failed = 0
    reported_wall_seconds = '8.39'
    execution_date = '2026-11-03'
    basis = 'reported independent review execution, not rerun by this capture'
    source_revision = 'review describes dirty c9255ad5 tree; not presumed identical to every later edit'
    cites = Cites[ArchitectureReview]

class ReviewTest9(Evidence):
    """
    Metadata/reference/literal units; 106 filtered
    """
    suite = 'resolved_graph unit filter'
    passed = 41
    failed = 0
    reported_wall_seconds = '10.25'
    execution_date = '2026-11-03'
    basis = 'reported independent review execution, not rerun by this capture'
    source_revision = 'review describes dirty c9255ad5 tree; not presumed identical to every later edit'
    cites = Cites[ArchitectureReview]
    assesses = Assesses[SnapshotIntegrityCheck]

