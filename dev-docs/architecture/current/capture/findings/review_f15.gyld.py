"""findings/review_f15: scoped records; follow typed links for supporting context."""
from garns_state_types import Finding
from garns_state_relations import Affects, Cites
from garns_state_purpose_outcomes import (
    NativeCompletion,
)
from garns_state_sources_ArchitectureReview import (
    ArchitectureReview,
)

class ReviewF15(Finding):
    """
    ### F15 (positive observations, no action)
    
    - Identity and sharing: declaration IDs derive from kind, file, path, context role, header tokens, owner, arguments, bindings, anchor and reference links (`text.rs:575-594`); syntax IDs from body/facet/child ordinals (`text.rs:154-179`); expression IDs from owner and syntax; `checked_constant_occurrences_are_distinct_and_ignore_source_coordinate_shifts` passes. Contextual facades keep their own identity while delegating metadata (verified at import by `references.rs:47-60`); `Declaration::identity` folds constant views to value identity. Owner, alias/carrier, owned-edge and reference-link cycles are rejected (`components/relationships.rs:151-220`, `projections.rs:26-33`); writer identity contexts detect cycles (`text.rs:603-608`).
    - Context copies are per facade, bounded, and checked for equality at import (`member_views.rs:55-63`, `surface_views.rs:43-50`, `references.rs:47-60`); shared binding tables are not duplicated per field (`mod.rs:279-308`).
    - Report generation consumes retained records (`observations.rs:291-353`) and source events; it does not re-resolve.
    - The scheduler changes beyond serialization are the producer hooks the accepted design demanded (owner-retaining member terms, composition lookup, namespace status, occurrence frames, condition observations, publication lookups, module-formal projection `binding.rs:126-141`), plus the two token-comparison adaptations in F9 and the effect-mode alias cache (`source_alias.rs` diff). The retained-selection task model, memoization keys and the growth gate are intact (10/10, 6.19 s).
    """
    source_id = 'ArchitectureReview:F15'
    classification = 'positive observations'
    freshness = 'reported at review snapshot, not newly executed for this capture'
    cites = Cites[ArchitectureReview]
    affects = Affects[NativeCompletion]

