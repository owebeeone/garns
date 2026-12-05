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

class CausalTL001(Requirement):
    """
    | T-L001 | P3-001 | 3 | F1: a provably inapplicable candidate must not soften an independent E_MEMBER |
    """
    source_row_id = 'T-L001'
    status = 'accepted ledger obligation; detailed cells and later amendments linked, not silently rewritten'
    verification = 'not asserted by row presence'
    cites = Cites[CausalContract, CausalCells, OperatorDecisions, SchedulerPhaseTwo, ZipAcceptance]

class CausalTL002(Requirement):
    """
    | T-L002 | P3-003 | 2 | F3: a fixed family-signature decision is type evidence, not value evidence |
    """
    source_row_id = 'T-L002'
    status = 'accepted ledger obligation; detailed cells and later amendments linked, not silently rewritten'
    verification = 'not asserted by row presence'
    cites = Cites[CausalContract, CausalCells, OperatorDecisions, SchedulerPhaseTwo, ZipAcceptance]

class CausalTL003(Requirement):
    """
    | T-L003 | P3-004 | 3 | No candidates, one rejection, several rejections, one viable, several viable with a unique winner, ambiguity, no implementation |
    """
    source_row_id = 'T-L003'
    status = 'accepted ledger obligation; detailed cells and later amendments linked, not silently rewritten'
    verification = 'not asserted by row presence'
    cites = Cites[CausalContract, CausalCells, OperatorDecisions, SchedulerPhaseTwo, ZipAcceptance]

class CausalTL004(Requirement):
    """
    | T-L004 | P3-005 | 3 | Decisive supplied input versus decisive closed input with an unused supplied sibling; fixed declared type or signature versus varying value |
    """
    source_row_id = 'T-L004'
    status = 'accepted ledger obligation; detailed cells and later amendments linked, not silently rewritten'
    verification = 'not asserted by row presence'
    cites = Cites[CausalContract, CausalCells, OperatorDecisions, SchedulerPhaseTwo, ZipAcceptance]

class CausalTL005(Requirement):
    """
    | T-L005 | P3-006 | 3 | Adding, removing or reordering an inapplicable candidate, or replacing an unused argument, changes no unrelated hard or soft classification |
    """
    source_row_id = 'T-L005'
    status = 'accepted ledger obligation; detailed cells and later amendments linked, not silently rewritten'
    verification = 'not asserted by row presence'
    cites = Cites[CausalContract, CausalCells, OperatorDecisions, SchedulerPhaseTwo, ZipAcceptance]

class CausalTL006(Requirement):
    """
    | T-L006 | P3-007 | 3 | Written scalar or default versus formed captured element; empty, one and many-element packs; shared tails; nested constructor captures |
    """
    source_row_id = 'T-L006'
    status = 'accepted ledger obligation; detailed cells and later amendments linked, not silently rewritten'
    verification = 'not asserted by row presence'
    cites = Cites[CausalContract, CausalCells, OperatorDecisions, SchedulerPhaseTwo, ZipAcceptance]

class CausalTL007(Requirement):
    """
    | T-L007 | P3-008 | 3 | Non-deduced success, mismatch, pending and hard body failure; deferred applications, expansions, family completion and indexing rechecked when concrete |
    """
    source_row_id = 'T-L007'
    status = 'accepted ledger obligation; detailed cells and later amendments linked, not silently rewritten'
    verification = 'not asserted by row presence'
    cites = Cites[CausalContract, CausalCells, OperatorDecisions, SchedulerPhaseTwo, ZipAcceptance]

