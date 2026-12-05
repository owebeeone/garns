"""Authority and narrow findings for a Gyld directory-input enhancement."""
from reviewer_directory_concepts import Proposal, Evidence, Cites
class OwnerRequest(Evidence):
    """Owner stopped the project-local harness and requested one agent propose a Gyld enhancement for reviewer directories, including multiple directories together."""
    provenance = 'attributed conversation summary, 3 November 2026; not an exported transcript'
    authority = 'proposal authoring only; no enhancement implementation or review dispatch'
class ExistingCapture(Evidence):
    """The restricted capture API consumes explicit module texts, entry/root identity, annotations and exact source fingerprints without executing supplied Python."""
    source = '/Volumes/projects/limbo/gyld-wz/gyld/src/gyld/authoring/capture.py'
    locations = 'capture signature and docstring at 1049; exact source closure and budgets at 151-205'
    qualification = 'supports the feasibility of reusing capture; does not prove arbitrary multi-root composition'
class ExistingCommands(Evidence):
    """The inspected composition command parser exposes glade-demo and reopen, not a directory capture/validation command."""
    source = '/Volumes/projects/limbo/gyld-wz/gyld/src/gyld/composition/__init__.py'
    locations = 'main parser at 295-309'
    qualification = 'bounded source inspection of this checkout; not a claim about every installed Gyld version'
class ReviewContext(Evidence):
    """Architecture review uses independent Allocation and Boundaries axes over one fixed draft and controlling requirement capture."""
    source = '../../draft-architecture-one/reviews/DraftArchitectureOne-ReviewBrief.md'
    qualification = 'existing brief expects Markdown; owner subsequently selected separate Gyld response directories and permitted local concept proposals'
class ReviewerDirectoryProposal(Proposal):
    """Add declared-directory capture and explicit composition at the Gyld application boundary, reusing the restricted interpreter."""
    title = 'Gyld reviewer-directory inputs'
    revision = '1'
    lifecycle = 'draft proposal'
    approval = 'none'
    implementation_authority = 'none'
    recommendation = 'generic declared bundle loading plus explicit multi-root composition; reviewer policy remains a profile, not kernel semantics'
    scope = 'directory descriptors, resolution, capture orchestration, diagnostics and deterministic receipts in Gyld; precise file/signature allocation deferred'
    non_goals = 'no evaluator, review scheduler, reviewer model assignment, automatic concept adoption, requirement adjudication or architecture approval'
    permitted_writes = 'only this separate proposal directory in root GARNS architecture'
    reference_only = 'Gyld source, Draft Architecture One, current capture and GARNS runtime'
    cites = Cites[OwnerRequest, ExistingCapture, ExistingCommands, ReviewContext]
