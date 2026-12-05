"""findings/review_f13: scoped records; follow typed links for supporting context."""
from garns_state_types import Finding
from garns_state_relations import Affects, Cites
from garns_state_purpose_outcomes import (
    NativeCompletion,
)
from garns_state_sources_ArchitectureReview import (
    ArchitectureReview,
)

class ReviewF13(Finding):
    """
    ### F13 (X). Library-root tests now pass where rejection was asserted
    
    - Where: `resolved_graph::unsupported_shapes_fail_instead_of_publishing_missing_semantics` (`tests/resolved_graph.rs:133`) and `scalar_alias_roots_preserve_targets_and_reject_unpublished_results` (`tests/resolved_graph.rs:488`) fail with `unwrap_err` on an accepted graph: the v2 publisher admits shapes the old slice refused (builtin applications with bindings via `build.rs:782-786`, `application_v2.rs:914-953`).
    - Impact: each widened shape is either a legitimate coverage gain needing a recorded decision and updated expectation, or an accidental bypass of an explicit unsupported gate. Not individually reproduced beyond the test outcome.
    - Smallest correction: list the shapes those two tests feed, decide per shape, update expectations with the decision noted.
    """
    source_id = 'ArchitectureReview:F13'
    classification = 'review finding; see original classification'
    freshness = 'reported at review snapshot, not newly executed for this capture'
    cites = Cites[ArchitectureReview]
    affects = Affects[NativeCompletion]

