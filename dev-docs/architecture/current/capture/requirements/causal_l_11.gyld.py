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

class CausalTL071(Requirement):
    """
    | T-L071 | P3-127 | 6 | structural surface checks with family-kinded requirements use the satisfies relation. |
    """
    source_row_id = 'T-L071'
    status = 'accepted ledger obligation; detailed cells and later amendments linked, not silently rewritten'
    verification = 'not asserted by row presence'
    cites = Cites[CausalContract, CausalCells, OperatorDecisions, SchedulerPhaseTwo, ZipAcceptance]

class CausalTL072(Requirement):
    """
    | T-L072 | P3-129 | 6 | D8 intent consumption: a non-satisfying pack element gives E_CONSTRAINT exactly as the scalar. |
    """
    source_row_id = 'T-L072'
    status = 'accepted ledger obligation; detailed cells and later amendments linked, not silently rewritten'
    verification = 'not asserted by row presence'
    cites = Cites[CausalContract, CausalCells, OperatorDecisions, SchedulerPhaseTwo, ZipAcceptance]

class CausalTL073(Requirement):
    """
    | T-L073 | P3-130 | 6 | D8 fail-closed: unsupported constraint on a consumed element is hard E_CONSTANT_UNSUPPORTED, never the base scalar type. |
    """
    source_row_id = 'T-L073'
    status = 'accepted ledger obligation; detailed cells and later amendments linked, not silently rewritten'
    verification = 'not asserted by row presence'
    cites = Cites[CausalContract, CausalCells, OperatorDecisions, SchedulerPhaseTwo, ZipAcceptance]

class CausalTL074(Requirement):
    """
    | T-L074 | P3-131 | 6 | Untyped empty list as a pack element is E_PACK_ELEMENT_UNTYPED. |
    """
    source_row_id = 'T-L074'
    status = 'accepted ledger obligation; detailed cells and later amendments linked, not silently rewritten'
    verification = 'not asserted by row presence'
    cites = Cites[CausalContract, CausalCells, OperatorDecisions, SchedulerPhaseTwo, ZipAcceptance]

class CausalTL075(Requirement):
    """
    | T-L075 | P3-139 | 6 | E_PACK_MULTIPLE: a second pack in a primary or family-formal header, with a note for the first |
    """
    source_row_id = 'T-L075'
    status = 'accepted ledger obligation; detailed cells and later amendments linked, not silently rewritten'
    verification = 'not asserted by row presence'
    cites = Cites[CausalContract, CausalCells, OperatorDecisions, SchedulerPhaseTwo, ZipAcceptance]

class CausalTL076(Requirement):
    """
    | T-L076 | P3-145 | 6 | E_PACK_EXPANSION_CONTEXT: expansion inside a bracket whose receiver is an indexable value |
    """
    source_row_id = 'T-L076'
    status = 'accepted ledger obligation; detailed cells and later amendments linked, not silently rewritten'
    verification = 'not asserted by row presence'
    cites = Cites[CausalContract, CausalCells, OperatorDecisions, SchedulerPhaseTwo, ZipAcceptance]

class CausalTL077(Requirement):
    """
    | T-L077 | P3-147 | 6 | E_PACK_LENGTH_MISMATCH: packs zipped in one pattern have different concrete lengths |
    """
    source_row_id = 'T-L077'
    status = 'accepted ledger obligation; detailed cells and later amendments linked, not silently rewritten'
    verification = 'not asserted by row presence'
    cites = Cites[CausalContract, CausalCells, OperatorDecisions, SchedulerPhaseTwo, ZipAcceptance]

