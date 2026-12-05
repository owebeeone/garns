"""findings/review_f8: scoped records; follow typed links for supporting context."""
from garns_state_types import Finding
from garns_state_relations import Affects, Cites
from garns_state_purpose_outcomes import (
    NativeCompletion,
)
from garns_state_sources_ArchitectureReview import (
    ArchitectureReview,
)

class ReviewF8(Finding):
    """
    ### F8 (R). Use-provenance links are only guarded against self edges
    
    - Where: `templates/uses.rs:449-477` (`record_base`) skips `argument == base` and otherwise records `decorated_base[argument] = base` when payloads match; `uses.rs:487-492` (`undecorated`) walks the chain without a bound; `report_events.rs:188-200, 271-282` bound their walks by `max_depth`.
    - Risk: a two-cycle `record_base(x, y)` then `record_base(y, x)` is possible wherever a decorated use can alias an existing ID (`decorate_argument` returns the input for closed evidence and memoizes otherwise, `uses.rs:400-406`; recording sites: `source_uses.rs` member paths, `source_roles.rs:143, 257, 273, 349, 434`). The earlier hang was fixed by the self-edge guard alone; the acyclicity invariant is not asserted.
    - Smallest correction: bound `undecorated` by `max_depth` (internal error on overflow), refuse a `record_base` whose `base` chain reaches `argument`, and add a unit test that attempts the two-cycle.
    """
    source_id = 'ArchitectureReview:F8'
    classification = 'review finding; see original classification'
    freshness = 'reported at review snapshot, not newly executed for this capture'
    cites = Cites[ArchitectureReview]
    affects = Affects[NativeCompletion]

