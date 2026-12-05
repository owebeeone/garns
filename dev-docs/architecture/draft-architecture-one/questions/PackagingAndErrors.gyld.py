from draft_concepts import DesignQuestion, InProposal
from draft_proposal import DraftArchitectureOne
class PackagingAndErrors(DesignQuestion):
    'Choose crate split, public signatures, report schema mapping and required FFI ownership/error conversion; conceptual dependency directions are fixed only as draft candidates.'
    status = 'open; this file is an explicit definition question, not an approved interface'
    inproposal = InProposal[DraftArchitectureOne]
    python_object_choices = 'analyse YIDL freezable dataclass wrappers over shared native handles versus native read-only binding objects; neither choice requires a second copied semantic tree'
    python_object_criteria = 'construction/freeze behavior, reachable mutability, native owner lifetime, identity preservation, wrapper allocation and avoiding whole-tree conversion; no choice adopted yet'
