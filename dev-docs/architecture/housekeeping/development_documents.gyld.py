"""Root-workspace document authority and archive investigation; no move is authorised here."""
from gyld import Component, Relation, OneOrMore, role, model, use
class Subject(Component):
    """Source-qualified information, not automatic acceptance."""
class Source(Subject):
    """Provenance and its limits."""
class Authority(Subject):
    """Explicit owner-directed authoring policy."""
class Observation(Subject):
    """Bounded inspection result."""
class Finding(Subject):
    """A confirmed capture-path or evidence limitation."""
class Possibility(Subject):
    """An offered disposition, not an approved move."""
class Cites(Relation):
    targets = role(Source, cardinality=OneOrMore)
class OwnerDirection(Source):
    """Owner instructed updating root AGENTS.md to use Gyld under dev-docs/architecture as authority, and asked which other documents need retaining."""
    provenance = 'attributed conversation summary; not an exported transcript'
class RootInstructions(Source):
    """The actual root-workspace instruction file after the authorised policy edit."""
    path = 'AGENTS.md'
    sha256 = 'cc22e2663e12176dd9882e58b6ffeca08e31f44277ef7d78b6c0a427895b4429'
class GyldAuthority(Authority):
    """Authored Gyld records are primary for captured requirements, architecture, decisions and status; evidence documents are not competing plans."""
    status = 'owner-directed policy recorded in root AGENTS.md'
    qualification = 'record authority depends on provenance, scope and lifecycle; draft architecture has no implementation approval'
    missing_coverage = 'explicitly cited sources may supply uncaptured detail within the Gyld record scope; no obligation silently dropped'
    cites = Cites[OwnerDirection, RootInstructions]
class DocumentInventory(Observation):
    """Inventory excludes architecture and any existing history directory; filenames alone do not establish obsolescence."""
    count = 359
    root_files = 353
    executable_example_files = 6
    method = 'file inventory plus references from README, frontend structure, tests, probes and source artifacts'
    result = 'review/process/log material are archive candidates; no document moved'
    cites = Cites[RootInstructions]
class CaptureSourceRelocation(Finding):
    """Moving the capture did not relocate or reconcile all of its referenced documents."""
    missing_root_paths = ('dev-docs/Resolver-Application-ArchitectureReview.md', 'dev-docs/Resolver-Application-ExactJsonNumbers-PROPOSAL.md', 'dev-docs/Resolver-Application-GreenfieldArchitecture-Comparison.md', 'dev-docs/Resolver-Application-GreenfieldArchitecture.md', 'dev-docs/Resolver-Application-NamespaceReferenceTransport-DRAFT.md', 'dev-docs/Resolver-Application-NamespaceReferenceTransport-OperatorDecision.md', 'dev-docs/Resolver-Application-NamespaceReferenceTransport-ReviewVerdict.md', 'dev-docs/Resolver-Application-Phase3.md', 'dev-docs/Resolver-Application-TautReleaseSwitch.md', 'dev-docs/Resolver-Application-TypedView-EnumHints-FINDING.md', 'dev-docs/Resolver-Scheduler-Phase2.md', 'dev-docs/Resolver-ZipFailure-Implementation-ReviewVerdict.md')
    different_content_paths = ('dev-docs/ResolvedGraphAPI.md', 'dev-docs/RustResolver-MigrationBacklog.md')
    impact = 'cannot claim whole root-workspace source-pin reproduction; present files must not substitute for older pinned content'
    suggested_action = 'preserve exact inspected sources, record their locations and repair provenance before archival; do not merely refresh hashes'
    blocking = 'does not block the authority-policy edit; does block claiming all moved-capture references are verified'
    status = 'unresolved, confirmed by existence and content hash checks'
class RetainSupportingMaterial(Possibility):
    """Keep current navigation, operational guidance and executable fixtures accessible; they need not be architectural authority."""
    examples = 'TestSuiteGroups; LALR-CST-Contract; ResolvedGraphAPI; NamedInheritancePaths; reference-tracking and renamer guidance; both dev-docs/examples groups'
    reason = 'README and frontend documentation link guidance; Rust include_str and probe scripts consume the example files'
    disposition = 'candidate keep set; exact placement requires link/consumer preservation'
class ArchiveHistoricalEvidence(Possibility):
    """Move superseded review prompts, rounds, remediation plans, checkpoints and run logs into history while preserving exact contents and provenance."""
    preconditions = 'check source pins, review-target identities, links and executable fixture consumers; identify obligations not yet captured'
    exclusions = 'do not call a document obsolete merely because it is old or move accepted backend/language obligations out of reach'
    disposition = 'no archive move approved or performed by this capture'
    cites = Cites[OwnerDirection]
@model
class DevelopmentDocumentAuthority(Component):
    owner = use(OwnerDirection)
    instructions = use(RootInstructions)
    authority = use(GyldAuthority)
    inventory = use(DocumentInventory)
    relocation = use(CaptureSourceRelocation)
    retaining = use(RetainSupportingMaterial)
    archiving = use(ArchiveHistoricalEvidence)
