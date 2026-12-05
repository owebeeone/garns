"""findings/review_f11: scoped records; follow typed links for supporting context."""
from garns_state_types import Finding
from garns_state_relations import Affects, Cites
from garns_state_purpose_outcomes import (
    NativeCompletion,
)
from garns_state_sources_ArchitectureReview import (
    ArchitectureReview,
)

class ReviewF11(Finding):
    """
    ### F11 (S, contract gap). Pending roots and generic dependencies are never published
    
    - Where: `text.rs:534, 550` always write `generic_dependencies: []` and root states complete or failed; `mod.rs:350-361` has no pending state; `import.rs:1082` rejects `ResultState::Pending`; the schema's `PendingRecord`, `GenericDependencyRecord`, `SymbolicInputRecord`, `CauseRecord` are unused.
    - Impact: the outcome "pending results survive JSON round trips" holds only at namespace and lookup level. The analyze report carries `dependent_obligations`, so consumers are not misled, but the intended-outcome statement and the schema are wider than the implementation.
    - Smallest correction: either narrow the stated outcome to namespace-level pending, or publish the retained obligations as the existing records. Decide before cutover; do not leave unused records in the accepted schema without a note.
    """
    source_id = 'ArchitectureReview:F11'
    classification = 'review finding; see original classification'
    freshness = 'reported at review snapshot, not newly executed for this capture'
    cites = Cites[ArchitectureReview]
    affects = Affects[NativeCompletion]

