"""Assembly only: no duplicated domain information."""
from gyld import Component, use
from garns_state_requirements_causal_l_19 import (
    CausalTL129,
    CausalTL130,
    CausalTL131,
    CausalTL132,
    CausalTL133,
)
from garns_state_requirements_causal_s import (
    CausalTS01,
    CausalTS02,
    CausalTS03,
    CausalTS04,
    CausalTS05,
    CausalTS06,
    CausalTS07,
)
from garns_state_requirements_causal_s_2 import (
    CausalTS08,
    CausalTS09,
    CausalTS10,
    CausalTS11,
    CausalTS12,
    CausalTS13,
)

class StateIndex12(Component):
    """Flat root slots; record ownership is not code/deployment ownership."""
    causaltl129 = use(CausalTL129)
    causaltl130 = use(CausalTL130)
    causaltl131 = use(CausalTL131)
    causaltl132 = use(CausalTL132)
    causaltl133 = use(CausalTL133)
    causalts01 = use(CausalTS01)
    causalts02 = use(CausalTS02)
    causalts03 = use(CausalTS03)
    causalts04 = use(CausalTS04)
    causalts05 = use(CausalTS05)
    causalts06 = use(CausalTS06)
    causalts07 = use(CausalTS07)
    causalts08 = use(CausalTS08)
    causalts09 = use(CausalTS09)
    causalts10 = use(CausalTS10)
    causalts11 = use(CausalTS11)
    causalts12 = use(CausalTS12)
    causalts13 = use(CausalTS13)
