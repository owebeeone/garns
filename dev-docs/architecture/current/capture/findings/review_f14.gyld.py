"""findings/review_f14: scoped records; follow typed links for supporting context."""
from garns_state_types import Finding
from garns_state_relations import Affects, Cites
from garns_state_purpose_outcomes import (
    NativeCompletion,
)
from garns_state_sources_ArchitectureReview import (
    ArchitectureReview,
)

class ReviewF14(Finding):
    """
    ### F14 (B, minor). Lexical creation resolution errors are swallowed into descriptors
    
    - Where: `application_v2.rs:760-773`: `Err(_) if !body` converts any resolution diagnostic for a lexical `Instance` into a `lexical_descriptor`, later published as an `unavailable(unsupported)` lookup row (`application_v2.rs:1138-1149`).
    - Impact: a real semantic error in a captured creation is hidden from graph consumers; the checker would report it, so this is a graph-only inconsistency.
    - Smallest correction: degrade only `E_SCHEDULER_UNSUPPORTED` and pending outcomes; propagate other diagnostics.
    """
    source_id = 'ArchitectureReview:F14'
    classification = 'review finding; see original classification'
    freshness = 'reported at review snapshot, not newly executed for this capture'
    cites = Cites[ArchitectureReview]
    affects = Affects[NativeCompletion]

