"""Publication products and their acceptance meaning, independent of byte snapshots."""
from garns_state_types import Deliverable
from garns_state_relations import Cites, MustMeet, Serves
from garns_state_purpose_outcomes import NativeCompletion
from garns_state_requirements_application import OneFormat, GoldenProduct, OutputAndPending, LoadedCst
from garns_state_requirements_application_2 import Identity
from garns_state_requirements_quality_r1 import QualityR1
from garns_state_sources_TransportContract import TransportContract
from garns_state_sources_ArchitectureReview import ArchitectureReview

class PublishedSnapshotProduct(Deliverable):
    """Owned immutable semantic snapshot with the same live and imported views."""
    consumer = 'Rust/Python graph users and serialization/import'
    responsible_component = 'graph publisher and structural importer'
    required_content = 'roots, declarations, types, expressions, provenance, namespaces, pending dependencies, diagnostics and owner relationships'
    representation = 'one current Taut-described format and immutable native arena'
    acceptance_meaning = 'live validation, export and import preserve required meaning, identity and completion without re-resolution'
    definition_status = 'open occurrence, Surface and demand decisions remain explicit elsewhere'
    acceptance_status = 'combined source-to-consumer acceptance unverified'
    mustmeet = MustMeet[OneFormat, OutputAndPending, LoadedCst, Identity]
    serves = Serves[NativeCompletion]
    cites = Cites[TransportContract, ArchitectureReview]

class IdentityRoleProduct(Deliverable):
    """Retained role-owner relationship represented without conflating its carrier."""
    consumer = 'field, callable and contextual declaration views'
    responsible_component = 'owner-aware semantic producer and publisher'
    required_content = 'actual constrained owner, canonical referent and independent identity-carrier target'
    representation = 'graph encoding of retained IdentityRole; reviewer proposal is not an owner-selected encoding'
    acceptance_meaning = 'two owners over a shared row remain distinct and round trip correctly'
    definition_status = 'exact encoding not established by this capture'
    acceptance_status = 'producer unfinished'
    mustmeet = MustMeet[Identity]
    serves = Serves[NativeCompletion]
    cites = Cites[TransportContract, ArchitectureReview]

class BoundedPublicationProduct(Deliverable):
    """Publication whose work respects the approved resolver quality contract."""
    consumer = 'large schema programs and production graph/report routes'
    responsible_component = 'publisher'
    required_content = 'indexed/incremental metadata production and publication work measurements'
    representation = 'existing native work counters plus a publisher-specific growth test'
    acceptance_meaning = 'no extra repeated whole-arena factor; documented bounded exceptions follow R1'
    definition_status = 'no new performance limit selected here'
    acceptance_status = 'publisher growth unproven; scheduler growth is separate'
    mustmeet = MustMeet[QualityR1]
    serves = Serves[NativeCompletion]
    cites = Cites[ArchitectureReview]

class FrozenGoldenProduct(Deliverable):
    """Current-format graph fixtures with independently checked semantic assertions."""
    consumer = 'regression testing and reviewers'
    responsible_component = 'graph fixture/test maintenance'
    required_content = 'all 22 fixtures; preserved roots, errors, sharing, identity, source names and deterministic ordering'
    representation = 'production JSON plus source programs and explicit assertions'
    acceptance_meaning = 'reviewed semantic migration, then frozen comparisons; regeneration alone is insufficient'
    definition_status = 'one-format ruling already adopted'
    acceptance_status = '0 of 22 migrated at captured source'
    mustmeet = MustMeet[GoldenProduct, Identity, OneFormat]
    serves = Serves[NativeCompletion]
    cites = Cites[TransportContract, ArchitectureReview]
