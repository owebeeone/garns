"""Assembly only: no duplicated domain information."""
from gyld import Component, use
from garns_state_requirements_causal_c_2 import (
    CausalTC11,
    CausalTC12,
    CausalTC13,
    CausalTC14,
)
from garns_state_requirements_causal_c_3 import (
    CausalTC15,
    CausalTC16,
    CausalTC17,
    CausalTC18,
    CausalTC19,
    CausalTC20,
    CausalTC21,
)
from garns_state_requirements_causal_c_4 import (
    CausalTC22,
    CausalTC23,
    CausalTC24,
    CausalTC25,
    CausalTC26,
    CausalTC27,
    CausalTC28,
)

class StateIndex14(Component):
    """Flat root slots; record ownership is not code/deployment ownership."""
    causaltc11 = use(CausalTC11)
    causaltc12 = use(CausalTC12)
    causaltc13 = use(CausalTC13)
    causaltc14 = use(CausalTC14)
    causaltc15 = use(CausalTC15)
    causaltc16 = use(CausalTC16)
    causaltc17 = use(CausalTC17)
    causaltc18 = use(CausalTC18)
    causaltc19 = use(CausalTC19)
    causaltc20 = use(CausalTC20)
    causaltc21 = use(CausalTC21)
    causaltc22 = use(CausalTC22)
    causaltc23 = use(CausalTC23)
    causaltc24 = use(CausalTC24)
    causaltc25 = use(CausalTC25)
    causaltc26 = use(CausalTC26)
    causaltc27 = use(CausalTC27)
    causaltc28 = use(CausalTC28)
