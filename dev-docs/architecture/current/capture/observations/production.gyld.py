"""observations/production: scoped records; follow typed links for supporting context."""
from garns_state_types import Observation
from garns_state_relations import Cites, Contradicts
from garns_state_requirements_application import (
    NativeConsumers,
)
from garns_state_sources_CurrentSource1 import (
    CurrentSource1,
)
from garns_state_sources_CurrentSource2 import (
    CurrentSource2,
)
from garns_state_sources_CurrentSource3 import (
    CurrentSource3,
)

class PythonProduction(Observation):
    """
    At capture time validator._check_snapshot calls the Python Resolver facade; analyzer._analyze_snapshot imports frontend.analysis; resolved_graph.from_documents imports the adapter. Thus production semantic cutover is not done, regardless of preparatory native APIs.
    """
    method = 'fresh static inspection'
    date = '2026-11-03'
    cites = Cites[CurrentSource1, CurrentSource2, CurrentSource3]
    contradicts = Contradicts[NativeConsumers]

