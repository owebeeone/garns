"""findings/review_f1: scoped records; follow typed links for supporting context."""
from garns_state_types import Finding
from garns_state_relations import Affects, Cites
from garns_state_purpose_outcomes import (
    NativeCompletion,
)
from garns_state_sources_ArchitectureReview import (
    ArchitectureReview,
)

class ReviewF1(Finding):
    """
    ### F1 (B, blocks inherited and shared worlds). The publisher drives the checker with a fresh `State` per declaration and loses selection context
    
    - Where: `native/resolver/src/resolved_graph/build/application_v2.rs:49` requests `checked_publication_facts(symbol, environment)` for the selected world before any composition is validated; `build/type_views.rs:100-118` calls `application_report::check_for_publication` (`application_report.rs:443-475`), which constructs `State::new` with empty `composition_validated` and `requirements_validated` sets and calls `state.check`.
    - Invariant violated: the checker's supported-form gates assume the analyze driver. `application_report/checking.rs:119-129` records `E_NATIVE_REPORT_UNSUPPORTED` for any `base_spec` unless the key is in `composition_validated`; `checking.rs:172-189` rejects `shared_inherit` clauses unless validated or deferred. The analyze path sets those sets only in `selected.rs:172-187` (`check_selected_component`) after `composition_scheduled`. The publisher validates composition itself later (`application_v2.rs:403-407`) but the checker never learns it.
    - Counterexample: `world Child inherits Base {} create Child as child build mainBuild {world child}` and `world App {public shared inherit provider}` both fail publication with `E_NATIVE_REPORT_UNSUPPORTED`.
    - Reproduced: `application_components_v2` 1 passed, 7 failed, all with "unselected inheritance ... not yet supported" or "native report does not check module clause shared_inherit"; `component_import::pending_creation_descriptors_require_the_uncreated_definition_context` fails at publication with the same message. The handoff's "Native components: 40 passed" refers to `scheduler_components`, not this suite.
    - Impact: none of the contract's named-base, provider-ambiguity, diamond or pending-Surface probes can be exercised through the graph route; the metadata layer's own unit tests pass only on hand-built fixtures.
    - Smallest correction: publish component facts through the same entry the analyze path uses. Add `check_for_publication_component(session, term)` that runs `check_selected_component(term)` (which performs `composition_scheduled` and fills the validated sets) and returns `CheckedFacts`; call it from `application_v2.rs:49` with the world term. Preferably keep one `State` per selection and serve all later `(symbol, environment)` fact requests from it, which also removes the duplicated checking and duplicated diagnostics that a fresh `State` per request produces.
    - Closure: `application_components_v2` 8/8 and `component_import` 24/24; add one source-to-live-to-import test with `inherits ... as base` plus `shared inherit`.
    """
    source_id = 'ArchitectureReview:F1'
    classification = 'review finding; see original classification'
    freshness = 'reported at review snapshot, not newly executed for this capture'
    cites = Cites[ArchitectureReview]
    affects = Affects[NativeCompletion]

