"""findings/review_f9: scoped records; follow typed links for supporting context."""
from garns_state_types import Finding
from garns_state_relations import Affects, Cites
from garns_state_purpose_outcomes import (
    NativeCompletion,
)
from garns_state_sources_ArchitectureReview import (
    ArchitectureReview,
)

class ReviewF9(Finding):
    """
    ### F9 (X, resolver semantics by token comparison). Requirement and identity-clause admission compare source tokens
    
    - Where: `templates/admission.rs:184-211` (`structural_requirement_complete`) now returns true when the token sequence after `requires` in the provided declaration equals the required one; previously the case failed with `E_CONSTANT_UNSUPPORTED`. `templates/retained_selection/source_contract.rs:412-426` (`identity_contract_matches`) compares identity-clause tokens for Target overrides.
    - Why it matters: token equality is neither necessary nor sufficient for semantic equivalence (equal spellings under different bindings; equivalent conditions spelled differently). These are admission decisions in the scheduler, not serialization, and they widen what the resolver accepts.
    - Classification: ad hoc adaptation. Not a graph defect, but it needs either a recorded language-contract decision ("member requirement clauses compare by normalized syntax") or a revert to the explicit unsupported outcome.
    - Closure: tests with `requires evaluate(T.ok)` under two different `T` bindings (must not be accepted by spelling) and with equivalent reordered conditions.
    """
    source_id = 'ArchitectureReview:F9'
    classification = 'review finding; see original classification'
    freshness = 'reported at review snapshot, not newly executed for this capture'
    cites = Cites[ArchitectureReview]
    affects = Affects[NativeCompletion]

