"""Draft Architecture One: proposal identity and authority are separate from its content."""
from draft_concepts import Proposal, SourceArtifact, Cites
class OwnerBrief(SourceArtifact):
    """Owner requested a greenfield Rust architecture in Gyld, mapped to proposed files and interface responsibilities, with Python access; later clarification below is controlling."""
    source_kind = 'attributed conversation summary, 3 November 2026'
    authority = 'authoring this draft only; no Rust implementation, deletion, reuse or release approval'
class OwnerClarification(SourceArtifact):
    """Owner requires Python as access to the Rust library, not a Python evaluator or reference oracle; requests remediation of the first architecture critique."""
    authority = 'requirements clarification and draft remediation only; architecture remains unapproved'
    provenance = 'attributed conversation summary, not an exported transcript'
class DraftArchitectureOne(Proposal):
    """A Rust semantic compiler and immutable inspectable program, designed without assuming existing implementation reuse."""
    title = 'Draft Architecture One'
    lifecycle = 'draft'
    revision = '2'
    completeness = 'structured candidate; detailed signatures, storage layouts and coverage adjudication remain open'
    approval = 'none'
    implementation_authority = 'none'
    reuse_policy = 'requirements and lessons first; assess code reuse only after the architecture is selected'
    source_root = 'unselected future Rust project; proposed paths are relative, not created files'
    python_policy = 'required Python access to Rust library; no Python semantic evaluator, fallback or oracle tests'
    standalone_rust_cli = 'not required and removed from the proposal'
    cites = Cites[OwnerBrief, OwnerClarification]
    granularity = 'file boundaries are proposed cohesive responsibilities, not a mandate to multiply helper files'
    change_policy = 'preserve reviewed content identity; later acceptance must explicitly name an exact revision'
