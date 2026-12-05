"""findings/review_f3: scoped records; follow typed links for supporting context."""
from garns_state_types import Finding
from garns_state_relations import Affects, Cites
from garns_state_purpose_outcomes import (
    NativeCompletion,
)
from garns_state_sources_ArchitectureReview import (
    ArchitectureReview,
)

class ReviewF3(Finding):
    """
    ### F3 (B, blocks library roots and golden migration). Library-root fields have no owner under the v2 validator
    
    - Where: `build.rs:433-488` (`record`) and `build.rs:833-885` (`field`) insert nodes with `Context::default()`; `finish` (`build.rs:274-339`) runs `v2_sync`, so `owners[field]` is `None`. `components/validation.rs:269-296` requires `owners[child] == Some(owner)` for every field of a canonical `View::Type` node; this validator runs on every write (`text_v2.rs:19`) and import (`import.rs:710`).
    - Counterexample: any `resolve_documents` library root with a record field.
    - Reproduced: `resolved_graph` 8 passed, 10 failed, including `source_graph_round_trips_through_taut_records_and_json_without_resolution`, `declaration_hash_ids_survive_unrelated_declarations_and_line_changes`, `python_generated_records_write_a_fixture_that_rust_loads`, all with "invalid field/runtime parameter ownership"; `template_goldens` 0/1.
    - Impact: the 22 goldens cannot be migrated until library publication passes the v2 validator; the contract explicitly keeps library/scalar roots on the same representation without inventing a world.
    - Smallest correction: give library record fields `identity_owner: Some(record)` as `owned_record_at` does (`build/application.rs:108-113`), then `v2_sync`. Do not relax the validator.
    - Closure: `resolved_graph` 18/18 (after F13 decisions), then regenerate the 22 goldens as version 2 and freeze them.
    """
    source_id = 'ArchitectureReview:F3'
    classification = 'review finding; see original classification'
    freshness = 'reported at review snapshot, not newly executed for this capture'
    cites = Cites[ArchitectureReview]
    affects = Affects[NativeCompletion]

