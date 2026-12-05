"""findings/review_f7: scoped records; follow typed links for supporting context."""
from garns_state_types import Finding
from garns_state_relations import Affects, Cites
from garns_state_purpose_outcomes import (
    NativeCompletion,
)
from garns_state_sources_ArchitectureReview import (
    ArchitectureReview,
)

class ReviewF7(Finding):
    """
    ### F7 (X, decision needed). Surface projection status versus a pending underlying namespace
    
    - Where: producer `surface_views.rs:102-129, 212-216` marks a projection pending only when an eligible (public) pending dependency exists on the chain; the underlying view can be pending through a private shared dependency (`application_v2.rs:408-412`, propagation `122-138`). Importer `components/projections.rs:107-108` rejects only "underlying complete, projection not complete". Test `tests/component_import.rs:1491-1526` expects rejection when the projection is marked complete over a pending underlying (corruption 5, the only corruption in that loop without a matching validator rule; corruptions 0-4 hit `projections.rs:101-117, 137-141, 160-183` and `validation.rs:109`).
    - Reproduced: `component_import::projection_partition_and_status_cannot_hide_missing_known_rows` fails (`unwrap_err` on an accepted document).
    - Impact: this is the handoff's "importer/producer disagreement". It is a one-rule decision, not a design problem: either "projection status equals underlying status" (importer can verify it; producer drops the eligibility filter) or "projection pending iff an eligible dependency is pending" (importer cannot verify eligibility and the test must change).
    - Smallest correction: adopt "projection status equals underlying status" in `surface_views.rs:212` and `projections.rs:107`; record the rule in the contract's Surface section.
    - Closure: the test above and a live case `Left[component C]{public shared inherit C}` versus a private shared dependency.
    """
    source_id = 'ArchitectureReview:F7'
    classification = 'review finding; see original classification'
    freshness = 'reported at review snapshot, not newly executed for this capture'
    cites = Cites[ArchitectureReview]
    affects = Affects[NativeCompletion]

