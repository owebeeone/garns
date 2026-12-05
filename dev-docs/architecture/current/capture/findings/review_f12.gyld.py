"""findings/review_f12: scoped records; follow typed links for supporting context."""
from garns_state_types import Finding
from garns_state_relations import Affects, Cites
from garns_state_purpose_outcomes import (
    NativeCompletion,
)
from garns_state_sources_ArchitectureReview import (
    ArchitectureReview,
)

class ReviewF12(Finding):
    """
    ### F12 (B, integrity). The live construction path skips most validators
    
    - Where: `application_v2.rs:94` runs `metadata.validate` only. `references::validate`, `validate_contextual_fields`, `validate_expression_locals`, `validate_field_expressions` and `type_views::validate_facet` run only on write (`text.rs:53`, `text_v2.rs:19`) and import (`import.rs:706-713, 1161-1173`).
    - Impact: a live graph handed to Python (`native.py:124-141` -> PyO3 `resolve_application_documents`) can expose relationships that its own export would reject; the tests catch this only because they always round trip.
    - Smallest correction: run the full validator set at the end of `finish` for application graphs (all are linear) or make `to_records` validation part of publication.
    """
    source_id = 'ArchitectureReview:F12'
    classification = 'review finding; see original classification'
    freshness = 'reported at review snapshot, not newly executed for this capture'
    cites = Cites[ArchitectureReview]
    affects = Affects[NativeCompletion]

