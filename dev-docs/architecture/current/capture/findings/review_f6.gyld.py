"""findings/review_f6: scoped records; follow typed links for supporting context."""
from garns_state_types import Finding
from garns_state_relations import Affects, Cites
from garns_state_purpose_outcomes import (
    NativeCompletion,
)
from garns_state_sources_ArchitectureReview import (
    ArchitectureReview,
)

class ReviewF6(Finding):
    """
    ### F6 (B, performance invariant). The publisher is quadratic in arena size
    
    - Where: `application_v2.rs:148-187` (`v2_sync`) resizes and rescans every node; it is called at 12 sites including once per member symbol (`application_v2.rs:885`), per view (`486`), per contextual facade (`member_views.rs:68`), per projection (`surface_views.rs:71`), per scalar facade (`application_v2.rs:977`). Linear scans of `v2_state.contexts` per call at `application_v2.rs:510-516`, `709-718`, `1010-1025`. `surface_views.rs:92-101` rebuilds a map over all declarations per projection. `build/expressions.rs:187-192` filters all `facts.expressions` per published root.
    - Invariant violated: RustResolver plan R1 ("no linear scan of a growing collection; every search uses hash sets or hash maps"). The scheduler growth gate does not exercise publication.
    - Evidence: static; no publisher growth test exists.
    - Impact: O(N^2) publication for large worlds, with N the number of published declarations; this will dominate once the Python consumers switch.
    - Smallest correction: make `v2_sync` incremental over the appended node range (owners and declaration views are append-only apart from the explicit overrides at `application_v2.rs:178-186`, which can be applied once in `finish`); index `contexts` by `(symbol, environment)`; build `source_symbols` once per publication; index annotations per `(owner, environment)`.
    - Closure: a publisher growth test modelled on `tests/scheduler_growth.rs` using the existing `Work` counters (`mod.rs:180-186`).
    """
    source_id = 'ArchitectureReview:F6'
    classification = 'review finding; see original classification'
    freshness = 'reported at review snapshot, not newly executed for this capture'
    cites = Cites[ArchitectureReview]
    affects = Affects[NativeCompletion]

