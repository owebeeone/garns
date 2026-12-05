"""findings/review_f4: scoped records; follow typed links for supporting context."""
from garns_state_types import Finding
from garns_state_relations import Affects, Cites
from garns_state_purpose_outcomes import (
    NativeCompletion,
)
from garns_state_sources_ArchitectureReview import (
    ArchitectureReview,
)

class ReviewF4(Finding):
    """
    ### F4 (S, explicit). ConceptApplication expressions and occurrence declarations are not produced
    
    - Where: `build/expressions.rs:262-427` maps facts to Name, Call, Literal, ValidationInput and Structural only; a fact with `view_role == ConceptApplication` and a reference falls into the Name branch (`expressions.rs:345-372, 420-422`) and is published as a Name to the Concept declaration. `build/occurrences.rs:16-49` returns `E_GRAPH_UNSUPPORTED` for any nonempty argument or binding pack and has no callers. No producer sets `semantic_reference` (only `references/tests.rs` does); the importer and validators for it exist and pass (`components/projections.rs:37-51`, `references.rs:61-67`, `import_v2.rs:41-46`, 8 reference unit tests).
    - Reproduced: `application_checked_views::concept_application_exposes_actual_bound_declarations_including_defaults` (0 applications found) and `...concept_argument_values_share_identity_while_application_occurrences_stay_distinct`.
    - Impact: the settled semantic-reference contract has its consumer side and its scheduler evidence (`templates/report_events.rs:569-733`, four provenance proofs) but no producer; `.concept.arguments` per-use observations are unavailable.
    - Smallest correction: implement the producer as specified: canonical Concept node keyed by `published_application`, occurrence declaration records with `semantic_reference`, argument records from `source_application_argument_in_context` and `source_application_binding_in_context`, and `ExpressionDetails::ConceptApplication { concept: occurrence, arguments: occurrence refs }`. Delete the uncalled `publish_application_occurrences` or make it the entry point.
    - Closure: the two tests above, the nested `Box` probe from the contract, and `checked_facet_import` fixtures regenerated from real output.
    """
    source_id = 'ArchitectureReview:F4'
    classification = 'review finding; see original classification'
    freshness = 'reported at review snapshot, not newly executed for this capture'
    cites = Cites[ArchitectureReview]
    affects = Affects[NativeCompletion]

