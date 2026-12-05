"""evidence/review_tests: scoped records; follow typed links for supporting context."""
from garns_state_types import Evidence
from garns_state_relations import Cites
from garns_state_sources_ArchitectureReview import (
    ArchitectureReview,
)

from garns_state_relations import Assesses
from garns_state_checks_consumer import SnapshotIntegrityCheck
from garns_state_checks_goldens import GoldenSemanticsCheck

class ReviewTest1(Evidence):
    """
    Includes compile time; four failures map to F2/F4
    """
    suite = 'application_checked_views'
    passed = 16
    failed = 4
    reported_wall_seconds = '11.05'
    execution_date = '2026-11-03'
    basis = 'reported independent review execution, not rerun by this capture'
    source_revision = 'review describes dirty c9255ad5 tree; not presumed identical to every later edit'
    cites = Cites[ArchitectureReview]
    assesses = Assesses[SnapshotIntegrityCheck]

class ReviewTest2(Evidence):
    """
    F3/F2 and two expectation decisions F13
    """
    suite = 'resolved_graph'
    passed = 8
    failed = 10
    reported_wall_seconds = '5.12'
    execution_date = '2026-11-03'
    basis = 'reported independent review execution, not rerun by this capture'
    source_revision = 'review describes dirty c9255ad5 tree; not presumed identical to every later edit'
    cites = Cites[ArchitectureReview]
    assesses = Assesses[SnapshotIntegrityCheck]

class ReviewTest3(Evidence):
    """
    v1 goldens; migration not complete
    """
    suite = 'template_goldens'
    passed = 0
    failed = 1
    reported_wall_seconds = '2.43'
    execution_date = '2026-11-03'
    basis = 'reported independent review execution, not rerun by this capture'
    source_revision = 'review describes dirty c9255ad5 tree; not presumed identical to every later edit'
    cites = Cites[ArchitectureReview]
    assesses = Assesses[GoldenSemanticsCheck]

class ReviewTest4(Evidence):
    """
    Codec/profile route only
    """
    suite = 'resolved_graph_v2_profile'
    passed = 10
    failed = 0
    reported_wall_seconds = '2.87'
    execution_date = '2026-11-03'
    basis = 'reported independent review execution, not rerun by this capture'
    source_revision = 'review describes dirty c9255ad5 tree; not presumed identical to every later edit'
    cites = Cites[ArchitectureReview]
    assesses = Assesses[SnapshotIntegrityCheck]

class ReviewTest5(Evidence):
    """
    Graph component path; not scheduler_components
    """
    suite = 'application_components_v2'
    passed = 1
    failed = 7
    reported_wall_seconds = '3.35'
    execution_date = '2026-11-03'
    basis = 'reported independent review execution, not rerun by this capture'
    source_revision = 'review describes dirty c9255ad5 tree; not presumed identical to every later edit'
    cites = Cites[ArchitectureReview]
    assesses = Assesses[SnapshotIntegrityCheck]

class ReviewTest6(Evidence):
    """
    F1/F7
    """
    suite = 'component_import'
    passed = 22
    failed = 2
    reported_wall_seconds = '3.36'
    execution_date = '2026-11-03'
    basis = 'reported independent review execution, not rerun by this capture'
    source_revision = 'review describes dirty c9255ad5 tree; not presumed identical to every later edit'
    cites = Cites[ArchitectureReview]
    assesses = Assesses[SnapshotIntegrityCheck]

class ReviewTest7(Evidence):
    """
    Resolution/composition, not full graph publication
    """
    suite = 'scheduler_composition'
    passed = 15
    failed = 0
    reported_wall_seconds = '5.61'
    execution_date = '2026-11-03'
    basis = 'reported independent review execution, not rerun by this capture'
    source_revision = 'review describes dirty c9255ad5 tree; not presumed identical to every later edit'
    cites = Cites[ArchitectureReview]

