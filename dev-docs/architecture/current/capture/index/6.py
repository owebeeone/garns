"""Assembly only: no duplicated domain information."""
from gyld import Component, use
from garns_state_requirements_causal_l_3 import (
    CausalTL021,
)
from garns_state_requirements_causal_l_4 import (
    CausalTL022,
    CausalTL023,
    CausalTL024,
    CausalTL025,
    CausalTL026,
    CausalTL027,
    CausalTL028,
)
from garns_state_requirements_causal_l_5 import (
    CausalTL029,
    CausalTL030,
    CausalTL031,
    CausalTL032,
    CausalTL033,
    CausalTL034,
    CausalTL035,
)
from garns_state_requirements_causal_l_6 import (
    CausalTL036,
    CausalTL037,
    CausalTL038,
)

class StateIndex6(Component):
    """Flat root slots; record ownership is not code/deployment ownership."""
    causaltl021 = use(CausalTL021)
    causaltl022 = use(CausalTL022)
    causaltl023 = use(CausalTL023)
    causaltl024 = use(CausalTL024)
    causaltl025 = use(CausalTL025)
    causaltl026 = use(CausalTL026)
    causaltl027 = use(CausalTL027)
    causaltl028 = use(CausalTL028)
    causaltl029 = use(CausalTL029)
    causaltl030 = use(CausalTL030)
    causaltl031 = use(CausalTL031)
    causaltl032 = use(CausalTL032)
    causaltl033 = use(CausalTL033)
    causaltl034 = use(CausalTL034)
    causaltl035 = use(CausalTL035)
    causaltl036 = use(CausalTL036)
    causaltl037 = use(CausalTL037)
    causaltl038 = use(CausalTL038)
