"""findings/review_f10: scoped records; follow typed links for supporting context."""
from garns_state_types import Finding
from garns_state_relations import Affects, Cites
from garns_state_purpose_outcomes import (
    NativeCompletion,
)
from garns_state_sources_ArchitectureReview import (
    ArchitectureReview,
)

class ReviewF10(Finding):
    """
    ### F10 (S, explicit). IdentityRole has no graph encoding; authored versus computed builtin bindings are not distinguished
    
    - Where: `Term::IdentityRole` (`templates/model.rs`) reaches `v2_target` with no arm and fails as "lookup target is not a declaration" (`application_v2.rs:1001-1003`); `Kind::RoleConstraint` was added (`declarations/kinds.rs`) but no publisher or importer path uses it. Builtin applications are published as `contextual()` "application" nodes keyed by binder environment (`build.rs:757-831`, `application_v2.rs:914-953`); the report distinguishes authored bindings via source events (`observations.rs:94-173`) but the graph does not.
    - Impact: any callable or field whose checked type is a role constraint is unpublishable; the IdentityRole acceptance matrix in the contract cannot be run.
    - Smallest correction: represent the role constraint as a declaration record of kind `role_constraint` whose single binding is the owner reference (existing `BindingRecord`), published from the retained `IdentityRole` term; for builtin bindings, publish the actual binder-formed arguments (already available through `source_application_frame`) and let identity keys include them. Both are wire-neutral.
    """
    source_id = 'ArchitectureReview:F10'
    classification = 'review finding; see original classification'
    freshness = 'reported at review snapshot, not newly executed for this capture'
    cites = Cites[ArchitectureReview]
    affects = Affects[NativeCompletion]

