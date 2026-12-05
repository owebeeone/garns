"""Assembly only: no duplicated domain information."""
from gyld import Component, use
from garns_state_requirements_causal_l_10 import (
    CausalTL064,
    CausalTL065,
    CausalTL066,
    CausalTL067,
    CausalTL068,
    CausalTL069,
    CausalTL070,
)
from garns_state_requirements_causal_l_11 import (
    CausalTL071,
    CausalTL072,
    CausalTL073,
    CausalTL074,
)
from garns_state_requirements_causal_l_9 import (
    CausalTL057,
    CausalTL058,
    CausalTL059,
    CausalTL060,
    CausalTL061,
    CausalTL062,
    CausalTL063,
)

class StateIndex8(Component):
    """Flat root slots; record ownership is not code/deployment ownership."""
    causaltl057 = use(CausalTL057)
    causaltl058 = use(CausalTL058)
    causaltl059 = use(CausalTL059)
    causaltl060 = use(CausalTL060)
    causaltl061 = use(CausalTL061)
    causaltl062 = use(CausalTL062)
    causaltl063 = use(CausalTL063)
    causaltl064 = use(CausalTL064)
    causaltl065 = use(CausalTL065)
    causaltl066 = use(CausalTL066)
    causaltl067 = use(CausalTL067)
    causaltl068 = use(CausalTL068)
    causaltl069 = use(CausalTL069)
    causaltl070 = use(CausalTL070)
    causaltl071 = use(CausalTL071)
    causaltl072 = use(CausalTL072)
    causaltl073 = use(CausalTL073)
    causaltl074 = use(CausalTL074)
