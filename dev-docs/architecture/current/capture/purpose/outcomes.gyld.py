"""purpose/outcomes: scoped records; follow typed links for supporting context."""
from garns_state_types import Outcome
from garns_state_relations import Cites
from garns_state_sources_OperatorDecisions import (
    OperatorDecisions,
)
from garns_state_sources_PhaseThree import (
    PhaseThree,
)
from garns_state_sources_SchemaAcceptance import (
    SchemaAcceptance,
)

class NativeCompletion(Outcome):
    """
    Complete the production Rust semantic transition: loaded GARNS input produces checked, inspectable Rust-owned results used by Python check, analyze and graph consumers. Preserve the language/API contracts and explicit accepted corrections.
    """
    cites = Cites[PhaseThree, OperatorDecisions]

class SchemaUsability(Outcome):
    """
    Make a representative synthetic GARNS schema usable through Rust checking, analysis, graph serialization/import and the real Python consumer, with required fields, identities, constraints and relationships preserved. This is compiler-consumer acceptance, not implementation of a SQL backend.
    """
    cites = Cites[PhaseThree, SchemaAcceptance]

