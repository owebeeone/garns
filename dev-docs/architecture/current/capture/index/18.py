"""Assembly only: no duplicated domain information."""
from gyld import Component, use
from garns_state_meaning_distinctions import (
    DeclarationAndUse,
    OwnerKinds,
)
from garns_state_requirements_api_coverage import (
    ApiCoverage10,
    ApiCoverage11,
    ApiCoverage12,
    ApiCoverage13,
    ApiCoverage14,
    ApiCoverage15,
)
from garns_state_requirements_api_coverage_2 import (
    ApiCoverage16,
    ApiCoverage17,
    ApiCoverage18,
    ApiCoverage19,
    ApiCoverage20,
    ApiCoverage21,
    ApiCoverage22,
    ApiCoverage23,
    ApiCoverage24,
    ApiCoverage25,
)

class StateIndex18(Component):
    """Flat root slots; record ownership is not code/deployment ownership."""
    apicoverage10 = use(ApiCoverage10)
    apicoverage11 = use(ApiCoverage11)
    apicoverage12 = use(ApiCoverage12)
    apicoverage13 = use(ApiCoverage13)
    apicoverage14 = use(ApiCoverage14)
    apicoverage15 = use(ApiCoverage15)
    apicoverage16 = use(ApiCoverage16)
    apicoverage17 = use(ApiCoverage17)
    apicoverage18 = use(ApiCoverage18)
    apicoverage19 = use(ApiCoverage19)
    apicoverage20 = use(ApiCoverage20)
    apicoverage21 = use(ApiCoverage21)
    apicoverage22 = use(ApiCoverage22)
    apicoverage23 = use(ApiCoverage23)
    apicoverage24 = use(ApiCoverage24)
    apicoverage25 = use(ApiCoverage25)
    declarationanduse = use(DeclarationAndUse)
    ownerkinds = use(OwnerKinds)
