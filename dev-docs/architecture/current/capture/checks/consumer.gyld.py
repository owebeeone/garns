"""Required checks. These declarations do not run tests or derive readiness."""
from garns_state_types import CheckSpecification, Scenario
from garns_state_relations import Assesses, Cites, HasScenario
from garns_state_products_consumers import PythonConsumerProduct, SchemaAcceptanceEvidence
from garns_state_products_publication import PublishedSnapshotProduct
from garns_state_sources_SchemaAcceptance import SchemaAcceptance
from garns_state_sources_ArchitectureReview import ArchitectureReview
from garns_state_sources_PhaseThree import PhaseThree

class SchemaConsumerScenario(Scenario):
    """Synthetic schema through loaded CST, Rust checking/analysis, JSON and the real Python consumer."""
    required_assertions = 'required fields, identity/constraints/relationships, source-use origins and negative diagnostics'
    exclusions = 'SQL generation, private schemas and unsupported extra language forms'
    execution_status = 'prepared test; no current combined-tree pass recorded'
    cites = Cites[SchemaAcceptance, PhaseThree]

class SchemaAcceptanceCheck(CheckSpecification):
    """Build a fresh ABI3 extension and exercise the representative source-to-consumer path."""
    suite = 'tests/test_native_schema_acceptance.py'
    required_context = 'extension built from identified current source; loaded input; Python semantics blocked'
    required_result = 'positive and negative cases pass with explicit identity and meaning assertions'
    execution_status = 'not executed by capture or this capture review'
    assesses = Assesses[SchemaAcceptanceEvidence, PythonConsumerProduct, PublishedSnapshotProduct]
    hasscenario = HasScenario[SchemaConsumerScenario]
    cites = Cites[SchemaAcceptance, ArchitectureReview]

class ConsumerRoutingCheck(CheckSpecification):
    """Exercise actual public entry points, rather than injected native test seams."""
    required_context = 'fresh extension; frontend semantic imports blocked; no source reopen/reparse'
    required_result = 'check/analyze/from_documents use Rust, preserve reports and propagate native-unavailable errors'
    execution_status = 'unverified for the current source'
    assesses = Assesses[PythonConsumerProduct]
    cites = Cites[PhaseThree, ArchitectureReview]

class SnapshotIntegrityCheck(CheckSpecification):
    """Validate live and imported snapshots against the same structural obligations."""
    suite = 'application_checked_views; application_components_v2; component_import; checked_facet_import'
    required_result = 'source-to-live-to-import coverage plus malformed/unused-record rejection; no resolver during import'
    execution_status = 'historical partial results linked separately; no full current pass'
    assesses = Assesses[PublishedSnapshotProduct]
    cites = Cites[ArchitectureReview]
