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

class CausalTL099(Requirement):
    """
    | T-L099 | P3-192 | 6 | Dependent mismatch before or after an independent invalid explicit element stays hard |
    """
    source_row_id = 'T-L099'
    status = 'accepted ledger obligation; detailed cells and later amendments linked, not silently rewritten'
    verification = 'not asserted by row presence'
    cites = Cites[CausalContract, CausalCells, OperatorDecisions, SchedulerPhaseTwo, ZipAcceptance]

class CausalTL100(Requirement):
    """
    | T-L100 | P3-193 | 3 | Dependent mismatch before or after an independent invalid default stays hard |
    """
    source_row_id = 'T-L100'
    status = 'accepted ledger obligation; detailed cells and later amendments linked, not silently rewritten'
    verification = 'not asserted by row presence'
    cites = Cites[CausalContract, CausalCells, OperatorDecisions, SchedulerPhaseTwo, ZipAcceptance]

class CausalTL101(Requirement):
    """
    | T-L101 | P3-194 | 3 | No leaked captures, applied definitions or references after candidate rejection |
    """
    source_row_id = 'T-L101'
    status = 'accepted ledger obligation; detailed cells and later amendments linked, not silently rewritten'
    verification = 'not asserted by row presence'
    cites = Cites[CausalContract, CausalCells, OperatorDecisions, SchedulerPhaseTwo, ZipAcceptance]

class CausalTL102(Requirement):
    """
    | T-L102 | P3-197 | 6 | Shared authored-AST immutability across instantiation, matching and rejection |
    """
    source_row_id = 'T-L102'
    status = 'accepted ledger obligation; detailed cells and later amendments linked, not silently rewritten'
    verification = 'not asserted by row presence'
    cites = Cites[CausalContract, CausalCells, OperatorDecisions, SchedulerPhaseTwo, ZipAcceptance]

class CausalTL103(Requirement):
    """
    | T-L103 | P3-199 | 6 | Positioned E_ARITY with packs: excess, missing fixed prefix, forwarded excess |
    """
    source_row_id = 'T-L103'
    status = 'accepted ledger obligation; detailed cells and later amendments linked, not silently rewritten'
    verification = 'not asserted by row presence'
    cites = Cites[CausalContract, CausalCells, OperatorDecisions, SchedulerPhaseTwo, ZipAcceptance]

class CausalTL104(Requirement):
    """
    | T-L104 | P3-203 | 6 | Near-scope value shadows outer type, no outer-type fallback; duplicate declarations and inherited/import ambiguities stay positioned errors |
    """
    source_row_id = 'T-L104'
    status = 'accepted ledger obligation; detailed cells and later amendments linked, not silently rewritten'
    verification = 'not asserted by row presence'
    cites = Cites[CausalContract, CausalCells, OperatorDecisions, SchedulerPhaseTwo, ZipAcceptance]

class CausalTL105(Requirement):
    """
    | T-L105 | P3-204 | 6 | Transparent aliases preserve type/value/module/family/component categories; Foo[X] yields its selected category, not AST shape |
    """
    source_row_id = 'T-L105'
    status = 'accepted ledger obligation; detailed cells and later amendments linked, not silently rewritten'
    verification = 'not asserted by row presence'
    cites = Cites[CausalContract, CausalCells, OperatorDecisions, SchedulerPhaseTwo, ZipAcceptance]

