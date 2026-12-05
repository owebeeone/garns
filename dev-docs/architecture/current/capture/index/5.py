"""Assembly only: no duplicated domain information."""
from gyld import Component, use
from garns_state_requirements_causal_l import (
    CausalTL003,
    CausalTL004,
    CausalTL005,
    CausalTL006,
    CausalTL007,
)
from garns_state_requirements_causal_l_2 import (
    CausalTL008,
    CausalTL009,
    CausalTL010,
    CausalTL011,
    CausalTL012,
    CausalTL013,
    CausalTL014,
)
from garns_state_requirements_causal_l_3 import (
    CausalTL015,
    CausalTL016,
    CausalTL017,
    CausalTL018,
    CausalTL019,
    CausalTL020,
)

class StateIndex5(Component):
    """Flat root slots; record ownership is not code/deployment ownership."""
    causaltl003 = use(CausalTL003)
    causaltl004 = use(CausalTL004)
    causaltl005 = use(CausalTL005)
    causaltl006 = use(CausalTL006)
    causaltl007 = use(CausalTL007)
    causaltl008 = use(CausalTL008)
    causaltl009 = use(CausalTL009)
    causaltl010 = use(CausalTL010)
    causaltl011 = use(CausalTL011)
    causaltl012 = use(CausalTL012)
    causaltl013 = use(CausalTL013)
    causaltl014 = use(CausalTL014)
    causaltl015 = use(CausalTL015)
    causaltl016 = use(CausalTL016)
    causaltl017 = use(CausalTL017)
    causaltl018 = use(CausalTL018)
    causaltl019 = use(CausalTL019)
    causaltl020 = use(CausalTL020)
