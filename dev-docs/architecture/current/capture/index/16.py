"""Assembly only: no duplicated domain information."""
from gyld import Component, use
from garns_state_contracts_confirmed_probes_and_requirements import (
    TransportSection2Part1,
)
from garns_state_contracts_confirmed_probes_and_requirements_2 import (
    TransportSection2Part2,
)
from garns_state_contracts_expressions_constants_and_occurrence_observations import (
    TransportSection7,
    TransportSection7Part1,
)
from garns_state_contracts_expressions_constants_and_occurrence_observations_2 import (
    TransportSection7Part2,
)
from garns_state_contracts_expressions_constants_and_occurrence_observations_3 import (
    TransportSection7Part3,
)
from garns_state_contracts_namespace_domains_lookup_rows_and_pending_inspection import (
    TransportSection5,
    TransportSection5Part1,
)
from garns_state_contracts_namespace_domains_lookup_rows_and_pending_inspection_2 import (
    TransportSection5Part2,
)
from garns_state_contracts_one_wire_proposal_and_unchanged_existing_routes import (
    TransportSection3,
    TransportSection3Part1,
    TransportSection3Part2,
)
from garns_state_contracts_ownership_canonical_members_and_contextual_reference import (
    TransportSection4,
    TransportSection4Part1,
)
from garns_state_contracts_ownership_canonical_members_and_contextual_reference_2 import (
    TransportSection4Part2,
)
from garns_state_contracts_surface_projection_with_one_complete_rule_set import (
    TransportSection6,
    TransportSection6Part1,
)
from garns_state_contracts_surface_projection_with_one_complete_rule_set_2 import (
    TransportSection6Part2,
)

class StateIndex16(Component):
    """Flat root slots; record ownership is not code/deployment ownership."""
    transportsection2part1 = use(TransportSection2Part1)
    transportsection2part2 = use(TransportSection2Part2)
    transportsection3 = use(TransportSection3)
    transportsection3part1 = use(TransportSection3Part1)
    transportsection3part2 = use(TransportSection3Part2)
    transportsection4 = use(TransportSection4)
    transportsection4part1 = use(TransportSection4Part1)
    transportsection4part2 = use(TransportSection4Part2)
    transportsection5 = use(TransportSection5)
    transportsection5part1 = use(TransportSection5Part1)
    transportsection5part2 = use(TransportSection5Part2)
    transportsection6 = use(TransportSection6)
    transportsection6part1 = use(TransportSection6Part1)
    transportsection6part2 = use(TransportSection6Part2)
    transportsection7 = use(TransportSection7)
    transportsection7part1 = use(TransportSection7Part1)
    transportsection7part2 = use(TransportSection7Part2)
    transportsection7part3 = use(TransportSection7Part3)
