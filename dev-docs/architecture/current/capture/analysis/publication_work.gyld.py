"""Analysis distinguishes unnecessary repeated work from required semantic coverage."""
from garns_state_types import Alternative, Claim
from garns_state_relations import Cites, Supports, Assesses
from garns_state_analysis_necessity_basis import NecessityInspection, TokenParityCorrection
from garns_state_sources_ArchitectureReview import ArchitectureReview

class IncrementalMetadataPossibility(Alternative):
    """Maintain metadata at explicit creation/ownership-change points instead of repeated full-arena synchronization."""
    benefit = 'eliminates the repeated growing scan without dropping namespace/owner information'
    cost = 'central mutation helpers and invariants for later owner/view changes'
    risk = 'append-only assumptions are unsafe where creation ownership is rewritten; finish-only sync may leave intermediate lookups stale'
    selection_status = 'possibility analysed; no implementation'
    cites = Cites[NecessityInspection, ArchitectureReview]

class PublicationWorkAnalysis(Claim):
    """Recommend authoritative selected checked results plus incrementally maintained publication metadata."""
    rationale = 'fresh per-declaration checker State loses selection context and repeats checks; repeated v2_sync scans are avoidable representation work'
    recommendation_status = 'bounded architectural recommendation; detailed mutation and fact-lifetime design still required'
    acceptance = 'inherited/shared worlds, library field ownership, identical live/import views, publication-specific work counters'
    excluded = 'a new semantic engine, relaxed import validators or special-case success paths to conceal missing facts'
    supports = Supports[IncrementalMetadataPossibility]
    cites = Cites[NecessityInspection, ArchitectureReview]

class CapabilityRetentionAnalysis(Claim):
    """Retain required check/analyze/graph capabilities, but assess helper necessity separately from feature necessity."""
    rationale = 'Python already handles these features; use its contextual-reference model as baseline rather than justifying every new Rust layer by a feature name'
    recommendation_status = 'retain contracts; no blanket approval of the accumulated implementation'
    unresolved = 'minimal checker internals, report projection costs and safe aggregate deletion volume'
    correction = 'do not automatically delete token checks: Python contains both flagged comparisons'
    assesses = Assesses[TokenParityCorrection]
    cites = Cites[NecessityInspection]
