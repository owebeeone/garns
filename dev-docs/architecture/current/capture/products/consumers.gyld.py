"""Production consumers and the evidence product required to accept their switch."""
from garns_state_types import Deliverable
from garns_state_relations import Cites, MustMeet, Serves
from garns_state_purpose_outcomes import NativeCompletion, SchemaUsability
from garns_state_requirements_application import NativeConsumers, LoadedCst, CompleteVsPassed
from garns_state_sources_PhaseThree import PhaseThree
from garns_state_sources_SchemaAcceptance import SchemaAcceptance

class PythonConsumerProduct(Deliverable):
    """Real public check, analyze and graph routes consuming Rust-owned results."""
    consumer = 'GARNS application and database-schema tooling'
    responsible_component = 'Python entry points and PyO3 adapters'
    required_content = 'existing call/report contracts with honest errors, pending obligations and no semantic fallback'
    representation = 'existing public Python API over a freshly built native extension'
    acceptance_meaning = 'real entry points succeed/fail appropriately with Python semantic imports blocked'
    definition_status = 'public contracts preserved; native acceptance still required'
    acceptance_status = 'production entries still use Python semantics'
    mustmeet = MustMeet[NativeConsumers, LoadedCst, CompleteVsPassed]
    serves = Serves[NativeCompletion, SchemaUsability]
    cites = Cites[PhaseThree]

class SchemaAcceptanceEvidence(Deliverable):
    """A scoped current-source acceptance record, not an assertion of a passed test."""
    consumer = 'owner deciding whether schema use and production cutover are ready'
    responsible_component = 'native acceptance verification'
    required_content = 'exact source/extension identity, positive and negative results, source/live/import assertions and exclusions'
    representation = 'named executable tests and an attributable results record'
    acceptance_meaning = 'required schema fields, identities, constraints and relationships survive the real consumer route'
    definition_status = 'prepared synthetic test is evidence specification, not execution'
    acceptance_status = 'unverified on the combined source; no SQL backend acceptance claimed'
    mustmeet = MustMeet[NativeConsumers, LoadedCst, CompleteVsPassed]
    serves = Serves[NativeCompletion, SchemaUsability]
    cites = Cites[SchemaAcceptance, PhaseThree]
