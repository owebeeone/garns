"""findings/review_f5: scoped records; follow typed links for supporting context."""
from garns_state_types import Finding
from garns_state_relations import Affects, Cites
from garns_state_purpose_outcomes import (
    NativeCompletion,
)
from garns_state_sources_ArchitectureReview import (
    ArchitectureReview,
)

class ReviewF5(Finding):
    """
    ### F5 (D). Lookup outcomes are derived from diagnostic strings and the pending reason is inferred from the context view
    
    - Where: `application_v2.rs:1097-1127`: a scheduler success whose target the publisher cannot represent becomes `unavailable` with `unavailable_reason` chosen from `views[view].member_lookup_status` (lines 1104, 1120, 1173). `application_v2.rs:1159-1175`: failure codes are mapped with `matches!(code, "E_VISIBILITY" | "E_PRIVATE" | "E_PROTECTED")`, `== "E_MEMBER" || == "E_NAME"`, `code.contains("AMBIGU")`, else `unavailable` with the inferred reason.
    - Invariant violated: the contract requires that `pending` come from a typed same-session fact, "not inferred from an unbound formal, empty members or an arbitrary diagnostic". The scheduler has the typed outcome: a pending remainder is an `Ok(Term::Member)` carrying `frame.pending` (`source_composition/lookup.rs:204-227`), a private hit is `E_VISIBILITY` with `hidden` evidence (`lookup.rs:228-247`), ambiguity comes from `choose` (`lookup.rs:346-360`); `lookup_for_publication` (`source_task.rs:239-270`, `1358-1421`) flattens all of this into `PublicationLookup { source, target }` or a `Diagnostic`.
    - Counterexample: for an unknown name in a pending universe the scheduler returns `Ok(Term::Member)`; `v2_target` fails with "lookup target is not a declaration" (`application_v2.rs:1001-1003`); the row is labelled `pending` only because the view's own status is pending. The same path labels a genuine publisher coverage gap `pending` on a pending view, and labels a real pending remainder `unsupported` on a view whose own status is complete, which `lookup.rs:105-127` allows when the only pending dependency is a protected edge visible under protected access.
    - Impact: `E_GRAPH_PENDING` versus `E_GRAPH_UNSUPPORTED` reaching Python consumers (`components/lookup.rs:102-111`) is not trustworthy; the importer validates payload shape, not the reason's provenance, so a wrong reason survives round trips.
    - Smallest correction: make `PublicationLookup` an enum produced in `source_task::publication`: `Found { source, target }`, `Pending { dependencies }`, `Absent`, `Inaccessible { hidden }`, `Ambiguous { candidates }`, `Unsupported { code }`; map it 1:1 in `v2_lookups` and reserve `unsupported` for publisher coverage gaps only. Remove the string matching.
    - Closure: a test with a complete context view over a protected pending dependency and a coverage-gap target on a pending view, asserting both reasons.
    """
    source_id = 'ArchitectureReview:F5'
    classification = 'review finding; see original classification'
    freshness = 'reported at review snapshot, not newly executed for this capture'
    cites = Cites[ArchitectureReview]
    affects = Affects[NativeCompletion]

