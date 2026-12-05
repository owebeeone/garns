"""Evidence and authority for the keep/discard investigation, not deletion approval."""
from garns_state_types import Artifact, Observation, Claim
from garns_state_relations import Cites

class NecessityInspection(Artifact):
    """Bounded static inspection of the dirty resolver lane and existing Python implementation on 3 November 2026."""
    source_root = '/Volumes/projects/limbo/garns-wz-resolver-unification/garns'
    inspection_scope = 'Ref and graph adapters; publication/checker entries; sync; occurrence scaffold; receipt retrieval and use sites; token-contract parity'
    evidence_files = 'reviews/phase3-new-files.csv; reviews/phase3-modified-files.csv'
    evidence_limit = 'file-family inventory is not a function-by-function necessity proof; no fresh builds/tests'
    obsolete_narrative = 'reviews/Phase3-KeepDiscard-Assessment.md prematurely labelled possibilities recommendations; not the authored authority'

class NecessityDirection(Artifact):
    """Owner requires small Gyld records, distinguishes possibilities from recommendations, and requests analysis before recommendations."""
    source_kind = 'attributed conversation summary, not a separately exported transcript'
    authority_scope = 'analysis/capture only; no deletion, source refactor or choice adoption'

class PythonReferencePattern(Observation):
    """Python Ref carries symbol, environment, instance, arguments, role owner and provenance; graph views wrap it directly."""
    locations = 'frontend/model.py:110-132; resolved_graph/adapter.py:34-110,244-276'
    qualification = 'Python graph getters also invoke the live resolver; frozen imported snapshots must retain those observations'
    cites = Cites[NecessityInspection]

class UnusedScaffoldEvidence(Observation):
    """No source call sites found for publish_application_occurrences or usage_callback; occurrence module rejects nonempty arguments."""
    locations = 'resolved_graph/build/occurrences.rs:16-49; application_report/usage.rs:282'
    qualification = 'removal candidates, not deleted; relevant build/disabled-branch checks still required'
    cites = Cites[NecessityInspection]

class TokenParityCorrection(Observation):
    """Both flagged requirement/identity token comparisons exist in Python templates.py:598-611."""
    consequence = 'review F9 does not establish newly invented Rust widening; correctness concerns require contract adjudication'
    cites = Cites[NecessityInspection]

class NecessityCoverageLimit(Claim):
    """Required capabilities do not prove the necessity of every current implementation helper, and patch size does not prove it disposable."""
    remaining_unknown = 'full helper-level duplication; safe total reduction; final whole-source acceptance'
    cites = Cites[NecessityInspection, NecessityDirection]
