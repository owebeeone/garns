"""Assembly only: no duplicated domain information."""
from gyld import Component, use
from garns_state_contracts_complete_api_declaration_coverage_ledger import (
    TransportSection9,
    TransportSection9Part1,
)
from garns_state_contracts_complete_api_declaration_coverage_ledger_2 import (
    TransportSection9Part2,
)
from garns_state_contracts_expressions_constants_and_occurrence_observations_3 import (
    TransportSection7Part4,
)
from garns_state_contracts_import_integrity_identity_and_compatibility import (
    TransportSection10,
    TransportSection10Part1,
    TransportSection10Part2,
)
from garns_state_contracts_native_facts_are_prerequisites_not_serializer_repair import (
    TransportSection8,
    TransportSection8Part1,
)
from garns_state_contracts_native_facts_are_prerequisites_not_serializer_repair_2 import (
    TransportSection8Part2,
    TransportSection8Part3,
)
from garns_state_contracts_supersession_and_required_review_package import (
    TransportSection11,
    TransportSection11Part1,
    TransportSection11Part2,
)
from garns_state_requirements_api_coverage import (
    ApiCoverage6,
    ApiCoverage7,
    ApiCoverage8,
    ApiCoverage9,
)

class StateIndex17(Component):
    """Flat root slots; record ownership is not code/deployment ownership."""
    transportsection7part4 = use(TransportSection7Part4)
    transportsection8 = use(TransportSection8)
    transportsection8part1 = use(TransportSection8Part1)
    transportsection8part2 = use(TransportSection8Part2)
    transportsection8part3 = use(TransportSection8Part3)
    transportsection9 = use(TransportSection9)
    transportsection9part1 = use(TransportSection9Part1)
    transportsection9part2 = use(TransportSection9Part2)
    transportsection10 = use(TransportSection10)
    transportsection10part1 = use(TransportSection10Part1)
    transportsection10part2 = use(TransportSection10Part2)
    transportsection11 = use(TransportSection11)
    transportsection11part1 = use(TransportSection11Part1)
    transportsection11part2 = use(TransportSection11Part2)
    apicoverage6 = use(ApiCoverage6)
    apicoverage7 = use(ApiCoverage7)
    apicoverage8 = use(ApiCoverage8)
    apicoverage9 = use(ApiCoverage9)
