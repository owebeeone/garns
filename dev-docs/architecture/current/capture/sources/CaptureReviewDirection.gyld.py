"""Conversation provenance is explicitly weaker than a content-pinned exported transcript."""
from garns_state_types import Artifact

class CaptureReviewDirection(Artifact):
    """The owner requested finding holes in the architecture concepts/data and adding missing captured information. Earlier discussion identified unrecognised major work, code churn, quota concerns and the need to reassess parallelism."""
    source_kind = 'attributed owner conversation summary, 3 November 2026'
    authority_scope = 'capture review and capture-data remediation only; not GARNS implementation or architecture adoption'
    evidence_limit = 'no independent exported/content-pinned transcript or per-agent billing record supplied'
