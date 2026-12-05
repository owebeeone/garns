"""requirements/causal_l: scoped records; follow typed links for supporting context."""
from garns_state_types import Requirement
from garns_state_relations import Cites
from garns_state_sources_CausalCells import (
    CausalCells,
)
from garns_state_sources_CausalContract import (
    CausalContract,
)
from garns_state_sources_OperatorDecisions import (
    OperatorDecisions,
)
from garns_state_sources_SchedulerPhaseTwo import (
    SchedulerPhaseTwo,
)
from garns_state_sources_ZipAcceptance import (
    ZipAcceptance,
)

class CausalTL078(Requirement):
    """
    | T-L078 | P3-148 | 6 | E_PACK_ELEMENT_RUNTIME: pack element needing runtime (call step, runtime list or catalogue, non-constant index) |
    """
    source_row_id = 'T-L078'
    status = 'accepted ledger obligation; detailed cells and later amendments linked, not silently rewritten'
    verification = 'not asserted by row presence'
    cites = Cites[CausalContract, CausalCells, OperatorDecisions, SchedulerPhaseTwo, ZipAcceptance]

class CausalTL079(Requirement):
    """
    | T-L079 | P3-150 | 6 | E_PACK_INDEX: non-Integer, negative or out-of-range index in ...[I] or pack_element |
    """
    source_row_id = 'T-L079'
    status = 'accepted ledger obligation; detailed cells and later amendments linked, not silently rewritten'
    verification = 'not asserted by row presence'
    cites = Cites[CausalContract, CausalCells, OperatorDecisions, SchedulerPhaseTwo, ZipAcceptance]

class CausalTL080(Requirement):
    """
    | T-L080 | P3-151 | 6 | E_INDEX_EMPTY: empty brackets on an indexable value |
    """
    source_row_id = 'T-L080'
    status = 'accepted ledger obligation; detailed cells and later amendments linked, not silently rewritten'
    verification = 'not asserted by row presence'
    cites = Cites[CausalContract, CausalCells, OperatorDecisions, SchedulerPhaseTwo, ZipAcceptance]

class CausalTL081(Requirement):
    """
    | T-L081 | P3-152 | 3 | E_NO_SPECIALIZATION is reused with retained rejection evidence |
    """
    source_row_id = 'T-L081'
    status = 'accepted ledger obligation; detailed cells and later amendments linked, not silently rewritten'
    verification = 'not asserted by row presence'
    cites = Cites[CausalContract, CausalCells, OperatorDecisions, SchedulerPhaseTwo, ZipAcceptance]

class CausalTL082(Requirement):
    """
    | T-L082 | P3-160 | 6 | Expansion inside an index bracket (xs[Args...]) gives E_PACK_EXPANSION_CONTEXT |
    """
    source_row_id = 'T-L082'
    status = 'accepted ledger obligation; detailed cells and later amendments linked, not silently rewritten'
    verification = 'not asserted by row presence'
    cites = Cites[CausalContract, CausalCells, OperatorDecisions, SchedulerPhaseTwo, ZipAcceptance]

class CausalTL083(Requirement):
    """
    | T-L083 | P3-162 | 6 | Compile-time scope: template arguments and pack elements never run runtime code |
    """
    source_row_id = 'T-L083'
    status = 'accepted ledger obligation; detailed cells and later amendments linked, not silently rewritten'
    verification = 'not asserted by row presence'
    cites = Cites[CausalContract, CausalCells, OperatorDecisions, SchedulerPhaseTwo, ZipAcceptance]

class CausalTL084(Requirement):
    """
    | T-L084 | P3-163 | 6 | No arbitrary intent-predicate evaluation: unsupported constraints on pack consumption fail closed like scalars |
    """
    source_row_id = 'T-L084'
    status = 'accepted ledger obligation; detailed cells and later amendments linked, not silently rewritten'
    verification = 'not asserted by row presence'
    cites = Cites[CausalContract, CausalCells, OperatorDecisions, SchedulerPhaseTwo, ZipAcceptance]

