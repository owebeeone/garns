"""observations/publication: scoped records; follow typed links for supporting context."""
from garns_state_types import Observation
from garns_state_relations import Affects, Cites, Supports
from garns_state_delivery_occurrenceproducer import (
    OccurrenceProducer,
)
from garns_state_findings_review_f1 import (
    ReviewF1,
)
from garns_state_findings_review_f4 import (
    ReviewF4,
)
from garns_state_findings_review_f5 import (
    ReviewF5,
)
from garns_state_findings_review_f6 import (
    ReviewF6,
)
from garns_state_sources_CurrentSource4 import (
    CurrentSource4,
)
from garns_state_sources_CurrentSource5 import (
    CurrentSource5,
)
from garns_state_sources_CurrentSource6 import (
    CurrentSource6,
)
from garns_state_sources_CurrentSource7 import (
    CurrentSource7,
)

class OccurrencePlaceholder(Observation):
    """
    Current publish_application_occurrences accepts only an empty argument pack with no bindings, otherwise E_GRAPH_UNSUPPORTED. This is an explicit uncompleted producer, not evidence that per-use provenance is published.
    """
    method = 'fresh static inspection'
    cites = Cites[CurrentSource4]
    supports = Supports[ReviewF4]
    affects = Affects[OccurrenceProducer]

class PublicationBoundary(Observation):
    """
    check_for_publication creates a fresh State. PublicationLookup remains a source/target struct, and application_v2 contains repeated v2_sync calls. These static observations support investigating review F1/F5/F6; no new semantic regression or asymptotic benchmark was executed here.
    """
    method = 'fresh static inspection; interpretation bounded'
    cites = Cites[CurrentSource5, CurrentSource6, CurrentSource7]
    supports = Supports[ReviewF1, ReviewF5, ReviewF6]

