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

class CausalTL057(Requirement):
    """
    | T-L057 | P3-103 | 6 | Scalar Uses[Store] auto-applies; Store forwarded in a pack is hard E_ARGUMENT_KIND; Store[] forwards. |
    """
    source_row_id = 'T-L057'
    status = 'accepted ledger obligation; detailed cells and later amendments linked, not silently rewritten'
    verification = 'not asserted by row presence'
    cites = Cites[CausalContract, CausalCells, OperatorDecisions, SchedulerPhaseTwo, ZipAcceptance]

class CausalTL058(Requirement):
    """
    | T-L058 | P3-104 | 6 | Hard H1 mismatch message names the family, suggests Store[], and notes the element's capture site. |
    """
    source_row_id = 'T-L058'
    status = 'accepted ledger obligation; detailed cells and later amendments linked, not silently rewritten'
    verification = 'not asserted by row presence'
    cites = Cites[CausalContract, CausalCells, OperatorDecisions, SchedulerPhaseTwo, ZipAcceptance]

class CausalTL059(Requirement):
    """
    | T-L059 | P3-105 | 3 | Deduction: module M candidate nonviable for captured Store; family-formal candidate selected. |
    """
    source_row_id = 'T-L059'
    status = 'accepted ledger obligation; detailed cells and later amendments linked, not silently rewritten'
    verification = 'not asserted by row presence'
    cites = Cites[CausalContract, CausalCells, OperatorDecisions, SchedulerPhaseTwo, ZipAcceptance]

class CausalTL060(Requirement):
    """
    | T-L060 | P3-109 | 6 | H2 worked row: module M[type T] with Pair is E_FAMILY_SIGNATURE (extra parameter has no default). |
    """
    source_row_id = 'T-L060'
    status = 'accepted ledger obligation; detailed cells and later amendments linked, not silently rewritten'
    verification = 'not asserted by row presence'
    cites = Cites[CausalContract, CausalCells, OperatorDecisions, SchedulerPhaseTwo, ZipAcceptance]

class CausalTL061(Requirement):
    """
    | T-L061 | P3-112 | 6 | H2 worked row: module M[...Xs] with Head is E_FAMILY_SIGNATURE (Head rejects M[]). |
    """
    source_row_id = 'T-L061'
    status = 'accepted ledger obligation; detailed cells and later amendments linked, not silently rewritten'
    verification = 'not asserted by row presence'
    cites = Cites[CausalContract, CausalCells, OperatorDecisions, SchedulerPhaseTwo, ZipAcceptance]

class CausalTL062(Requirement):
    """
    | T-L062 | P3-114 | 6 | H2 worked row: module M[...Xs] with Box is E_FAMILY_SIGNATURE (no pack). |
    """
    source_row_id = 'T-L062'
    status = 'accepted ledger obligation; detailed cells and later amendments linked, not silently rewritten'
    verification = 'not asserted by row presence'
    cites = Cites[CausalContract, CausalCells, OperatorDecisions, SchedulerPhaseTwo, ZipAcceptance]

class CausalTL063(Requirement):
    """
    | T-L063 | P3-115 | 6 | H2 worked row: module M[target T] with Box is E_FAMILY_SIGNATURE (kind). |
    """
    source_row_id = 'T-L063'
    status = 'accepted ledger obligation; detailed cells and later amendments linked, not silently rewritten'
    verification = 'not asserted by row presence'
    cites = Cites[CausalContract, CausalCells, OperatorDecisions, SchedulerPhaseTwo, ZipAcceptance]

