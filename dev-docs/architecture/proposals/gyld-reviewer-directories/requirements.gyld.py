"""Requested outcomes distinguished from recommended mechanics."""
from reviewer_directory_concepts import Requirement, Cites
from reviewer_directory_proposal import OwnerRequest, ReviewContext
class DirectoryInputs(Requirement):
    """Accept one reviewer directory or several selected reviewer directories with their declared architecture dependencies."""
    provenance = 'owner request; directory descriptor details are proposed, not owner-mandated'
    standalone_meaning = 'validate one reviewer root with its declared dependency closure; not in isolation from the architecture it cites'
    multi_directory_meaning = 'validate each review and optionally build one explicit combined inspection root'
    cites = Cites[OwnerRequest]
class ReviewIntegrity(Requirement):
    """Keep independent testimony, exact review targets and proposed concepts distinct from approved architecture."""
    provenance = 'owner discussion: Gyld feedback experiment, local new concepts allowed, no automatic adoption'
    review_identity = 'each report names reviewer/axis, target lineage/revision and pinned input identity; no silent retargeting'
    peer_blindness = 'one reviewer receives only its directory plus declared common inputs; combine reports only after each independently finishes'
    feedback = 'verdict, findings, inspected coverage, limitations, requirement links, scenario, correction and closure check; findings remain testimony'
    cites = Cites[OwnerRequest, ReviewContext]
class SafeRepeatability(Requirement):
    """Directory convenience must preserve inert loading, explicit dependencies, reproducibility and useful failure locations."""
    provenance = 'derived safeguard for untrusted reviewer sources and reliable revision-bound review, not a claim of existing CLI support'
    forbidden = 'Python import/exec, network discovery, implicit package-path lookup, last-writer-wins merging, writes to inputs'
    boundedness = 'retain existing capture limits; any additional directory/file budgets must be explicit'
    cites = Cites[OwnerRequest]
