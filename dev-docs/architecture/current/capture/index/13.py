"""Assembly only: no duplicated domain information."""
from gyld import Component, use
from garns_state_requirements_causal_c import (
    CausalTC01,
    CausalTC02,
    CausalTC03,
    CausalTC04,
    CausalTC05,
    CausalTC06,
    CausalTC07,
)
from garns_state_requirements_causal_c_2 import (
    CausalTC08,
    CausalTC09,
    CausalTC10,
)
from garns_state_requirements_causal_s_2 import (
    CausalTS14,
)
from garns_state_requirements_causal_s_3 import (
    CausalTS15,
    CausalTS16,
    CausalTS17,
    CausalTS18,
    CausalTS19,
    CausalTS20,
    CausalTS21,
)

class StateIndex13(Component):
    """Flat root slots; record ownership is not code/deployment ownership."""
    causalts14 = use(CausalTS14)
    causalts15 = use(CausalTS15)
    causalts16 = use(CausalTS16)
    causalts17 = use(CausalTS17)
    causalts18 = use(CausalTS18)
    causalts19 = use(CausalTS19)
    causalts20 = use(CausalTS20)
    causalts21 = use(CausalTS21)
    causaltc01 = use(CausalTC01)
    causaltc02 = use(CausalTC02)
    causaltc03 = use(CausalTC03)
    causaltc04 = use(CausalTC04)
    causaltc05 = use(CausalTC05)
    causaltc06 = use(CausalTC06)
    causaltc07 = use(CausalTC07)
    causaltc08 = use(CausalTC08)
    causaltc09 = use(CausalTC09)
    causaltc10 = use(CausalTC10)
