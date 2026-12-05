"""risks/limits: scoped records; follow typed links for supporting context."""
from garns_state_types import Finding, Question
from garns_state_relations import Cites
from garns_state_sources_ArchitectureReview import (
    ArchitectureReview,
)
from garns_state_sources_CapturePractice import (
    CapturePractice,
)

class CaptureLimits(Finding):
    """
    This capture preserves the principal requirements and disputed claims but does not independently re-prove every language rule, inspect all implementation paths or execute fresh runtime tests. Source-pinned historical test claims remain historical. Derived completeness and task ordering remain conditional on recorded scope. No repair is authorised merely by being captured.
    """
    classification = 'coverage and evidence limits'
    cites = Cites[ArchitectureReview, CapturePractice]

class FreshEvidenceQuestion(Question):
    """
    Which current-source acceptance results must be refreshed before the next implementation decision? Prefer relevant reruns when cheap, but do not generalise nine bounded Rust suite durations to wheel builds or complete language acceptance.
    """
    status = 'open; not a new prerequisite to authoring this capture'
    cites = Cites[ArchitectureReview, CapturePractice]

