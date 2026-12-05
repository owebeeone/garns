"""observations/tooling: scoped records; follow typed links for supporting context."""
from garns_state_types import Observation
from garns_state_relations import Cites
from garns_state_sources_CurrentSource8 import (
    CurrentSource8,
)
from garns_state_sources_CurrentSource9 import (
    CurrentSource9,
)
from garns_state_sources_ExactNumbers import (
    ExactNumbers,
)
from garns_state_sources_TautReleaseSwitch import (
    TautReleaseSwitch,
)

class FeatureEnabled(Observation):
    """
    Current Cargo.toml enables the existing serde_json arbitrary_precision feature. This verifies the line is present, not that every report path preserves exact integers.
    """
    method = 'fresh manifest inspection'
    cites = Cites[CurrentSource8, ExactNumbers]

class CompilerPin(Observation):
    """
    The development compiler requirements file pins taut-proto 0.11.1. Earlier release-switch generation results are retained as historical evidence; this capture did not reinstall or regenerate bindings.
    """
    method = 'fresh pin inspection plus attributed earlier verification'
    cites = Cites[CurrentSource9, TautReleaseSwitch]

