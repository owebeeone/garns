"""requirements/causal_s: scoped records; follow typed links for supporting context."""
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

class CausalTS08(Requirement):
    """
    | T-S08 | `capture_patterns.rs:136` | non-deduced selected checks need replay-use recipes | to assign |
    """
    source_row_id = 'T-S08'
    status = 'accepted ledger obligation; detailed cells and later amendments linked, not silently rewritten'
    verification = 'not asserted by row presence'
    cites = Cites[CausalContract, CausalCells, OperatorDecisions, SchedulerPhaseTwo, ZipAcceptance]

class CausalTS09(Requirement):
    """
    | T-S09 | `argument_uses.rs:181` | application requires a supported formed family | to assign |
    """
    source_row_id = 'T-S09'
    status = 'accepted ledger obligation; detailed cells and later amendments linked, not silently rewritten'
    verification = 'not asserted by row presence'
    cites = Cites[CausalContract, CausalCells, OperatorDecisions, SchedulerPhaseTwo, ZipAcceptance]

class CausalTS10(Requirement):
    """
    | T-S10 | `argument_uses.rs:241` | pending causal applications need captured argument uses | to assign |
    """
    source_row_id = 'T-S10'
    status = 'accepted ledger obligation; detailed cells and later amendments linked, not silently rewritten'
    verification = 'not asserted by row presence'
    cites = Cites[CausalContract, CausalCells, OperatorDecisions, SchedulerPhaseTwo, ZipAcceptance]

class CausalTS11(Requirement):
    """
    | T-S11 | `expansion_uses.rs:97` | pending causal expansions need symbolic use packs | to assign |
    """
    source_row_id = 'T-S11'
    status = 'accepted ledger obligation; detailed cells and later amendments linked, not silently rewritten'
    verification = 'not asserted by row presence'
    cites = Cites[CausalContract, CausalCells, OperatorDecisions, SchedulerPhaseTwo, ZipAcceptance]

class CausalTS12(Requirement):
    """
    | T-S12 | `family_uses.rs:80` | pending family completion needs symbolic use packs | to assign |
    """
    source_row_id = 'T-S12'
    status = 'accepted ledger obligation; detailed cells and later amendments linked, not silently rewritten'
    verification = 'not asserted by row presence'
    cites = Cites[CausalContract, CausalCells, OperatorDecisions, SchedulerPhaseTwo, ZipAcceptance]

class CausalTS13(Requirement):
    """
    | T-S13 | `pack_index_uses.rs:69` | pending pack indices need symbolic use selection | to assign |
    """
    source_row_id = 'T-S13'
    status = 'accepted ledger obligation; detailed cells and later amendments linked, not silently rewritten'
    verification = 'not asserted by row presence'
    cites = Cites[CausalContract, CausalCells, OperatorDecisions, SchedulerPhaseTwo, ZipAcceptance]

class CausalTS14(Requirement):
    """
    | T-S14 | `pack_builtin_uses.rs:150` | pending pack builtins need symbolic use selection | to assign |
    """
    source_row_id = 'T-S14'
    status = 'accepted ledger obligation; detailed cells and later amendments linked, not silently rewritten'
    verification = 'not asserted by row presence'
    cites = Cites[CausalContract, CausalCells, OperatorDecisions, SchedulerPhaseTwo, ZipAcceptance]

