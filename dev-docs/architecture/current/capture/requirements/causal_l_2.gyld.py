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

class CausalTL008(Requirement):
    """
    | T-L008 | P3-009 | 3 | Same semantic instance through distinct callers, soft then hard and hard then soft, warm and cold, distinct capture sites, nested contexts |
    """
    source_row_id = 'T-L008'
    status = 'accepted ledger obligation; detailed cells and later amendments linked, not silently rewritten'
    verification = 'not asserted by row presence'
    cites = Cites[CausalContract, CausalCells, OperatorDecisions, SchedulerPhaseTwo, ZipAcceptance]

class CausalTL009(Requirement):
    """
    | T-L009 | P3-010 | 3 | Selected-body errors, ambiguity, cycles, budget exhaustion and unsupported services stay hard; failed work never becomes a cached success |
    """
    source_row_id = 'T-L009'
    status = 'accepted ledger obligation; detailed cells and later amendments linked, not silently rewritten'
    verification = 'not asserted by row presence'
    cites = Cites[CausalContract, CausalCells, OperatorDecisions, SchedulerPhaseTwo, ZipAcceptance]

class CausalTL010(Requirement):
    """
    | T-L010 | P3-011 | 2 | F1 containment: the two-candidate F1 variant and its permutation no longer resolve silently |
    """
    source_row_id = 'T-L010'
    status = 'accepted ledger obligation; detailed cells and later amendments linked, not silently rewritten'
    verification = 'not asserted by row presence'
    cites = Cites[CausalContract, CausalCells, OperatorDecisions, SchedulerPhaseTwo, ZipAcceptance]

class CausalTL011(Requirement):
    """
    | T-L011 | P3-013 | 2 | One definition owns the rejection-code lists, hard codes, code-to-facet selections and the untyped-empty-list condition |
    """
    source_row_id = 'T-L011'
    status = 'accepted ledger obligation; detailed cells and later amendments linked, not silently rewritten'
    verification = 'not asserted by row presence'
    cites = Cites[CausalContract, CausalCells, OperatorDecisions, SchedulerPhaseTwo, ZipAcceptance]

class CausalTL012(Requirement):
    """
    | T-L012 | P3-014 | 5 | Contextual replay of the record parts accepted at Checkpoint 1 matches the reference |
    """
    source_row_id = 'T-L012'
    status = 'accepted ledger obligation; detailed cells and later amendments linked, not silently rewritten'
    verification = 'not asserted by row presence'
    cites = Cites[CausalContract, CausalCells, OperatorDecisions, SchedulerPhaseTwo, ZipAcceptance]

class CausalTL013(Requirement):
    """
    | T-L013 | P3-020 | 6 | Ambiguity checking is pairwise among matching candidates only: documented exception bounded by their number |
    """
    source_row_id = 'T-L013'
    status = 'accepted ledger obligation; detailed cells and later amendments linked, not silently rewritten'
    verification = 'not asserted by row presence'
    cites = Cites[CausalContract, CausalCells, OperatorDecisions, SchedulerPhaseTwo, ZipAcceptance]

class CausalTL014(Requirement):
    """
    | T-L014 | P3-034 | 6 | Cycle detection uses instance identity: a request already in progress is a cycle |
    """
    source_row_id = 'T-L014'
    status = 'accepted ledger obligation; detailed cells and later amendments linked, not silently rewritten'
    verification = 'not asserted by row presence'
    cites = Cites[CausalContract, CausalCells, OperatorDecisions, SchedulerPhaseTwo, ZipAcceptance]

