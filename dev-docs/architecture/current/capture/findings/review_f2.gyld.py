"""findings/review_f2: scoped records; follow typed links for supporting context."""
from garns_state_types import Finding
from garns_state_relations import Affects, Cites
from garns_state_purpose_outcomes import (
    NativeCompletion,
)
from garns_state_sources_ArchitectureReview import (
    ArchitectureReview,
)

class ReviewF2(Finding):
    """
    ### F2 (D, blocks round trip for any value-bound program). Producer and importer disagree on scalar actuals
    
    - Where: writer `text.rs:144-148` (`target_ref`) and `text.rs:292-304` emit `Target::Value` actuals as references to value nodes; producer binding paths `application_v2.rs:341-392` (`v2_bindings`, `v2_binding_target`: `Term::Constant` -> `publish_term` -> `Target::Value`), `build.rs:782-786, 816-818` (`contextual`), `build/application.rs:153-193` (`component_node`). Importer `import.rs:1301-1317` (`import_target`) rejects a value reference in an actual slot ("scalar actual must reference its value declaration"); `import_v2.rs:516-626` expects `<constant>` declarations there.
    - Invariant: the contract's "Scalar actuals in Declaration.arguments/bindings must be actual declaration views, not a bare typed Value" is implemented on the import side only.
    - Counterexample: `world App[value N:Integer] {...} create App[1] as app` publishes, `to_json` succeeds, `from_json` fails with `E_GRAPH_FORMAT`.
    - Reproduced: `application_checked_views::checked_condition_name_retains_the_actual_bound_constant_declaration`, `...constant_reference_public_identity_is_value_semantic_and_origins_are_occurrences`, `resolved_graph::specialization_formals_with_the_same_path_keep_distinct_identity`.
    - Impact: every generic world with a value argument is unpublishable as a round-trippable document; the importer's constant-descriptor validation cannot be exercised against real output.
    - Smallest correction: in `v2_binding_target`, `contextual` and `component_node`, map `Term::Constant` to the already interned scalar facade declaration (`application_v2.rs:955-979`, kind `value`, `View::Constant`) and return `Target::Declaration(facade)`. `Declaration::identity` (`mod.rs:426-438`) already yields value identity for that view and `components/relationships.rs:349-366` already dereferences scalar facades, so no importer change is needed. Decide and record whether `ArgumentView::value()` remains a convenience over `constant_value`.
    - Closure: the three tests above plus a Python view assertion that a binding actual is a `Declaration` of kind `value` with `constant_value`.
    """
    source_id = 'ArchitectureReview:F2'
    classification = 'review finding; see original classification'
    freshness = 'reported at review snapshot, not newly executed for this capture'
    cites = Cites[ArchitectureReview]
    affects = Affects[NativeCompletion]

