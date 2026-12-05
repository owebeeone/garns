"""Findings about capture revision one; corrections do not prove semantic completeness."""
from garns_state_types import Finding
from garns_state_relations import Cites, Affects
from garns_state_sources_CapturePractice import CapturePractice
from garns_state_sources_CaptureReviewDirection import CaptureReviewDirection
from garns_state_sources_ArchitectureComparison import ArchitectureComparison
from garns_state_products_semantic import CheckedSemanticProduct
from garns_state_products_consumers import SchemaAcceptanceEvidence

class CaptureNavigationGap(Finding):
    """The parent architecture README led with phase one and provided no link to current/."""
    impact = 'the current capture was hard to find, particularly from the other workspace'
    disposition = 'navigation link added; original phase-one authored inputs/evidence preserved'
    cites = Cites[CaptureReviewDirection]

class CaptureDeliverableGap(Finding):
    """Revision one had 18 work packages, no Deliverable kind/records and zero Produces assertions."""
    impact = 'required product content, consumers, representation and acceptance could not be queried as product definitions'
    disposition = 'explicit product definitions and work-to-product links added under the adopted capture practice'
    affects = Affects[CheckedSemanticProduct, SchemaAcceptanceEvidence]
    cites = Cites[CapturePractice]

class CaptureTraceabilityGap(Finding):
    """Requirements, checks, historical results and the schema outcome lacked explicit product-level trace links."""
    impact = 'a source citation or generic completion link could be mistaken for coverage of a concrete consumer obligation'
    disposition = 'principal product/check/evidence links added; complete requirement-to-test adjudication remains unknown'
    cites = Cites[CapturePractice, CaptureReviewDirection]

class CaptureComparisonGap(Finding):
    """The comparison's checked-result boundary, JSON-shaped facts, implicit demand policies, synthetic-row trade-off and dual-use owner field were not separately captured."""
    impact = 'the narrower lookup repair and broad architecture summary omitted decision-relevant distinctions'
    disposition = 'qualified records and proposed checked-boundary responsibility added; no recommendation promoted to owner ruling'
    cites = Cites[ArchitectureComparison]

class CaptureIndexValidationGap(Finding):
    """Revision-one verifier ignored record-index shards. A temporary copy with an index pointing to a nonexistent source file still passed."""
    impact = 'navigation metadata could be corrupt despite a successful structural reproduction claim'
    disposition = 'verifier now compares index entries with parsed declarations, counts and coverage; negative probe retained'
    scope = 'capture tooling only; no Gyld engine defect claimed'
    cites = Cites[CaptureReviewDirection]

class CaptureProcessDetailGap(Finding):
    """Recent scope-reclassification, churn and model-disclosure discussion was represented only partially by the parallelism lesson."""
    impact = 'future readers could miss why the owner paused implementation and requested architectural comparison'
    disposition = 'qualified retrospective records added; actual quota attribution remains unknown'
    cites = Cites[CaptureReviewDirection]

class CaptureUnlinkedFindingGap(Finding):
    """The enum-context finding existed only as an Artifact citation target, with no finding, impact or acceptance linkage in the captured subject data."""
    impact = 'a known parity correction could disappear from the remaining-work view despite being source-pinned'
    disposition = 'qualified finding, exclusions and required acceptance checks added; no new semantic change authorised'
    cites = Cites[CaptureReviewDirection]
